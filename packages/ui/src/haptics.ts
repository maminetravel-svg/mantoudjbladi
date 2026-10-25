// Light tap on primary actions; no-op outside Tauri or when the plugin is missing.
export async function haptic(kind: 'light' | 'medium' | 'success' = 'light') {
  try {
    const h = await import('@tauri-apps/plugin-haptics')
    if (kind === 'success') await h.notificationFeedback('success')
    else await h.impactFeedback(kind)
  } catch {
    /* not in Tauri */
  }
}
