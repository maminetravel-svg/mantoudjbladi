<script lang="ts">
  import { page } from '$app/state'
  import { goto } from '$app/navigation'
  import { useQueryClient } from '@tanstack/svelte-query'
  import { Share2, Heart, Pencil, Archive, Sparkles } from '@lucide/svelte'
  import {
    Avatar,
    Badge,
    Button,
    Card,
    Dialog,
    IconButton,
    Picture,
    RatingStars,
    TopAppBar,
    YouTubeLite,
    toasts,
  } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { listingQuery, keys, cropTypes, equipmentTypes } from '#lib/queries'
  import {
    kindLabel,
    intentLabel,
    priceText,
    stageLabel,
    dealLabel,
    conditionLabel,
  } from '#lib/labels'
  import { wilayasQuery, wilayaName, placeName } from '#lib/geo'
  import { number, date } from '#lib/format'
  import { favorites } from '#lib/favorites.svelte'
  import { session } from '#lib/session.svelte'
  import QueryState from '#lib/components/QueryState.svelte'
  import RequestSheet from '#lib/components/RequestSheet.svelte'
  import MapView from '#lib/components/MapView.svelte'

  const id = $derived(page.params.id!)
  const listing = listingQuery(() => id)
  const wilayas = wilayasQuery()
  const crops = cropTypes()
  const equipment = equipmentTypes()
  const qc = useQueryClient()

  let sheet = $state<'pre_order' | 'inspection' | 'inquiry' | null>(null)
  let confirmArchive = $state(false)
  let slide = $state(0)

  async function share(title: string) {
    const url = `https://mantoudjbladi.dz/l/${id}`
    try {
      if (navigator.share) await navigator.share({ title, text: m.share_text({ title }), url })
      else {
        await navigator.clipboard.writeText(url)
        toasts.show(m.link_copied())
      }
    } catch {
      /* dismissed */
    }
  }

  async function archive() {
    try {
      await unwrap(api.DELETE('/v1/listings/{id}', { params: { path: { id } } }))
      qc.invalidateQueries({ queryKey: ['listings'] })
      toasts.show(m.listing_archived(), 'success')
      goto('/', { replaceState: true })
    } catch (e) {
      toasts.show(errorMessage(e), 'error')
    }
  }
  const typeName = (
    list: { id: number; name_ar: string; name_fr: string; emoji?: string | null }[] | undefined,
    tid: number,
  ) => {
    const t = list?.find((x) => x.id === tid)
    return t ? `${t.emoji ?? ''} ${placeName(t)}`.trim() : ''
  }
</script>

