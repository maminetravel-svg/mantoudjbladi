<script lang="ts">
  import { goto } from '$app/navigation'
  import { Button, Combobox, Input, TopAppBar, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage, fieldMessage, ApiError } from '#lib/api'
  import { session } from '#lib/session.svelte'
  import { wilayasQuery, communesQuery, placeName } from '#lib/geo'

  let name = $state(session.user?.display_name ?? '')
  let wilaya = $state<number | null>(session.user?.wilaya_code ?? null)
  let commune = $state<number | null>(session.user?.commune_id ?? null)
  let busy = $state(false)
  let errors = $state<Record<string, string | undefined>>({})
  const wilayas = wilayasQuery()
  const communes = communesQuery(() => wilaya)

  async function save() {
    busy = true
    errors = {}
    try {
      await session.setUser(
        await unwrap(
          api.PATCH('/v1/me', {
            body: { display_name: name, wilaya_code: wilaya, commune_id: commune },
          }),
        ),
      )
      toasts.show(m.profile_saved(), 'success')
      goto('/profile', { replaceState: true })
    } catch (e) {
      if (e instanceof ApiError && Object.keys(e.fields).length)
        errors = Object.fromEntries(Object.entries(e.fields).map(([k, v]) => [k, fieldMessage(v)]))
      else toasts.show(errorMessage(e), 'error')
    } finally {
      busy = false
    }
  }
</script>

<TopAppBar
  title={m.profile_edit()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
<div class="flex flex-col gap-4 p-4">
  <Input id="name" label={m.field_display_name()} bind:value={name} error={errors.display_name} />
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
  <Button size="lg" block loading={busy} onclick={save}>{m.action_save()}</Button>
</div>
