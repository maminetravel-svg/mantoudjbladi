<script lang="ts">
  import { onMount, type Snippet } from 'svelte'
  import type { Map as MlMap } from 'maplibre-gl'
  import { prefs } from '#lib/prefs.svelte'
  import { loadMaplibre } from '#lib/map/maplibre'
  import { mapStyle, ALGERIA_CENTER } from '#lib/map/style'

  // Base map. `onready` receives the map for sources/layers; children overlay it.
  let {
    center,
    zoom = 5,
    class: cls = 'h-[60dvh]',
    interactive = true,
    onready,
    children,
  }: {
    center?: { lat: number; lng: number } | null
    zoom?: number
    class?: string
    interactive?: boolean
    onready?: (map: MlMap) => void
    children?: Snippet
  } = $props()

  let el: HTMLDivElement
  let map = $state<MlMap>()

  onMount(() => {
    let cancelled = false
    loadMaplibre().then((ml) => {
      if (cancelled) return
      const theme = document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light'
      map = new ml.Map({
        container: el,
        style: mapStyle(theme, prefs.locale),
        center: center ? [center.lng, center.lat] : ALGERIA_CENTER,
        zoom: center ? Math.max(zoom, 10) : zoom,
        interactive,
        attributionControl: { compact: true },
        maxBounds: [
          [-12, 15],
          [16, 40],
        ],
        dragRotate: false,
        pitchWithRotate: false,
      })
      map.touchZoomRotate.disableRotation()
      map.on('load', () => map && onready?.(map))
    })
    return () => {
      cancelled = true
      map?.remove()
    }
  })

  $effect(() => {
    if (map && center)
      map.easeTo({ center: [center.lng, center.lat], zoom: Math.max(map.getZoom(), 10) })
  })
</script>

<div class="relative overflow-hidden {cls}">
  <div bind:this={el} class="absolute inset-0"></div>
  {@render children?.()}
</div>
