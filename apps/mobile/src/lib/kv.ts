// Small persistent key-value store: tauri-plugin-store in the app,
// localStorage in a browser. Values are JSON.
import { inTauri } from './platform'

type Store = {
  get<T>(key: string): Promise<T | undefined>
  set(key: string, value: unknown): Promise<void>
  delete(key: string): Promise<void>
}

let store: Promise<Store> | undefined

function open(): Promise<Store> {
  store ??= inTauri
    ? import('@tauri-apps/plugin-store').then(async ({ load }) => {
        const s = await load('prefs.json', { autoSave: 100, defaults: {} })
        return {
          get: <T>(k: string) => s.get<T>(k),
          set: (k, v) => s.set(k, v),
          delete: async (k) => {
            await s.delete(k)
          },
        }
      })
    : Promise.resolve({
        async get<T>(k: string) {
          try {
            const v = localStorage.getItem(`mfb:${k}`)
            return v == null ? undefined : (JSON.parse(v) as T)
          } catch {
            return undefined
          }
        },
        async set(k, v) {
          try {
            localStorage.setItem(`mfb:${k}`, JSON.stringify(v))
          } catch {
            /* private mode */
          }
        },
        async delete(k) {
          try {
            localStorage.removeItem(`mfb:${k}`)
          } catch {
            /* private mode */
          }
        },
      })
  return store
}

export const kv: Store = {
  get: async (k) => (await open()).get(k),
  set: async (k, v) => (await open()).set(k, v),
  delete: async (k) => (await open()).delete(k),
}
