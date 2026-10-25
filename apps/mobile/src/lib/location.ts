// Current position via the Tauri geolocation plugin (Android permission flow)
// or the browser API.
import { inTauri } from './platform'

export type LatLng = { lat: number; lng: number }

export class LocationDenied extends Error {}

export async function currentPosition(): Promise<LatLng> {
  if (inTauri) {
    const geo = await import('@tauri-apps/plugin-geolocation')
    let perm = await geo.checkPermissions()
    if (perm.location !== 'granted') perm = await geo.requestPermissions(['location'])
    if (perm.location !== 'granted') throw new LocationDenied()
    const p = await geo.getCurrentPosition({
      enableHighAccuracy: true,
      timeout: 15000,
      maximumAge: 60000,
    })
    return { lat: p.coords.latitude, lng: p.coords.longitude }
  }
  return new Promise((resolve, reject) =>
    navigator.geolocation.getCurrentPosition(
      (p) => resolve({ lat: p.coords.latitude, lng: p.coords.longitude }),
      (e) => reject(e.code === e.PERMISSION_DENIED ? new LocationDenied() : e),
      { enableHighAccuracy: true, timeout: 15000 },
    ),
  )
}
