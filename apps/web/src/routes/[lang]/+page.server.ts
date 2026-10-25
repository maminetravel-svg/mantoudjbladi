import { loadRelease, loadStats, loadVideos } from '#lib/data'

export async function load() {
  const [stats, videos, release] = await Promise.all([loadStats(), loadVideos(), loadRelease()])
  return { stats, videos, release }
}
