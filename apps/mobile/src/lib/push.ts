// FCM push (plan 13.3): token registration, refresh, tap → deep link.
// Permission is asked after the user's first meaningful action, not at launch.
import { goto } from '$app/navigation'
import { api } from './api'
import { kv } from './kv'
import { inTauri } from './platform'
import { queryClient } from './query'
import { keys } from './queries'

let started = false

async function plugin() {
  return import('tauri-plugin-mobile-push-api')
}

async function register(token: string) {
  const prev = await kv.get<{ token: string; id: string }>('push_device')
  if (prev?.token === token) return
  const { data } = await api.POST('/v1/devices', {
    body: {
      platform: 'android',
      fcm_token: token,
      app_version: import.meta.env.PUBLIC_VERSION_NAME ?? null,
    },
  })
  if (data) await kv.set('push_device', { token, id: data.id })
}

/** Wire listeners and (re)register if permission was granted before. */
export async function startPush() {
  if (!inTauri || started) return
  started = true
  try {
    const p = await plugin()
    await p.onTokenRefresh(({ token }) => void register(token))
    await p.onNotificationReceived(() => {
      queryClient.invalidateQueries({ queryKey: ['notifications'] })
      queryClient.invalidateQueries({ queryKey: keys.unread })
      queryClient.invalidateQueries({ queryKey: ['requests'] })
    })
    await p.onNotificationTapped((n) => {
      const link = n.data?.deep_link
      if (typeof link === 'string' && link.startsWith('/')) goto(link)
    })
    if (await kv.get<boolean>('push_granted')) await register(await p.getToken())
  } catch {
    /* plugin unavailable (desktop) or Firebase not configured */
  }
}

/** Call after a meaningful action (posted a Listing, sent/answered a request). */
export async function askPushOnce() {
  if (!inTauri || (await kv.get<boolean>('push_asked'))) return
  await kv.set('push_asked', true)
  try {
    const p = await plugin()
    const { granted } = await p.requestPermission()
    await kv.set('push_granted', granted)
    if (granted) await register(await p.getToken())
  } catch {
    /* ignore */
  }
}

export async function unregisterPush() {
  const d = await kv.get<{ id: string }>('push_device')
  if (d) await api.DELETE('/v1/devices/{id}', { params: { path: { id: d.id } } })
  await kv.delete('push_device')
}
