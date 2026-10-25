// The signed-in user and their tokens. Tokens persist across launches.
import type { Schemas } from '@mfb/api-client'
import { kv } from './kv'

export type Me = Schemas['Me']
export type Role = Schemas['Role']

type Tokens = { access: string; refresh: string; expiresAt: number }

class Session {
  tokens = $state<Tokens | null>(null)
  user = $state<Me | null>(null)
  ready = $state(false)

  get signedIn() {
    return this.tokens != null
  }
  get needsOnboarding() {
    return this.signedIn && !this.user?.role
  }
  get role(): Role | null {
    return this.user?.role ?? null
  }
  get isAdmin() {
    return this.user?.is_admin ?? false
  }

  async load() {
    const [tokens, user] = await Promise.all([kv.get<Tokens>('tokens'), kv.get<Me>('user')])
    this.tokens = tokens ?? null
    this.user = user ?? null
    this.ready = true
  }

  async signIn(s: Schemas['Session']) {
    this.tokens = {
      access: s.access_token,
      refresh: s.refresh_token,
      expiresAt: Date.now() + s.expires_in * 1000,
    }
    this.user = s.user
    await Promise.all([kv.set('tokens', this.tokens), kv.set('user', s.user)])
  }

  async setUser(u: Me) {
    this.user = u
    await kv.set('user', u)
  }

  async setTokens(t: Tokens) {
    this.tokens = t
    await kv.set('tokens', t)
  }

  /** Pulls the server's view of the user (role, admin, prefs may change there). */
  async refresh(fetchMe: () => Promise<Me>) {
    if (!this.tokens) return
    try {
      await this.setUser(await fetchMe())
    } catch {
      /* offline: keep the cached user */
    }
  }

  async clear() {
    this.tokens = null
    this.user = null
    await Promise.all([kv.delete('tokens'), kv.delete('user')])
  }
}

export const session = new Session()

/** Stable per-install id, sent at sign-in so sessions can be listed per device. */
export async function deviceId(): Promise<string> {
  let id = await kv.get<string>('device_id')
  if (!id) {
    id = crypto.randomUUID()
    await kv.set('device_id', id)
  }
  return id
}
