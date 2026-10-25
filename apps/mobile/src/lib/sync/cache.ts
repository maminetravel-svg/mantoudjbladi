// Read cache (plan 12.3): persists successful query results to the local store
// (throttled) and hydrates them at start so screens render instantly offline.
import { hashKey, type QueryClient } from '@tanstack/svelte-query'
import { localStore } from './store'

const PERSIST = [
  ['listings'],
  ['requests'],
  ['mandates'],
  ['farmers'],
  ['geo'],
  ['catalog'],
  ['notifications'],
]
const INDEX = '__keys'

export async function hydrate(qc: QueryClient) {
  const s = await localStore()
  const keys = ((await s.cacheGet(INDEX)) as unknown[][] | undefined) ?? []
  for (const k of keys) {
    const data = await s.cacheGet(hashKey(k))
    if (data !== undefined && qc.getQueryData(k) === undefined)
      qc.setQueryData(k, data, { updatedAt: 0 })
  }
}

export function persist(qc: QueryClient): () => void {
  const dirty = new Map<string, unknown[]>()
  let timer: ReturnType<typeof setTimeout> | undefined
  const flush = async () => {
    timer = undefined
    const s = await localStore()
    const index = new Map<string, unknown[]>(
      (((await s.cacheGet(INDEX)) as unknown[][] | undefined) ?? []).map((k) => [hashKey(k), k]),
    )
    for (const [h, k] of dirty) {
      const data = qc.getQueryData(k)
      if (data !== undefined) {
        await s.cachePut(h, data)
        index.set(h, k)
      }
    }
    dirty.clear()
    await s.cachePut(INDEX, [...index.values()].slice(-300))
  }
  return qc.getQueryCache().subscribe((e) => {
    if (e.type !== 'updated' || e.action.type !== 'success') return
    const k = e.query.queryKey as unknown[]
    if (!PERSIST.some((p) => p.every((x, i) => k[i] === x))) return
    dirty.set(e.query.queryHash, k)
    timer ??= setTimeout(flush, 2000)
  })
}
