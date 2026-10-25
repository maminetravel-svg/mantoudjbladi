// Fetched once at build time (prerender). The site still builds if the API is down.
const API = process.env.PUBLIC_API_URL ?? 'http://localhost:8080'

async function get<T>(path: string, fallback: T): Promise<T> {
  try {
    const res = await fetch(`${API}${path}`, { signal: AbortSignal.timeout(5000) })
    return res.ok ? ((await res.json()) as T) : fallback
  } catch {
    return fallback
  }
}

export type Stats = {
  listings_by_wilaya: Record<string, number>
  approved_listings: number
  farmers: number
  agents: number
}
export type Release = {
  version_code: number
  version_name: string
  sha256: string
  apk_url: string
}
export type Video = { id: string; title: string; published: string }

export const loadStats = () =>
  get<Stats>('/v1/stats/public', {
    listings_by_wilaya: {},
    approved_listings: 0,
    farmers: 0,
    agents: 0,
  })
export const loadVideos = () => get<Video[]>('/v1/videos', []).then((v) => v.slice(0, 3))
export const loadRelease = () =>
  get<{ latest: Release | null }>('/v1/app/version?platform=android&code=0', { latest: null }).then(
    (r) => r.latest,
  )
