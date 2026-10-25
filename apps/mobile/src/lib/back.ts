// Android hardware back: go back in history, or leave the app from a root screen.
import { inTauri } from './platform'

const ROOTS = new Set([
  '/',
  '/login',
  '/welcome',
  '/market',
  '/requests',
  '/inbox',
  '/profile',
  '/farmers',
  '/admin',
])

export function initBackButton(): () => void {
  if (!inTauri) return () => {}
  let unlisten: (() => void) | undefined
  import('@tauri-apps/api/app')
    .then(async (app) => {
      const l = await app.onBackButtonPress(async () => {
        if (ROOTS.has(location.pathname) || history.length <= 1) {
          await app.exit(0)
        } else {
          history.back()
        }
      })
      unlisten = () => l.unregister()
    })
    .catch(() => {})
  return () => unlisten?.()
}
