// Local persistence for the offline queue and read cache (plan 12.1).
// SQLite via tauri-plugin-sql in the app; a localStorage-backed fallback in a browser.
import { inTauri } from '../platform'
import { kv } from '../kv'

export type OutboxOp = 'create_listing' | 'update_listing' | 'create_farmer' | 'upload_image'
export type OutboxStatus = 'queued' | 'sending' | 'failed' | 'conflict'
export type OutboxItem = {
  id: string
  op: OutboxOp
  payload: Record<string, unknown>
  depends_on: string[]
  status: OutboxStatus
  attempts: number
  next_at: number
  last_error: string | null
  created_at: number
}

export interface LocalStore {
  outbox(): Promise<OutboxItem[]>
  put(item: OutboxItem): Promise<void>
  remove(id: string): Promise<void>
  mapId(local: string, server: string): Promise<void>
  resolveId(local: string): Promise<string | undefined>
  putMedia(id: string, dataUrl: string): Promise<void>
  media(id: string): Promise<string | undefined>
  removeMedia(id: string): Promise<void>
  cacheGet(key: string): Promise<unknown>
  cachePut(key: string, data: unknown): Promise<void>
}

const CACHE_CAP = 50 * 1024 * 1024

type Db = {
  execute(sql: string, args?: unknown[]): Promise<unknown>
  select<T>(sql: string, args?: unknown[]): Promise<T>
}

class SqliteStore implements LocalStore {
  constructor(private db: Db) {}
  async outbox() {
    const rows = await this.db.select<
      (Omit<OutboxItem, 'payload' | 'depends_on'> & {
        payload: string
        depends_on: string | null
      })[]
    >('SELECT * FROM outbox ORDER BY created_at')
    return rows.map((r) => ({
      ...r,
      payload: JSON.parse(r.payload),
      depends_on: r.depends_on ? JSON.parse(r.depends_on) : [],
    }))
  }
  async put(i: OutboxItem) {
    await this.db.execute(
      `INSERT INTO outbox (id, op, payload, depends_on, status, attempts, next_at, last_error, created_at)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
       ON CONFLICT(id) DO UPDATE SET payload=$3, depends_on=$4, status=$5, attempts=$6, next_at=$7, last_error=$8`,
      [
        i.id,
        i.op,
        JSON.stringify(i.payload),
        JSON.stringify(i.depends_on),
        i.status,
        i.attempts,
        i.next_at,
        i.last_error,
        i.created_at,
      ],
    )
  }
  async remove(id: string) {
    await this.db.execute('DELETE FROM outbox WHERE id = $1', [id])
  }
  async mapId(local: string, server: string) {
    await this.db.execute('INSERT OR REPLACE INTO id_map (local_id, server_id) VALUES ($1, $2)', [
      local,
      server,
    ])
  }
  async resolveId(local: string) {
    const r = await this.db.select<{ server_id: string }[]>(
      'SELECT server_id FROM id_map WHERE local_id = $1',
      [local],
    )
    return r[0]?.server_id
  }
  async putMedia(id: string, dataUrl: string) {
    await this.db.execute('INSERT OR REPLACE INTO local_media (id, data_url) VALUES ($1, $2)', [
      id,
      dataUrl,
    ])
  }
  async media(id: string) {
    const r = await this.db.select<{ data_url: string }[]>(
      'SELECT data_url FROM local_media WHERE id = $1',
      [id],
    )
    return r[0]?.data_url
  }
  async removeMedia(id: string) {
    await this.db.execute('DELETE FROM local_media WHERE id = $1', [id])
  }
  async cacheGet(key: string) {
    const r = await this.db.select<{ data: string }[]>(
      'SELECT data FROM query_cache WHERE key = $1',
      [key],
    )
    if (!r[0]) return undefined
    await this.db.execute('UPDATE query_cache SET updated_at = $2 WHERE key = $1', [
      key,
      Date.now(),
    ])
    return JSON.parse(r[0].data)
  }
  async cachePut(key: string, data: unknown) {
    const s = JSON.stringify(data)
    await this.db.execute(
      'INSERT OR REPLACE INTO query_cache (key, data, bytes, updated_at) VALUES ($1, $2, $3, $4)',
      [key, s, s.length, Date.now()],
    )
    // LRU eviction above the cap.
    const [{ total }] = await this.db.select<{ total: number }[]>(
      'SELECT COALESCE(SUM(bytes), 0) AS total FROM query_cache',
    )
    if (total > CACHE_CAP) {
      await this.db.execute(
        `DELETE FROM query_cache WHERE key IN (
           SELECT key FROM query_cache ORDER BY updated_at LIMIT (SELECT COUNT(*) / 4 + 1 FROM query_cache))`,
      )
    }
  }
}

/** Browser fallback (dev, Playwright): same behaviour, JSON in localStorage. */
class KvStore implements LocalStore {
  async #get<T>(k: string, d: T): Promise<T> {
    return (await kv.get<T>(`sync:${k}`)) ?? d
  }
  #set(k: string, v: unknown) {
    return kv.set(`sync:${k}`, v)
  }
  outbox() {
    return this.#get<OutboxItem[]>('outbox', []).then((l) =>
      l.sort((a, b) => a.created_at - b.created_at),
    )
  }
  async put(i: OutboxItem) {
    const l = (await this.outbox()).filter((x) => x.id !== i.id)
    await this.#set('outbox', [...l, i])
  }
  async remove(id: string) {
    await this.#set(
      'outbox',
      (await this.outbox()).filter((x) => x.id !== id),
    )
  }
  async mapId(local: string, server: string) {
    await this.#set('idmap', {
      ...(await this.#get<Record<string, string>>('idmap', {})),
      [local]: server,
    })
  }
  async resolveId(local: string) {
    return (await this.#get<Record<string, string>>('idmap', {}))[local]
  }
  async putMedia(id: string, dataUrl: string) {
    await this.#set(`media:${id}`, dataUrl)
  }
  media(id: string) {
    return this.#get<string | undefined>(`media:${id}`, undefined)
  }
  async removeMedia(id: string) {
    await kv.delete(`sync:media:${id}`)
  }
  cacheGet(key: string) {
    return this.#get<unknown>(`cache:${key}`, undefined)
  }
  async cachePut(key: string, data: unknown) {
    await this.#set(`cache:${key}`, data)
  }
}

let store: Promise<LocalStore> | undefined
export function localStore(): Promise<LocalStore> {
  store ??= inTauri
    ? import('@tauri-apps/plugin-sql').then(
        async ({ default: Database }) => new SqliteStore(await Database.load('sqlite:mfb.db')),
      )
    : Promise.resolve(new KvStore())
  return store
}
