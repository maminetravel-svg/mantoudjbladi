<script lang="ts">
  import { goto } from '$app/navigation'
  import { untrack } from 'svelte'
  import { useQueryClient } from '@tanstack/svelte-query'
  import { Sprout, LandPlot, Tractor, PackageSearch, Tag } from '@lucide/svelte'
  import type { Schemas } from '@mfb/api-client'
  import {
    Button,
    Chip,
    Combobox,
    Dialog,
    ImagePicker,
    Input,
    PriceInput,
    Stepper,
    Textarea,
    TopAppBar,
    haptic,
    toasts,
    type PickedImage,
  } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage, fieldMessage, ApiError, authFetch } from '#lib/api'
  import { API_URL } from '#lib/platform'
  import { session } from '#lib/session.svelte'
  import { cropTypes, equipmentTypes, myFarmers, keys, type Listing } from '#lib/queries'
  import { wilayasQuery, communesQuery, placeName } from '#lib/geo'
  import {
    kindLabel,
    intentLabel,
    dealLabel,
    stageLabel,
    conditionLabel,
    unitLabel,
    priceText,
  } from '#lib/labels'
  import { compress, upload, blobToDataUrl } from '#lib/media'
  import { sync, isOffline, LOCAL } from '#lib/sync/engine.svelte'
  import { localStore } from '#lib/sync/store'
  import LocationPicker from './LocationPicker.svelte'
  import { askPushOnce } from '#lib/push'

  type Kind = Schemas['Kind']
  type Intent = Schemas['Intent']
  type Props = {
    existing?: Listing
    etag?: string | null
    initialKind?: Kind
    initialIntent?: Intent
    initialFarmer?: string
  }
  const props: Props = $props()
  // The form is seeded once; later prop changes don't reset what the user typed.
  const { existing, etag, initialKind, initialIntent, initialFarmer } = untrack(() => ({
    ...props,
  }))

  const editing = !!existing
  const d = existing?.details
  // ---- form state
  let kind = $state<Kind | undefined>(existing?.kind ?? initialKind)
  let intent = $state<Intent>(existing?.intent ?? initialIntent ?? 'offer')
  let farmerId = $state<string | null>(initialFarmer ?? null)
  let title = $state(existing?.title ?? '')
  let description = $state(existing?.description ?? '')
  let cropTypeId = $state<number | null>(d?.kind === 'crop' ? d.crop_type_id : null)
  let stage = $state<Schemas['CropStage'] | null>(d?.kind === 'crop' ? (d.stage ?? null) : null)
  let quantity = $state<number | null>(
    d?.kind === 'crop' ? (d.estimated_quantity_kg ?? null) : null,
  )
  let plantingDate = $state(d?.kind === 'crop' ? (d.planting_date ?? '') : '')
  let harvestDate = $state(d?.kind === 'crop' ? (d.expected_harvest ?? '') : '')
  let deal = $state<Schemas['DealType']>(d && d.kind !== 'crop' ? d.deal_type : 'sale')
  let area = $state<number | null>(d?.kind === 'land' ? (d.area_m2 ?? null) : null)
  let soil = $state(d?.kind === 'land' ? (d.soil ?? '') : '')
  let water = $state<string[]>(d?.kind === 'land' ? (d.water_source ?? []) : [])
  let documents = $state(d?.kind === 'land' ? !!d.has_documents : false)
  let equipmentTypeId = $state<number | null>(d?.kind === 'equipment' ? d.equipment_type_id : null)
  let condition = $state<Schemas['Condition'] | null>(
    d?.kind === 'equipment' ? (d.condition ?? null) : null,
  )
  let year = $state<number | null>(d?.kind === 'equipment' ? (d.year ?? null) : null)
  let youtube = $state(
    existing?.youtube_video_ids.map((v) => `https://youtu.be/${v}`).join('\n') ?? '',
  )
  let wilaya = $state<number | null>(existing?.wilaya_code ?? session.user?.wilaya_code ?? null)
  let commune = $state<number | null>(existing?.commune_id ?? null)
  let location = $state(existing?.location ?? null)
  let price = $state<number | null>(existing?.price?.dzd_centimes ?? null)
  let unit = $state<Schemas['PriceUnit']>(existing?.price?.unit ?? 'per_kg')
  let negotiable = $state(existing?.negotiable ?? true)
  type Photo = PickedImage & { mediaId?: string }
  let photos = $state<Photo[]>(
    existing?.media.map((md) => ({
      key: md.id,
      preview: md.thumb.webp,
      progress: 1,
      mediaId: md.id,
    })) ?? [],
  )

  let step = $state(editing ? 1 : 0)
  let busy = $state(false)
  let errors = $state<Record<string, string | undefined>>({})
  let conflict = $state(false)

  const crops = cropTypes()
  const equipment = equipmentTypes()
  const wilayas = wilayasQuery()
  const communes = communesQuery(() => wilaya)
  const farmers = session.role === 'agent' ? myFarmers() : null
  const qc = useQueryClient()

  const needsFarmer = $derived(session.role === 'agent' && kind === 'crop' && intent === 'offer')
  const steps = [
    m.wizard_step_kind(),
    m.wizard_step_details(),
    m.wizard_step_photos(),
    m.wizard_step_location(),
    m.wizard_step_price(),
    m.wizard_step_review(),
  ]
  const units = $derived<Schemas['PriceUnit'][]>(
    kind === 'crop'
      ? ['per_kg', 'total']
      : kind === 'land'
        ? deal === 'rent'
          ? ['per_month', 'per_hectare', 'total']
          : ['total', 'per_hectare']
        : deal === 'rent'
          ? ['per_day', 'per_month']
          : ['total'],
  )
  $effect(() => {
    if (!units.includes(unit)) unit = units[0]
  })

  // ---- photos
  async function addPhotos(files: File[]) {
    for (const f of files) {
      const key = crypto.randomUUID()
      photos.push({ key, preview: URL.createObjectURL(f), progress: 0 })
      const blob = await compress(f)
      const p = () => photos.find((x) => x.key === key)
      try {
        const media = await upload(blob, (fr) => {
          const x = p()
          if (x) x.progress = fr
        })
        const x = p()
        if (x) Object.assign(x, { mediaId: media.id, progress: 1 })
      } catch (e) {
        const x = p()
        if (!x) continue
        if (isOffline(e)) {
          // Keep it on the device; the outbox uploads it before the Listing.
          const localMedia = crypto.randomUUID()
          await (await localStore()).putMedia(localMedia, await blobToDataUrl(blob))
          const qid = await sync.enqueue('upload_image', { local_media_id: localMedia })
          Object.assign(x, { mediaId: qid, progress: 1 })
        } else {
          x.error = errorMessage(e)
        }
      }
    }
  }

  // ---- body
  function details(): Schemas['Details'] {
    if (kind === 'crop')
      return {
        kind,
        crop_type_id: cropTypeId!,
        stage,
        estimated_quantity_kg: quantity ? Number(quantity) : null,
        planting_date: plantingDate || null,
        expected_harvest: harvestDate || null,
      }
    if (kind === 'land')
      return {
        kind,
        deal_type: deal,
        area_m2: area ? Number(area) : null,
        soil: soil || null,
        water_source: water,
        has_documents: documents,
        features: [],
      }
    return {
      kind: 'equipment',
      deal_type: deal === 'partnership' ? 'sale' : deal,
      equipment_type_id: equipmentTypeId!,
      condition,
      year: year ? Number(year) : null,
    }
  }
  const body = () => ({
    title: title.trim(),
    description: description.trim(),
    wilaya_code: wilaya!,
    commune_id: commune,
    location,
    price: price ? { dzd_centimes: price, unit } : null,
    negotiable,
    details: details(),
    media_ids: photos.filter((p) => p.mediaId && !p.error).map((p) => p.mediaId!),
    youtube_urls: youtube.split(/\s+/).filter(Boolean),
  })

  function validate(s: number): boolean {
    const e: Record<string, string> = {}
    if (s === 0 && !kind) e.kind = m.field_required()
    if (s === 0 && needsFarmer && !farmerId) e.farmer_id = m.field_required()
    if (s === 1) {
      if (title.trim().length < 3) e.title = m.field_length()
      if (kind === 'crop' && !cropTypeId) e.crop_type_id = m.field_required()
      if (kind === 'equipment' && !equipmentTypeId) e.equipment_type_id = m.field_required()
    }
    if (s === 3 && !wilaya) e.wilaya_code = m.field_required()
    errors = e
    return Object.keys(e).length === 0
  }
  function next() {
    if (validate(step)) step++
  }

  function applyServerErrors(e: ApiError) {
    errors = Object.fromEntries(
      Object.entries(e.fields).map(([k, v]) => [k.replace(/^details\./, ''), fieldMessage(v)]),
    )
    const first = Object.keys(e.fields)[0] ?? ''
    step = /title|description|details|crop|equipment|stage/.test(first)
      ? 1
      : /media|youtube/.test(first)
        ? 2
        : /wilaya|commune|location/.test(first)
          ? 3
          : /price/.test(first)
            ? 4
            : step
  }

  async function submit(force = false) {
    busy = true
    try {
      if (editing) {
        const res = await authFetch(
          new Request(`${API_URL}/v1/listings/${existing!.id}`, {
            method: 'PATCH',
            headers: {
              'content-type': 'application/json',
              ...(etag && !force ? { 'if-match': etag } : {}),
            },
            body: JSON.stringify(body()),
          }),
        )
        if (res.status === 412) return (conflict = true)
        if (!res.ok) throw new ApiError(res.status, await res.json().catch(() => null))
        qc.invalidateQueries({ queryKey: ['listings'] })
        toasts.show(m.profile_saved(), 'success')
        goto(`/listings/${existing!.id}`, { replaceState: true })
        return
      }
      const newListing = { ...body(), intent, kind, farmer_id: needsFarmer ? farmerId : null }
      const pendingUploads = photos
        .filter((p) => p.mediaId?.startsWith(LOCAL))
        .map((p) => p.mediaId!)
      if (pendingUploads.length || (farmerId?.startsWith(LOCAL) ?? false)) {
        await sync.enqueue('create_listing', newListing, [
          ...pendingUploads,
          ...(farmerId?.startsWith(LOCAL) ? [farmerId] : []),
        ])
        toasts.show(m.wizard_saved_offline(), 'info')
      } else {
        const ref = crypto.randomUUID()
        try {
          const l = await unwrap(
            api.POST('/v1/listings', {
              body: { ...(newListing as Schemas['NewListing']), client_ref: ref },
            }),
          )
          qc.invalidateQueries({ queryKey: keys.mine })
          haptic('success')
          void askPushOnce()
          toasts.show(m.wizard_submitted(), 'success')
          return goto(`/listings/${l.id}`, { replaceState: true })
        } catch (e) {
          if (!isOffline(e)) throw e
          await sync.enqueue('create_listing', newListing, [], `${LOCAL}${ref}`)
          toasts.show(m.wizard_saved_offline(), 'info')
        }
      }
      goto('/', { replaceState: true })
    } catch (e) {
      if (e instanceof ApiError && Object.keys(e.fields).length) applyServerErrors(e)
      else toasts.show(errorMessage(e), 'error')
    } finally {
      busy = false
    }
  }

  const kinds = [
    { k: 'crop' as const, icon: Sprout },
    { k: 'land' as const, icon: LandPlot },
    { k: 'equipment' as const, icon: Tractor },
  ]
  const intents = [
    ['offer', Tag, m.wizard_intent_offer_desc],
    ['wanted', PackageSearch, m.wizard_intent_wanted_desc],
  ] as const
  const waters = [
    ['well', m.water_well],
    ['river', m.water_river],
    ['network', m.water_network],
    ['basin', m.water_basin],
  ] as const
  const landDeals = ['sale', 'rent', 'partnership'] as const
  const equipmentDeals = ['sale', 'rent'] as const
  const stages = ['seeds', 'growth', 'flowering', 'ready', 'harvested'] as const
  const conditions = ['new', 'used_good', 'used_fair', 'needs_repair'] as const
  const opts = <T extends string>(xs: readonly T[], label: (x: T) => string) =>
    xs.map((x) => ({ id: x, name_ar: label(x), name_fr: label(x) }))
