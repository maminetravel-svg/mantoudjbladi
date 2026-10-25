// MapLibre + PMTiles protocol, loaded on demand (≈250 KB) only on map screens.
import type * as Maplibre from 'maplibre-gl'

let loaded: Promise<typeof Maplibre> | undefined

export function loadMaplibre(): Promise<typeof Maplibre> {
  loaded ??= Promise.all([
    import('maplibre-gl'),
    import('pmtiles'),
    import('maplibre-gl/dist/maplibre-gl.css'),
  ]).then(([ml, pm]) => {
    const lib = ml as typeof Maplibre
    const protocol = new pm.Protocol()
    lib.addProtocol('pmtiles', protocol.tile)
    return lib
  })
  return loaded
}
