<script lang="ts">
  import type { Snippet } from 'svelte'
  import { Search, LocateFixed, Map as MapIcon, List } from '@lucide/svelte'
  import { Chip, Combobox, Skeleton, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { searchListings, type SearchParams } from '#lib/queries'
  import { wilayasQuery, placeName } from '#lib/geo'
  import { currentPosition, type LatLng } from '#lib/location'
  import { errorMessage } from '#lib/api'
  import QueryState from './QueryState.svelte'
  import ListingTile from './ListingTile.svelte'

  let { title, extra }: { title: string; extra?: Snippet } = $props()

  type Filter = 'all' | 'crop' | 'land' | 'equipment' | 'wanted'
  let filter = $state<Filter>('all')
  let text = $state('')
  let q = $state('')
  let wilaya = $state<number | null>(null)
  let near = $state<LatLng | null>(null)
  let view = $state<'list' | 'map'>('list')
  let locating = $state(false)
  let debounce: ReturnType<typeof setTimeout>

  const wilayas = wilayasQuery()
  const params = $derived<SearchParams>({
    ...(filter === 'wanted'
      ? { intent: 'wanted' }
      : filter !== 'all'
        ? { kind: filter, intent: 'offer' }
        : {}),
    ...(q ? { q } : {}),
    ...(wilaya ? { wilaya_code: wilaya } : {}),
    ...(near ? { lat: near.lat, lng: near.lng, radius_km: 100, sort: 'nearest' } : {}),
  })
  const results = searchListings(() => params)
  const items = $derived(results.data?.pages.flatMap((p) => p.items) ?? [])

  const filters: { key: Filter; label: () => string }[] = [
    { key: 'all', label: m.filter_all },
    { key: 'crop', label: m.kind_crop },
    { key: 'land', label: m.kind_land },
    { key: 'equipment', label: m.kind_equipment },
    { key: 'wanted', label: m.filter_wanted },
  ]

  function onText() {
    clearTimeout(debounce)
    debounce = setTimeout(() => (q = text.trim()), 350)
  }

  async function toggleNear() {
    if (near) return (near = null)
    locating = true
    try {
      near = await currentPosition()
    } catch (e) {
      toasts.show(errorMessage(e), 'error')
    } finally {
      locating = false
    }
  }

  let sentinel = $state<HTMLElement>()
  $effect(() => {
    if (!sentinel) return
    const io = new IntersectionObserver(
      ([e]) => {
        if (e.isIntersecting && results.hasNextPage && !results.isFetchingNextPage)
          results.fetchNextPage()
      },
      { rootMargin: '400px' },
    )
    io.observe(sentinel)
    return () => io.disconnect()
  })
</script>

<header
  class="bg-bg/95 sticky top-0 z-20 px-4 pb-2 pt-[calc(0.75rem+env(safe-area-inset-top))] backdrop-blur"
>
  <h1 class="mb-3 text-2xl font-bold">{title}</h1>
  <label class="rounded-pill bg-surface shadow-soft flex min-h-12 items-center gap-2 px-4">
    <Search size={20} class="text-text-muted" />
    <input
      bind:value={text}
      oninput={onText}
      type="search"
      placeholder={m.market_search()}
      aria-label={m.action_search()}
      class="min-w-0 flex-1 bg-transparent outline-none"
    />
  </label>
  <div class="-mx-4 mt-3 flex gap-2 overflow-x-auto px-4 pb-1">
    {#each filters as f (f.key)}
      <Chip selected={filter === f.key} onclick={() => (filter = f.key)}>{f.label()}</Chip>
    {/each}
  </div>
  <div class="mt-2 flex items-center gap-2">
    <div class="min-w-0 flex-1 [&_label]:sr-only">
      <Combobox
        id="wilaya-filter"
        label={m.field_wilaya()}
        items={[
          { code: 0, name_ar: m.filter_all_wilayas(), name_fr: m.filter_all_wilayas() },
          ...(wilayas.data ?? []),
        ]}
        key={(w) => w.code}
        text={(w) =>
          w.code ? `${String(w.code).padStart(2, '0')} · ${placeName(w)}` : placeName(w)}
        value={wilaya ?? 0}
        onchange={(w) => (wilaya = w.code || null)}
        placeholder={m.filter_all_wilayas()}
        searchPlaceholder={m.search_placeholder()}
        emptyText={m.nothing_found()}
      />
    </div>
    <Chip selected={!!near} onclick={toggleNear}
      ><LocateFixed size={16} class={locating ? 'animate-pulse' : ''} />{m.filter_near_me()}</Chip
    >
    <Chip selected={view === 'map'} onclick={() => (view = view === 'map' ? 'list' : 'map')}>
      {#if view === 'map'}<List size={16} />{m.view_list()}{:else}<MapIcon
          size={16}
        />{m.view_map()}{/if}
    </Chip>
  </div>
</header>

{#if extra}{@render extra()}{/if}

{#if view === 'map'}
  {#await import('./ListingsMap.svelte') then { default: ListingsMap }}
    <ListingsMap
      kind={filter === 'all' || filter === 'wanted' ? undefined : filter}
      intent={filter === 'wanted' ? 'wanted' : undefined}
      center={near}
    />
  {/await}
{:else}
  <QueryState
    query={results}
    empty={{ title: m.market_empty(), text: m.market_empty_hint() }}
    isEmpty={() => items.length === 0}
  >
    {#snippet skeleton()}
      <div class="grid grid-cols-2 gap-3 p-4">
        {#each [0, 1, 2, 3] as i (i)}<Skeleton class="aspect-[3/4] w-full rounded-lg" />{/each}
      </div>
    {/snippet}
    {#snippet children()}
      <div class="grid grid-cols-2 gap-3 px-4 pt-2 sm:grid-cols-3">
        {#each items as l (l.id)}<ListingTile listing={l} />{/each}
      </div>
      <div bind:this={sentinel} class="flex justify-center p-6">
        {#if results.isFetchingNextPage}<Skeleton class="h-6 w-24" />{/if}
      </div>
    {/snippet}
  </QueryState>
{/if}
