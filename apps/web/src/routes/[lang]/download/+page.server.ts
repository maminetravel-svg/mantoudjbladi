import { loadRelease } from '#lib/data'

export async function load() {
  return { release: await loadRelease() }
}
