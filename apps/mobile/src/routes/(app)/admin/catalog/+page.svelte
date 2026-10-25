<script lang="ts">
  import { createMutation, useQueryClient } from '@tanstack/svelte-query'
  import { Plus } from '@lucide/svelte'
  import type { Schemas } from '@mfb/api-client'
  import { BottomSheet, Button, Card, Input, Tabs, TopAppBar, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { cropTypes, equipmentTypes } from '#lib/queries'

  let tab = $state<'crop' | 'equipment'>('crop')
  const crops = cropTypes()
  const equipment = equipmentTypes()
  const list = $derived((tab === 'crop' ? crops.data : equipment.data) ?? [])
  const qc = useQueryClient()

  let open = $state(false)
  let entry = $state<Schemas['CatalogEntry']>({ key: '', name_ar: '', name_fr: '', emoji: '' })
  const edit = (c?: Schemas['CatalogItem']) => {
    entry = c
      ? { key: c.key, name_ar: c.name_ar, name_fr: c.name_fr, emoji: c.emoji ?? '' }
      : { key: '', name_ar: '', name_fr: '', emoji: '' }
    open = true
  }
  const save = createMutation(() => ({
    mutationFn: () =>
      unwrap(
        api.PUT(
          tab === 'crop' ? '/v1/admin/catalog/crop-types' : '/v1/admin/catalog/equipment-types',
          { body: { ...entry, emoji: entry.emoji || null } },
        ),
      ),
    onSuccess: () => {
      open = false
      qc.invalidateQueries({ queryKey: ['catalog'] })
      toasts.show(m.profile_saved(), 'success')
    },
    onError: (e) => toasts.show(errorMessage(e), 'error'),
  }))
</script>

<TopAppBar
  title={m.admin_catalog()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
>
  {#snippet actions()}<Button size="sm" variant="ghost" onclick={() => edit()}
      ><Plus size={18} /></Button
    >{/snippet}
</TopAppBar>
<div class="px-4 pb-3">
  <Tabs
    bind:value={tab}
    tabs={[
      { key: 'crop', label: m.field_crop_type() },
      { key: 'equipment', label: m.field_equipment_type() },
    ]}
  />
</div>
<div class="flex flex-col gap-2 px-4">
  {#each list as c (c.id)}
    <Card
      ><button class="flex w-full items-center gap-3 text-start" onclick={() => edit(c)}>
        <span class="text-2xl">{c.emoji ?? '•'}</span><span class="flex-1"
          ><span class="block font-semibold">{c.name_ar}</span><span class="text-text-muted text-sm"
            >{c.name_fr} · {c.key}</span
          ></span
        >
      </button></Card
    >
  {/each}
</div>

<BottomSheet bind:open title={m.admin_catalog()}>
  <div class="flex flex-col gap-3">
    <Input id="key" label={m.admin_catalog_key()} bind:value={entry.key} dir="ltr" />
    <Input id="ar" label={m.admin_catalog_name_ar()} bind:value={entry.name_ar} dir="rtl" />
    <Input id="fr" label={m.admin_catalog_name_fr()} bind:value={entry.name_fr} dir="ltr" />
    <Input id="emoji" label={m.admin_catalog_emoji()} bind:value={entry.emoji} />
  </div>
  {#snippet footer()}<Button
      block
      loading={save.isPending}
      disabled={!entry.key || !entry.name_ar || !entry.name_fr}
      onclick={() => save.mutate()}>{m.action_save()}</Button
    >{/snippet}
</BottomSheet>
