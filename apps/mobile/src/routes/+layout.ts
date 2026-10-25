import { boot } from '#lib/boot'

// Tauri serves static files: no SSR, no prerendering of app routes.
export const ssr = false
export const prerender = false

export async function load() {
  await boot()
}
