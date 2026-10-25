// Self-update for sideloaded APKs (plan 15.5). Play Store builds never self-update.
import type { Schemas } from '@mfb/api-client'
import { api, unwrap } from './api'
import { inTauri, VERSION_CODE } from './platform'

export type VersionInfo = Schemas['VersionInfo']
export const SELF_UPDATE = import.meta.env.PUBLIC_DISTRIBUTION !== 'playstore'

export async function checkVersion(): Promise<VersionInfo | null> {
  if (!inTauri || !SELF_UPDATE || VERSION_CODE === 0) return null
  return unwrap(
    api.GET('/v1/app/version', { params: { query: { platform: 'android', code: VERSION_CODE } } }),
  )
}

/**
 * Downloads the APK in Rust (streamed, SHA-256 checked) and hands it to the
 * Android package installer. Falls back to opening the URL in the browser.
 */
export async function installUpdate(
  r: Schemas['Release'],
  onProgress: (fraction: number) => void,
): Promise<void> {
  const { invoke, Channel } = await import('@tauri-apps/api/core')
  try {
    const progress = new Channel<number>()
    progress.onmessage = onProgress
    await invoke('plugin:updater-apk|download_and_install', {
      url: r.apk_url,
      sha256: r.sha256,
      onProgress: progress,
    })
  } catch (e) {
    if (String(e).includes('not found') || String(e).includes('not allowed')) {
      const { openUrl } = await import('@tauri-apps/plugin-opener')
      await openUrl(r.apk_url)
      return
    }
    throw e
  }
}
