// Protomaps basemap recoloured with brand tokens; Arabic labels first.
import { layers, LIGHT, DARK, type Flavor } from '@protomaps/basemaps'
import type { StyleSpecification } from 'maplibre-gl'

export const TILES_URL: string | undefined = import.meta.env.PUBLIC_TILES_URL || undefined
const GLYPHS_URL: string =
  import.meta.env.PUBLIC_GLYPHS_URL ||
  'https://protomaps.github.io/basemaps-assets/fonts/{fontstack}/{range}.pbf'

const light: Flavor = {
  ...LIGHT,
  background: '#f4f1ea',
  earth: '#f1ede4',
  park_a: '#d8e8d4',
  park_b: '#cfe3ca',
  wood_a: '#cfe1c6',
  wood_b: '#c4dbba',
  scrub_a: '#dde8cf',
  scrub_b: '#d5e3c4',
  sand: '#efe3c6',
  beach: '#efe3c6',
}
const dark: Flavor = {
  ...DARK,
  background: '#1d1a17',
  earth: '#221f1b',
  park_a: '#1f2b22',
  park_b: '#223024',
  wood_a: '#1f2c21',
  wood_b: '#213023',
}

export const ALGERIA_CENTER: [number, number] = [3.0, 34.0]

export function mapStyle(theme: 'light' | 'dark', lang: 'ar' | 'fr'): StyleSpecification {
  const base: StyleSpecification = { version: 8, glyphs: GLYPHS_URL, sources: {}, layers: [] }
  if (!TILES_URL) {
    // No tile server configured (e.g. local dev): plain background, markers still work.
    base.layers = [
      {
        id: 'background',
        type: 'background',
        paint: { 'background-color': theme === 'dark' ? dark.background : light.background },
      },
    ]
    return base
  }
  base.sources = {
    protomaps: {
      type: 'vector',
      url: `pmtiles://${TILES_URL}`,
      attribution: '© OpenStreetMap · Protomaps',
    },
  }
  base.layers = layers('protomaps', theme === 'dark' ? dark : light, { lang })
  return base
}
