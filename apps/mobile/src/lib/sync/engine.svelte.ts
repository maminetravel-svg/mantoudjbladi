// Offline sync (plan 12.2): runs the outbox in order, honouring dependencies,
// rewriting local ids to server ids, with idempotent retries and backoff.
import type { Schemas } from '@mfb/api-client'
import { api, unwrap, ApiError, authFetch } from '../api'
import { API_URL } from '../platform'
import { queryClient } from '../query'
import { upload, dataUrlToBlob } from '../media'
import { localStore, type OutboxItem, type OutboxOp } from './store'

/** Local ids look like `local:<uuid>` until synced. */
export const LOCAL = 'local:'
export const isLocal = (id: unknown): id is string => typeof id === 'string' && id.startsWith(LOCAL)

const MAX_ATTEMPTS = 10
const backoff = (n: number) => Math.min(5_000 * 2 ** n, 10 * 60_000)

class Sync {
  items = $state<OutboxItem[]>([])
  running = $state(false)
  online = $state(typeof navigator === 'undefined' ? true : navigator.onLine)

  get pending() {
    return this.items.filter((i) => i.status === 'queued' || i.status === 'sending').length
  }
  get needsAttention() {
    return this.items.filter((i) => i.status === 'failed' || i.status === 'conflict')
  }
  /** Queued new Listings, shown in "My listings" with a cloud-off badge. */
  get drafts(): Schemas['ListingSummary'][] {
    return this.items
      .filter((i) => i.op === 'create_listing')
      .map((i) => {
        const p = i.payload as unknown as Schemas['NewListing'] & { preview?: string }
        return {
          id: i.id,
          kind: p.details.kind,
          intent: p.intent,
          title: p.title,
          wilaya_code: p.wilaya_code,
          negotiable: p.negotiable ?? false,
          status: 'pending',
          created_at: new Date(i.created_at).toISOString(),
          price: p.price ?? null,
        }
      })
  }

  async load() {
    this.items = await (await localStore()).outbox()
  }

  async enqueue(
    op: OutboxOp,
    payload: Record<string, unknown>,
    depends_on: string[] = [],
    id = `${LOCAL}${crypto.randomUUID()}`,
  ) {
    const item: OutboxItem = {
      id,
      op,
      payload,
      depends_on,
      status: 'queued',
      attempts: 0,
      next_at: 0,
      last_error: null,
      created_at: Date.now(),
    }
    await (await localStore()).put(item)
    await this.load()
    void this.run()
    return id
  }

  async retry(id: string) {
    const s = await localStore()
    const i = this.items.find((x) => x.id === id)
    if (!i) return
    await s.put({ ...i, status: 'queued', attempts: 0, next_at: 0, last_error: null })
    await this.load()
    void this.run()
  }

  async discard(id: string) {
    const s = await localStore()
    const i = this.items.find((x) => x.id === id)
    if (i?.op === 'upload_image') await s.removeMedia(String(i.payload.local_media_id))
    await s.remove(id)
    await this.load()
  }

  /** Resolves `local:` ids (also inside arrays) to server ids; undefined if not synced yet. */
  async #rewrite(v: unknown): Promise<unknown> {
    const s = await localStore()
    if (isLocal(v)) return s.resolveId(v)
    if (Array.isArray(v)) return Promise.all(v.map((x) => this.#rewrite(x)))
    if (v && typeof v === 'object') {
      const out: Record<string, unknown> = {}
      for (const [k, x] of Object.entries(v)) out[k] = await this.#rewrite(x)
      return out
    }
    return v
  }

  async #send(i: OutboxItem): Promise<string | undefined> {
    const payload = (await this.#rewrite(i.payload)) as Record<string, unknown>
    // The client_ref is the item's uuid, so a retry after a lost response returns the same record.
    const clientRef = i.id.slice(LOCAL.length)
    switch (i.op) {
      case 'upload_image': {
        const s = await localStore()
        const data = await s.media(String(i.payload.local_media_id))
        if (!data) throw new ApiError(422, null)
        const media = await upload(await dataUrlToBlob(data))
        await s.removeMedia(String(i.payload.local_media_id))
        return media.id
      }
      case 'create_farmer': {
        const f = await unwrap(
          api.POST('/v1/farmers', {
            body: { ...(payload as Schemas['NewFarmer']), client_ref: clientRef },
          }),
        )
        return f.id
      }
      case 'create_listing': {
        const { preview: _, ...body } = payload
        const l = await unwrap(
          api.POST('/v1/listings', {
            body: { ...(body as Schemas['NewListing']), client_ref: clientRef },
          }),
        )
        return l.id
      }
      case 'update_listing': {
        const res = await authFetch(
          new Request(`${API_URL}/v1/listings/${payload.id}`, {
            method: 'PATCH',
            headers: {
              'content-type': 'application/json',
              ...(payload.etag ? { 'if-match': String(payload.etag) } : {}),
            },
            body: JSON.stringify(payload.patch),
          }),
        )
        if (!res.ok) throw new ApiError(res.status, await res.json().catch(() => null))
        return undefined
      }
    }
  }

  async run() {
    if (this.running) return
    this.running = true
    const s = await localStore()
    try {
      for (;;) {
        await this.load()
        const done = new Set<string>()
        const live = new Set(this.items.map((i) => i.id))
        const next = this.items.find(
          (i) =>
            i.status === 'queued' &&
            i.next_at <= Date.now() &&
            i.depends_on.every((d) => !live.has(d) || done.has(d)),
        )
        if (!next) break
        await s.put({ ...next, status: 'sending' })
        try {
          const serverId = await this.#send(next)
          if (serverId) await s.mapId(next.id, serverId)
          await s.remove(next.id)
          this.online = true
          queryClient.invalidateQueries({
            queryKey: next.op === 'create_farmer' ? ['farmers'] : ['listings'],
          })
        } catch (e) {
          const err = e instanceof ApiError ? e : new ApiError(0, null)
          if (err.status === 0 || err.status >= 500 || err.status === 429) {
            // Offline or server trouble: back off and stop this round.
            const attempts = next.attempts + 1
            this.online = err.status !== 0
            await s.put({
              ...next,
              status: attempts >= MAX_ATTEMPTS ? 'failed' : 'queued',
              attempts,
              next_at: Date.now() + backoff(attempts),
              last_error: err.code,
            })
            break
          }
          await s.put({
            ...next,
            status: err.status === 412 ? 'conflict' : 'failed',
            attempts: next.attempts + 1,
            last_error: err.code,
          })
        }
      }
    } finally {
      await this.load()
      this.running = false
    }
  }

  /** Triggers: start, network back, every 2 min in foreground (plan 12.2). */
  start(): () => void {
    void this.load().then(() => this.run())
    const onOnline = () => {
      this.online = true
      void this.run()
    }
    const onOffline = () => (this.online = false)
    addEventListener('online', onOnline)
    addEventListener('offline', onOffline)
    const timer = setInterval(() => {
      if (document.visibilityState === 'visible') void this.run()
    }, 2 * 60_000)
    return () => {
      removeEventListener('online', onOnline)
      removeEventListener('offline', onOffline)
      clearInterval(timer)
    }
  }
}

export const sync = new Sync()

/** Network-level failure (no response): the caller should fall back to the queue. */
export const isOffline = (e: unknown) => e instanceof ApiError && e.status === 0