<QueryState query={listing}>
  {#snippet children(l)}
    <TopAppBar
      title={l.title}
      large={false}
      back={() => history.back()}
      backLabel={m.action_back()}
    >
      {#snippet actions()}
        <IconButton
          label={favorites.has(l.id) ? m.favorite_remove() : m.favorite_add()}
          onclick={() => favorites.toggle(l)}
        >
          <Heart size={22} class={favorites.has(l.id) ? 'fill-danger text-danger' : ''} />
        </IconButton>
        <IconButton label={m.action_share()} onclick={() => share(l.title)}
          ><Share2 size={22} /></IconButton
        >
      {/snippet}
    </TopAppBar>

    {#if l.media.length}
      <div class="relative">
        <div
          class="flex snap-x snap-mandatory overflow-x-auto"
          onscroll={(e) =>
            (slide = Math.round(
              Math.abs(e.currentTarget.scrollLeft) / e.currentTarget.clientWidth,
            ))}
        >
          {#each l.media as media, i (media.id)}
            <a
              href={media.full.webp}
              target="_blank"
              rel="noopener"
              class="w-full shrink-0 snap-center"
            >
              <Picture {media} eager={i === 0} sizes="100vw" class="aspect-[4/3]! w-full" />
            </a>
          {/each}
        </div>
        {#if l.media.length > 1}
          <div class="absolute inset-x-0 bottom-2 flex justify-center gap-1.5">
            {#each l.media as _, i (i)}<span
                class="rounded-pill size-2 {i === slide ? 'bg-white' : 'bg-white/50'}"
              ></span>{/each}
          </div>
        {/if}
      </div>
    {/if}

    <div class="flex flex-col gap-4 p-4">
      {#if l.status === 'pending'}<p class="bg-warning-soft text-warning rounded-md p-3 text-sm">
          {m.listing_pending_note()}
        </p>{/if}
      {#if l.status === 'rejected' && l.rejection_reason}<p
          class="bg-danger-soft text-danger rounded-md p-3 text-sm"
        >
          {m.listing_rejected_reason({ reason: l.rejection_reason })}
        </p>{/if}

      <div>
        <div class="flex flex-wrap gap-1">
          <Badge tone={l.intent === 'wanted' ? 'accent' : 'primary'}
            >{intentLabel(l.intent)} · {kindLabel(l.kind)}</Badge
          >
          {#if l.stage}<Badge>{stageLabel(l.stage)}</Badge>{/if}
        </div>
        <h1 class="mt-2 text-2xl font-bold">{l.title}</h1>
        <p class="text-primary mt-1 text-xl font-bold">{priceText(l.price, l.negotiable)}</p>
        <p class="text-text-muted mt-1">{wilayaName(wilayas.data, l.wilaya_code)}</p>
      </div>

      <Card>
        <h2 class="mb-2 font-semibold">{m.listing_details()}</h2>
        <dl class="grid grid-cols-2 gap-x-3 gap-y-2 text-sm">
          {#if l.details.kind === 'crop'}
            <dt class="text-text-muted">{m.field_crop_type()}</dt>
            <dd>{typeName(crops.data, l.details.crop_type_id)}</dd>
            {#if l.details.estimated_quantity_kg}<dt class="text-text-muted">
                {m.field_quantity_kg()}
              </dt>
              <dd>{number(l.details.estimated_quantity_kg)}</dd>{/if}
            {#if l.details.planting_date}<dt class="text-text-muted">{m.field_planting_date()}</dt>
              <dd>{date(l.details.planting_date)}</dd>{/if}
            {#if l.details.expected_harvest}<dt class="text-text-muted">
                {m.field_expected_harvest()}
              </dt>
              <dd>{date(l.details.expected_harvest)}</dd>{/if}
          {:else if l.details.kind === 'land'}
            <dt class="text-text-muted">{m.field_deal_type()}</dt>
            <dd>{dealLabel(l.details.deal_type)}</dd>
            {#if l.details.area_m2}<dt class="text-text-muted">{m.field_area_m2()}</dt>
              <dd>{number(l.details.area_m2)}</dd>{/if}
            {#if l.details.soil}<dt class="text-text-muted">{m.field_soil()}</dt>
              <dd>{l.details.soil}</dd>{/if}
            <dt class="text-text-muted">{m.field_has_documents()}</dt>
            <dd>{l.details.has_documents ? m.field_yes() : m.field_no()}</dd>
          {:else}
            <dt class="text-text-muted">{m.field_equipment_type()}</dt>
            <dd>{typeName(equipment.data, l.details.equipment_type_id)}</dd>
            <dt class="text-text-muted">{m.field_deal_type()}</dt>
            <dd>{dealLabel(l.details.deal_type)}</dd>
            {#if l.details.condition}<dt class="text-text-muted">{m.field_condition()}</dt>
              <dd>{conditionLabel(l.details.condition)}</dd>{/if}
            {#if l.details.year}<dt class="text-text-muted">{m.field_year()}</dt>
              <dd>{l.details.year}</dd>{/if}
          {/if}
        </dl>
      </Card>

      {#if l.description}
        <section>
          <h2 class="mb-1 font-semibold">{m.listing_description()}</h2>
          <p class="whitespace-pre-line">{l.description}</p>
        </section>
      {/if}

      {#if l.youtube_video_ids.length}
        <section class="flex flex-col gap-2">
          <h2 class="font-semibold">{m.listing_videos()}</h2>
          {#each l.youtube_video_ids as v (v)}<YouTubeLite
              id={v}
              title={l.title}
              playLabel={m.video_play()}
            />{/each}
        </section>
      {/if}

      {#if l.location}
        <section>
          <h2 class="mb-2 font-semibold">{m.listing_location()}</h2>
          <MapView center={l.location} zoom={12} interactive={false} class="h-44 rounded-lg" />
        </section>
      {/if}

      {#each [l.farmer, l.owner].filter((p, i, a) => p && a.findIndex((q) => q?.id === p.id) === i) as person, i (person!.id)}
        <Card>
          <p class="text-text-muted mb-2 text-sm">
            {i === 0 && l.farmer ? m.listing_farmer() : m.listing_posted_by()}
          </p>
          <div class="flex items-center gap-3">
            <Avatar name={person!.display_name} />
            <div>
              <p class="font-semibold">{person!.display_name}</p>
              {#if person!.rating_count}
                <div class="text-text-muted flex items-center gap-1 text-sm">
                  <RatingStars
                    value={person!.rating_avg ?? 0}
                    label={String(person!.rating_avg)}
                    size={14}
                  />
                  {m.listing_reviews_count({ count: person!.rating_count })}
                </div>
              {:else}<p class="text-text-muted text-sm">{m.listing_no_reviews()}</p>{/if}
            </div>
          </div>
        </Card>
      {/each}

      <Button variant="ghost" href="/assistant?listing={l.id}"
        ><Sparkles size={18} />{m.listing_ask_ai()}</Button
      >
    </div>

    <div
      class="border-border bg-surface/95 sticky bottom-0 border-t p-4 pb-[calc(1rem+env(safe-area-inset-bottom))] backdrop-blur"
    >
      {#if l.can_manage}
        <div class="grid grid-cols-2 gap-2">
          <Button variant="secondary" onclick={() => (confirmArchive = true)}
            ><Archive size={18} />{m.listing_archive()}</Button
          >
          <Button href="/listings/{l.id}/edit"><Pencil size={18} />{m.action_edit()}</Button>
        </div>
      {:else if session.user && l.status === 'approved'}
        {#if l.kind === 'crop' && l.intent === 'offer'}
          <div class="grid grid-cols-2 gap-2">
            <Button variant="secondary" onclick={() => (sheet = 'inspection')}
              >{m.cta_inspection()}</Button
            >
            <Button onclick={() => (sheet = 'pre_order')}>{m.cta_pre_order()}</Button>
          </div>
        {:else}
          <Button block size="lg" onclick={() => (sheet = 'inquiry')}>{m.cta_inquire()}</Button>
        {/if}
      {/if}
    </div>

    <RequestSheet listing={l} bind:type={sheet} />
    <Dialog bind:open={confirmArchive} title={m.listing_archive()}>
      {m.listing_archive_confirm()}
      {#snippet actions()}
        <Button variant="ghost" onclick={() => (confirmArchive = false)}>{m.action_cancel()}</Button
        >
        <Button variant="danger" onclick={archive}>{m.action_confirm()}</Button>
      {/snippet}
    </Dialog>
  {/snippet}
</QueryState>
