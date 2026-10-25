<script lang="ts">
  import type { Map as MlMap, GeoJSONSource, MapGeoJSONFeature } from 'maplibre-gl'
  import type { FeatureCollection, Point } from 'geojson'
  import { BottomSheet, Button, Picture } from '@mfb/ui'
  import type { Schemas } from '@mfb/api-client'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap } from '#lib/api'
  import { priceText, kindLabel } from '#lib/labels'
  import MapView from './MapView.svelte'

  // Clustered markers from /v1/listings/map for the visible area; tap → preview sheet.
  let {
    kind,
    intent,
    center,
  }: {
    kind?: Schemas['Kind']
    intent?: Schemas['Intent']
    center?: { lat: number; lng: number } | null
  } = $props()

  const COLORS = { crop: '#2d6a4f', land: '#b7791f', equipment: '#2b6cb0' }
  let selected = $state<Schemas['Listing'] | null>(null)
  let open = $state(false)
  let map: MlMap | undefined

  async function refresh() {
    if (!map) return
    const b = map.getBounds()
    const bbox = [b.getWest(), b.getSouth(), b.getEast(), b.getNorth()]
      .map((n) => n.toFixed(4))
      .join(',')
    try {
      const fc = await unwrap(
        api.GET('/v1/listings/map', { params: { query: { bbox, kind, intent } } }),
      )
      ;(map.getSource('listings') as GeoJSONSource | undefined)?.setData(
        fc as unknown as FeatureCollection,
      )
    } catch {
      /* keep the previous markers */
    }
  }

  function ready(mm: MlMap) {
    map = mm
    mm.addSource('listings', {
      type: 'geojson',
      data: { type: 'FeatureCollection', features: [] },
      cluster: true,
      clusterRadius: 48,
      clusterMaxZoom: 13,
    })
    mm.addLayer({
      id: 'clusters',
      type: 'circle',
      source: 'listings',
      filter: ['has', 'point_count'],
      paint: {
        'circle-color': '#1b4332',
        'circle-opacity': 0.9,
        'circle-stroke-color': '#fff',
        'circle-stroke-width': 2,
        'circle-radius': ['step', ['get', 'point_count'], 18, 20, 24, 100, 32],
      },
    })
    mm.addLayer({
      id: 'cluster-count',
      type: 'symbol',
      source: 'listings',
      filter: ['has', 'point_count'],
      layout: {
        'text-field': ['get', 'point_count_abbreviated'],
        'text-font': ['Noto Sans Regular'],
        'text-size': 13,
      },
      paint: { 'text-color': '#fff' },
    })
    mm.addLayer({
      id: 'points',
      type: 'circle',
      source: 'listings',
      filter: ['!', ['has', 'point_count']],
      paint: {
        'circle-radius': 9,
        'circle-stroke-color': '#fff',
        'circle-stroke-width': 2,
        'circle-color': [
          'match',
          ['get', 'kind'],
          'crop',
          COLORS.crop,
          'land',
          COLORS.land,
          'equipment',
          COLORS.equipment,
          '#555',
        ],
      },
    })

    mm.on('click', 'clusters', async (e) => {
      const f = e.features?.[0] as MapGeoJSONFeature
      const src = mm.getSource('listings') as GeoJSONSource
      const zoom = await src.getClusterExpansionZoom(f.properties.cluster_id)
      mm.easeTo({ center: (f.geometry as Point).coordinates as [number, number], zoom })
    })
    mm.on('click', 'points', async (e) => {
      const id = e.features?.[0]?.properties.id as string
      open = true
      selected = null
      selected = await unwrap(api.GET('/v1/listings/{id}', { params: { path: { id } } })).catch(
        () => null,
      )
    })
    for (const l of ['clusters', 'points']) {
      mm.on('mouseenter', l, () => (mm.getCanvas().style.cursor = 'pointer'))
      mm.on('mouseleave', l, () => (mm.getCanvas().style.cursor = ''))
    }
    mm.on('moveend', refresh)
    refresh()
  }

  $effect(() => {
    void kind
    void intent
    refresh()
  })
</script>

<MapView {center} onready={ready} class="h-[calc(100dvh-15rem)]" />

<BottomSheet bind:open title={selected?.title}>
  {#if selected}
    {#if selected.media[0]}<Picture
        media={selected.media[0]}
        class="mb-3 rounded-md"
        sizes="100vw"
      />{/if}
    <p class="text-text-muted text-sm">{kindLabel(selected.kind)}</p>
    <p class="text-primary mt-1 text-lg font-bold">
      {priceText(selected.price, selected.negotiable)}
    </p>
    <Button block class="mt-4" href="/listings/{selected.id}">{m.listing_details()}</Button>
  {:else}
    <div class="bg-surface-sunken h-40 animate-pulse rounded-md"></div>
  {/if}
</BottomSheet>
