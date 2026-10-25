// Opens a URL in the system browser (Tauri) or a new tab (web).
import { inTauri } from './platform'

export async function openExternal(url: string) {
  if (inTauri) {
    const { openUrl } = await import('@tauri-apps/plugin-opener')
    await openUrl(url)
  } else {
    window.open(url, '_blank', 'noopener')
  }
}
