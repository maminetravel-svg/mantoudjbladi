<script lang="ts">
  import { goto } from '$app/navigation'
  import { useQueryClient } from '@tanstack/svelte-query'
  import { Button, Combobox, Input, PhoneInput, Textarea, TopAppBar, toasts, haptic } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage, fieldMessage, ApiError } from '#lib/api'
  import { session } from '#lib/session.svelte'
  import { keys } from '#lib/queries'
  import { wilayasQuery, communesQuery, placeName } from '#lib/geo'
  import { sync, isOffline, LOCAL } from '#lib/sync/engine.svelte'

  // Agents register Farmers who have no login; works offline through the queue.
  let name = $state('')
  let phone = $state('')
  let bio = $state('')
  let wilaya = $state<number | null>(session.user?.wilaya_code ?? null)
  let commune = $state<number | null>(null)
  let busy = $state(false)
  let errors = $state<Record<string, string | undefined>>({})
  const wilayas = wilayasQuery()
  const communes = communesQuery(() => wilaya)
  const qc = useQueryClient()

  async function save() {
    errors = {}
    if (name.trim().length < 2) errors.display_name = m.field_length()
    if (!wilaya) errors.wilaya_code = m.field_required()
    if (Object.keys(errors).length) return
    busy = true
    const ref = crypto.randomUUID()
    const body = {
      display_name: name.trim(),
      phone: phone || null,
      bio: bio.trim() || null,
      wilaya_code: wilaya!,
      commune_id: commune,
    }
    try {
      const f = await unwrap(api.POST('/v1/farmers', { body: { ...body, client_ref: ref } }))
      qc.invalidateQueries({ queryKey: keys.myFarmers })
      haptic('success')
      toasts.show(m.farmer_added(), 'success')
      goto(`/farmers/${f.id}`, { replaceState: true })
    } catch (e) {
      if (isOffline(e)) {
        await sync.enqueue('create_farmer', body, [], `${LOCAL}${ref}`)
        toasts.show(m.wizard_saved_offline(), 'info')
        goto('/farmers', { replaceState: true })
      } else if (e instanceof ApiError && Object.keys(e.fields).length) {
        errors = Object.fromEntries(Object.entries(e.fields).map(([k, v]) => [k, fieldMessage(v)]))
      } else toasts.show(errorMessage(e), 'error')
    } finally {
      busy = false
    }
  }
</script>

<TopAppBar
  title={m.agent_add_farmer()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
<div class="flex flex-col gap-4 p-4">
  <Input id="name" label={m.field_display_name()} bind:value={name} error={errors.display_name} />
  <PhoneInput id="phone" label={m.field_phone_optional()} bind:value={phone} error={errors.phone} />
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
  <Textarea id="bio" label={m.field_bio()} rows={3} bind:value={bio} />
  <Button size="lg" block loading={busy} onclick={save}>{m.action_save()}</Button>
</div>
