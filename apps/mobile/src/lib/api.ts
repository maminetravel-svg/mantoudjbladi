// Typed API client. Attaches the access token, refreshes it once on 401
// (single-flight across concurrent requests) and turns problem+json into `ApiError`.
import createClient from 'openapi-fetch'
import type { paths } from '@mfb/api-client/schema'
import type { Problem } from '@mfb/api-client'
import { m } from '#lib/paraglide/messages.js'
import { API_URL } from './platform'
import { session, deviceId } from './session.svelte'

export class ApiError extends Error {
  constructor(
    public status: number,
    public problem: Problem | null,
  ) {
    super(problem?.code ?? `http_${status}`)
  }
  get code(): string {
    if (this.problem?.code) return this.problem.code
    if (this.status === 0) return 'network'
    if (this.status === 429) return 'rate_limited'
    return 'unknown'
  }
  /** Field name → i18n code, for forms. */
  get fields(): Record<string, string> {
    return Object.fromEntries((this.problem?.fields ?? []).map((f) => [f.field, f.code]))
  }
}

let refreshing: Promise<boolean> | null = null

async function refresh(): Promise<boolean> {
  const t = session.tokens
  if (!t) return false
  try {
    const res = await fetch(`${API_URL}/v1/auth/refresh`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ refresh_token: t.refresh, device_id: await deviceId() }),
    })
    if (!res.ok) {
      // Revoked or reused: the session is over.
      if (res.status === 401) await session.clear()
      return false
    }
    const s = await res.json()
    await session.signIn(s)
    return true
  } catch {
    return false
  }
}

function withAuth(req: Request): Request {
  const r = req.clone()
  if (session.tokens) r.headers.set('authorization', `Bearer ${session.tokens.access}`)
  r.headers.set('accept-language', document.documentElement.lang || 'ar')
  return r
}

export async function authFetch(input: Request): Promise<Response> {
  const spare = input.clone()
  let res: Response
  try {
    res = await fetch(withAuth(input))
  } catch {
    throw new ApiError(0, null)
  }
  if (res.status === 401 && session.tokens && !input.url.includes('/v1/auth/')) {
    refreshing ??= refresh().finally(() => (refreshing = null))
    if (await refreshing) return fetch(withAuth(spare))
  }
  return res
}

export const api = createClient<paths>({ baseUrl: API_URL, fetch: authFetch })

/** Returns `data` or throws `ApiError`. */
export async function unwrap<T>(
  p: Promise<{ data?: T; error?: unknown; response: Response }>,
): Promise<T> {
  const { data, error, response } = await p
  if (!response.ok) {
    const problem =
      error && typeof error === 'object' && 'code' in error ? (error as Problem) : null
    throw new ApiError(response.status, problem)
  }
  return data as T
}

/** Localized message for an error code (`error_<code>` in the catalog). */
export function errorMessage(e: unknown): string {
  const code = e instanceof ApiError ? e.code : 'unknown'
  const fn = (m as unknown as Record<string, (() => string) | undefined>)[`error_${code}`]
  return fn ? fn() : m.error_unknown()
}

/** Localized message for a field error code (`field_<code>`). */
export function fieldMessage(code: string | undefined): string | undefined {
  if (!code) return undefined
  const fn = (m as unknown as Record<string, (() => string) | undefined>)[`field_${code}`]
  return fn ? fn() : m.field_invalid()
}
