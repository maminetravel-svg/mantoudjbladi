import { isTauri } from '@tauri-apps/api/core'

/** True inside the Tauri webview; false in a plain browser (dev, Playwright). */
export const inTauri = isTauri()

export const API_URL: string = import.meta.env.PUBLIC_API_URL ?? 'http://localhost:8080'

/** Android `versionCode` baked in at build time; 0 in the browser. */
export const VERSION_CODE = Number(import.meta.env.PUBLIC_VERSION_CODE ?? 0)
