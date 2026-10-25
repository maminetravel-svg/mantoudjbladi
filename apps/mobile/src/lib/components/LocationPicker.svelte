<script lang="ts">
  import type { Map as MlMap } from 'maplibre-gl'
  import { MapPin, LocateFixed } from '@lucide/svelte'
  import { Button, toasts } from '@mfb/ui'
  import type { Schemas } from '@mfb/api-client'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { currentPosition, type LatLng } from '#lib/location'
  import { placeName } from '#lib/geo'
  import MapView from './MapView.svelte'

  // Fixed centre pin: the user moves the map under it. Reports the point and its commune.
  let {
    value = $bindable(null),
    onplace,
  }: { value?: LatLng | null; onplace?: (p: Schemas['Located']) => void } = $props()

  let map: MlMap | undefined
  let place = $state<Schemas['Located'] | null>(null)
  let locating = $state(false)
  let lookup: ReturnType<typeof setTimeout>

  function ready(mm: MlMap) {
    map = mm
    mm.on('moveend', () => {
      const c = mm.getCenter()
      value = { lat: +c.lat.toFixed(6), lng: +c.lng.toFixed(6) }
      clearTimeout(lookup)
      lookup = setTimeout(async () => {
        place = await unwrap(api.GET('/v1/geo/locate', { params: { query: value! } })).catch(
          () => null,
        )
        if (place) onplace?.(place)
      }, 300)
    })
  }

  async function mine() {
    locating = true
    try {
      const p = await currentPosition()
      map?.easeTo({ center: [p.lng, p.lat], zoom: 14 })
    } catch (e) {
      toasts.show(errorMessage(e), 'error')
    } finally {
      locating = false
    }
  }
</script>

<div class="overflow-hidden rounded-lg">
  <MapView center={value} zoom={value ? 13 : 5} onready={ready} class="h-80">
    <div class="pointer-events-none absolute inset-0 flex items-center justify-center">
      <MapPin size={40} class="fill-primary -translate-y-5 text-white drop-shadow-lg" />
    </div>
    <div class="absolute bottom-3 end-3">
      <Button size="sm" variant="secondary" loading={locating} onclick={mine}
        ><LocateFixed size={16} />{m.use_my_location()}</Button
      >
    </div>
  </MapView>
</div>
<p class="text-text-muted mt-2 text-sm" aria-live="polite">
  {place
    ? `${placeName({ name_ar: place.commune_name_ar, name_fr: place.commune_name_fr })} · ${placeName({ name_ar: place.wilaya_name_ar, name_fr: place.wilaya_name_fr })}`
    : m.wizard_pick_on_map()}
</p>