</script>

<TopAppBar
  title={editing ? m.wizard_title_edit() : m.wizard_title_new()}
  large={false}
  back={() => (step > (editing ? 1 : 0) ? step-- : history.back())}
  backLabel={m.action_back()}
/>

<div
  class="flex min-h-[calc(100dvh-3.5rem)] flex-col px-4 pb-[calc(1rem+env(safe-area-inset-bottom))]"
>
  <Stepper {steps} current={step} label={steps[step]} />

  <div class="mt-6 flex flex-1 flex-col gap-4">
    {#if step === 0}
      <h2 class="text-xl font-bold">{m.wizard_kind_question()}</h2>
      <div class="grid grid-cols-3 gap-2">
        {#each kinds as x (x.k)}
          <button
            type="button"
            aria-pressed={kind === x.k}
            onclick={() => (kind = x.k)}
            class="bg-surface flex flex-col items-center gap-2 rounded-lg border-2 p-4 font-semibold {kind ===
            x.k
              ? 'border-primary text-primary'
              : 'shadow-soft border-transparent'}"
          >
            <x.icon size={30} />{kindLabel(x.k)}
          </button>
        {/each}
      </div>
      {#if errors.kind}<p class="text-danger text-sm">{errors.kind}</p>{/if}
      <h2 class="mt-2 text-xl font-bold">{m.wizard_intent_question()}</h2>
      <div class="grid grid-cols-2 gap-2">
        {#each intents as [k, Icon, desc] (k)}
          <button
            type="button"
            aria-pressed={intent === k}
            onclick={() => (intent = k)}
            class="bg-surface flex flex-col items-start gap-1 rounded-lg border-2 p-4 text-start {intent ===
            k
              ? 'border-primary'
              : 'shadow-soft border-transparent'}"
          >
            <Icon size={24} class="text-primary" /><span class="font-semibold"
              >{intentLabel(k)}</span
            ><span class="text-text-muted text-sm">{desc()}</span>
          </button>
        {/each}
      </div>
      {#if needsFarmer}
        <Combobox
          id="farmer"
          label={m.wizard_for_farmer()}
          items={[
            ...(farmers?.data?.items ?? []),
            ...sync.items
              .filter((i) => i.op === 'create_farmer')
              .map((i) => ({ id: i.id, display_name: String(i.payload.display_name) })),
          ]}
          key={(f) => f.id}
          text={(f) => f.display_name}
          bind:value={farmerId}
          placeholder={m.select_placeholder()}
          searchPlaceholder={m.farmer_search()}
          emptyText={m.agent_no_farmers()}
          error={errors.farmer_id}
        />
      {/if}
    {:else if step === 1}
      <Input
        id="title"
        label={m.field_title()}
        bind:value={title}
        maxlength={120}
        error={errors.title}
        placeholder={intent === 'wanted' ? m.wizard_wanted_example() : ''}
      />
      {#if kind === 'crop'}
        <Combobox
          id="crop"
          label={m.field_crop_type()}
          items={crops.data ?? []}
          key={(c) => c.id}
          text={(c) => `${c.emoji ?? ''} ${placeName(c)}`}
          bind:value={cropTypeId}
          placeholder={m.select_placeholder()}
          searchPlaceholder={m.search_placeholder()}
          emptyText={m.nothing_found()}
          error={errors.crop_type_id}
        />
        {#if intent === 'offer'}
          <div>
            <p class="mb-1.5 text-sm font-medium">{m.field_stage()}</p>
            <div class="flex flex-wrap gap-2">
              {#each stages as s (s)}<Chip selected={stage === s} onclick={() => (stage = s)}
                  >{stageLabel(s)}</Chip
                >{/each}
            </div>
          </div>
        {/if}
        <Input
          id="qty"
          label={m.field_quantity_kg()}
          type="number"
          inputmode="numeric"
          bind:value={quantity}
          error={errors.estimated_quantity_kg}
        />
        {#if intent === 'offer'}
          <div class="grid grid-cols-2 gap-2">
            <Input
              id="plant"
              label={m.field_planting_date()}
              type="date"
              bind:value={plantingDate}
              error={errors.planting_date}
            />
            <Input
              id="harvest"
              label={m.field_expected_harvest()}
              type="date"
              bind:value={harvestDate}
              error={errors.expected_harvest}
            />
          </div>
        {/if}
      {:else}
        <div>
          <p class="mb-1.5 text-sm font-medium">{m.field_deal_type()}</p>
          <div class="flex flex-wrap gap-2">
            {#each kind === 'land' ? landDeals : equipmentDeals as x (x)}<Chip
                selected={deal === x}
                onclick={() => (deal = x)}>{dealLabel(x)}</Chip
              >{/each}
          </div>
        </div>
        {#if kind === 'land'}
          <Input
            id="area"
            label={m.field_area_m2()}
            type="number"
            inputmode="numeric"
            bind:value={area}
            error={errors.area_m2}
          />
          <Input id="soil" label={m.field_soil()} bind:value={soil} />
          <div>
            <p class="mb-1.5 text-sm font-medium">{m.field_water()}</p>
            <div class="flex flex-wrap gap-2">
              {#each waters as [k, l] (k)}<Chip
                  selected={water.includes(k)}
                  onclick={() =>
                    (water = water.includes(k) ? water.filter((w) => w !== k) : [...water, k])}
                  >{l()}</Chip
                >{/each}
            </div>
          </div>
          <label class="flex min-h-12 items-center gap-3"
            ><input
              type="checkbox"
              bind:checked={documents}
              class="size-5 accent-[var(--color-primary)]"
            />{m.field_has_documents()}</label
          >
        {:else}
          <Combobox
            id="eq"
            label={m.field_equipment_type()}
            items={equipment.data ?? []}
            key={(c) => c.id}
            text={(c) => `${c.emoji ?? ''} ${placeName(c)}`}
            bind:value={equipmentTypeId}
            placeholder={m.select_placeholder()}
            searchPlaceholder={m.search_placeholder()}
            emptyText={m.nothing_found()}
            error={errors.equipment_type_id}
          />
          <Combobox
            id="cond"
            label={m.field_condition()}
            items={opts(conditions, conditionLabel)}
            key={(c) => c.id}
            text={placeName}
            bind:value={condition}
            placeholder={m.select_placeholder()}
            searchPlaceholder={m.search_placeholder()}
            emptyText={m.nothing_found()}
          />
          <Input
            id="year"
            label={m.field_year()}
            type="number"
            inputmode="numeric"
            bind:value={year}
            error={errors.year}
          />
        {/if}
      {/if}
      <Textarea
        id="desc"
        label={m.field_description()}
        bind:value={description}
        rows={5}
        error={errors.description}
      />
    {:else if step === 2}
      <p class="text-sm font-medium">{m.field_photos()}</p>
      <ImagePicker
        images={photos}
        addLabel={m.photo_add()}
        removeLabel={m.photo_remove()}
        moveLabel={m.photo_move()}
        onadd={addPhotos}
        onremove={(k) => (photos = photos.filter((p) => p.key !== k))}
        onmove={(a, b) => {
          const [x] = photos.splice(a, 1)
          photos.splice(b, 0, x)
        }}
      />
      {#if errors.media_ids}<p class="text-danger text-sm">{errors.media_ids}</p>{/if}
      <Textarea
        id="yt"
        label={m.field_youtube()}
        hint={m.field_youtube_hint()}
        bind:value={youtube}
        rows={3}
        dir="ltr"
        error={errors.youtube_urls}
      />
    {:else if step === 3}
      <LocationPicker
        bind:value={location}
        onplace={(p) => {
          wilaya = p.wilaya_code
          commune = p.commune_id
        }}
      />
      <Combobox
        id="wilaya"
        label={m.field_wilaya()}
        items={wilayas.data ?? []}
        key={(w) => w.code}
        text={(w) => `${String(w.code).padStart(2, '0')} · ${placeName(w)}`}
        bind:value={wilaya}
        onchange={() => (commune = null)}
        placeholder={m.select_placeholder()}
        searchPlaceholder={m.search_placeholder()}
        emptyText={m.nothing_found()}
        error={errors.wilaya_code}
      />
      <Combobox
        id="commune"
        label={m.field_commune_optional()}
        items={communes.data ?? []}
        key={(c) => c.id}
        text={placeName}
        bind:value={commune}
        disabled={!wilaya}
        placeholder={m.select_placeholder()}
        searchPlaceholder={m.search_placeholder()}
        emptyText={m.nothing_found()}
        error={errors.commune_id}
      />
    {:else if step === 4}
      <PriceInput id="price" label={m.field_price()} bind:centimes={price} error={errors.price} />
      {#if units.length > 1}
        <div>
          <p class="mb-1.5 text-sm font-medium">{m.field_price_unit()}</p>
          <div class="flex flex-wrap gap-2">
            {#each units as u (u)}<Chip selected={unit === u} onclick={() => (unit = u)}
                >{unitLabel(u) || '∑'}</Chip
              >{/each}
          </div>
        </div>
      {/if}
      <label class="flex min-h-12 items-center gap-3"
        ><input
          type="checkbox"
          bind:checked={negotiable}
          class="size-5 accent-[var(--color-primary)]"
        />{m.field_negotiable()}</label
      >
    {:else}
      <div class="bg-surface shadow-soft rounded-lg p-4">
        <p class="text-text-muted text-sm">{intentLabel(intent)} · {kind ? kindLabel(kind) : ''}</p>
        <h2 class="mt-1 text-xl font-bold">{title}</h2>
        <p class="text-primary mt-1 font-bold">
          {priceText(price ? { dzd_centimes: price, unit } : null, negotiable)}
        </p>
        <p class="mt-2 whitespace-pre-line text-sm">{description}</p>
        {#if photos.length}<div class="mt-3 flex gap-2 overflow-x-auto">
            {#each photos as p (p.key)}<img
                src={p.preview}
                alt=""
                class="size-16 rounded-sm object-cover"
              />{/each}
          </div>{/if}
      </div>
      {#if !editing}<p class="text-text-muted text-sm">{m.listing_pending_note()}</p>{/if}
    {/if}
  </div>

  <div class="bg-bg sticky bottom-0 mt-6 pt-2">
    {#if step < 5}
      <Button size="lg" block onclick={next} disabled={photos.some((p) => p.progress < 1)}
        >{m.action_next()}</Button
      >
    {:else}
      <Button size="lg" block loading={busy} onclick={() => submit()}
        >{editing ? m.action_save() : m.wizard_submit()}</Button
      >
    {/if}
  </div>
</div>

<Dialog bind:open={conflict} title={m.conflict_title()}>
  {m.conflict_text()}
  {#snippet actions()}
    <Button
      variant="ghost"
      onclick={() => {
        conflict = false
        qc.invalidateQueries({ queryKey: ['listings'] })
        goto(`/listings/${existing!.id}`, { replaceState: true })
      }}>{m.conflict_keep_server()}</Button
    >
    <Button
      onclick={() => {
        conflict = false
        submit(true)
      }}>{m.conflict_keep_mine()}</Button
    >
  {/snippet}
</Dialog>
