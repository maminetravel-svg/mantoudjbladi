<script lang="ts">
  import { goto } from '$app/navigation'
  import { Sprout, Handshake, ShoppingBasket, Check, LocateFixed } from '@lucide/svelte'
  import { Button, Combobox, Input, Stepper, haptic, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage, fieldMessage, ApiError } from '#lib/api'
  import { session, type Role } from '#lib/session.svelte'
  import { wilayasQuery, communesQuery, placeName } from '#lib/geo'
  import { currentPosition, type LatLng } from '#lib/location'

  let step = $state(0)
  let role = $state<Role>()
  let name = $state(session.user?.display_name ?? '')
  let wilaya = $state<number | null>(null)
  let commune = $state<number | null>(null)
  let location = $state<LatLng | null>(null)
  let locating = $state(false)
  let busy = $state(false)
  let errors = $state<Record<string, string>>({})

  const wilayas = wilayasQuery()
  const communes = communesQuery(() => wilaya)

  const roles = [
    { r: 'farmer' as const, icon: Sprout, title: m.role_farmer, desc: m.role_farmer_desc },
    { r: 'agent' as const, icon: Handshake, title: m.role_agent, desc: m.role_agent_desc },
    { r: 'buyer' as const, icon: ShoppingBasket, title: m.role_buyer, desc: m.role_buyer_desc },
  ]

  async function locate() {
    locating = true
    try {
      location = await currentPosition()
      const place = await unwrap(api.GET('/v1/geo/locate', { params: { query: location } }))
      wilaya = place.wilaya_code
      commune = place.commune_id
      toasts.show(
        m.location_found({
          place: placeName({ name_ar: place.commune_name_ar, name_fr: place.commune_name_fr }),
        }),
        'success',
      )
    } catch (e) {
      toasts.show(errorMessage(e), 'error')
    } finally {
      locating = false
    }
  }

  async function finish() {
    errors = {}
    if (name.trim().length < 2) errors.display_name = m.field_length()
    if (!wilaya) errors.wilaya_code = m.field_required()
    if (Object.keys(errors).length) return
    busy = true
    try {
      await unwrap(
        api.POST('/v1/auth/onboarding', {
          body: {
            role: role!,
            display_name: name.trim(),
            wilaya_code: wilaya!,
            commune_id: commune,
            location,
          },
        }),
      )
      await session.setUser(await unwrap(api.GET('/v1/me')))
      haptic('success')
      goto('/', { replaceState: true })
    } catch (e) {
      if (e instanceof ApiError && Object.keys(e.fields).length) {
        errors = Object.fromEntries(Object.entries(e.fields).map(([k, v]) => [k, fieldMessage(v)!]))
      } else toasts.show(errorMessage(e), 'error')
    } finally {
      busy = false
    }
  }
</script>

<Stepper
  steps={[m.onboarding_role_title(), m.onboarding_profile_title()]}
  current={step}
  label={m.onboarding_role_title()}
/>

{#if step === 0}
  <h1 class="mt-6 text-2xl font-bold">{m.onboarding_role_title()}</h1>
  <p class="text-text-muted mt-1">{m.onboarding_role_subtitle()}</p>
  <div class="mt-6 flex flex-col gap-3" role="radiogroup">
    {#each roles as x (x.r)}
      <button
        role="radio"
        aria-checked={role === x.r}
        onclick={() => (role = x.r)}
        class="bg-surface flex items-center gap-4 rounded-lg border-2 p-4 text-start transition active:scale-[0.99]
          {role === x.r ? 'border-primary' : 'shadow-soft border-transparent'}"
      >
        <span
          class="flex size-14 shrink-0 items-center justify-center rounded-md {role === x.r
            ? 'bg-primary text-on-primary'
            : 'bg-primary-soft text-on-primary-soft'}"
        >
          <x.icon size={28} />
        </span>
        <span class="flex-1">
          <span class="block text-lg font-semibold">{x.title()}</span>
          <span class="text-text-muted block text-sm">{x.desc()}</span>
        </span>
        {#if role === x.r}<Check class="text-primary" />{/if}
      </button>
    {/each}
  </div>
  <div class="mt-auto pt-8">
    <Button size="lg" block disabled={!role} onclick={() => (step = 1)}
      >{m.action_continue()}</Button
    >
  </div>
{:else}
  <h1 class="mt-6 text-2xl font-bold">{m.onboarding_profile_title()}</h1>
  <div class="mt-6 flex flex-col gap-4">
    <Input
      id="name"
      label={m.field_display_name()}
      bind:value={name}
      autocomplete="name"
      error={errors.display_name}
    />
    <Button variant="secondary" onclick={locate} loading={locating}
      ><LocateFixed size={18} />{m.use_my_location()}</Button
    >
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
  </div>
  <div class="mt-auto flex gap-2 pt-8">
    <Button variant="ghost" size="lg" onclick={() => (step = 0)}>{m.action_back()}</Button>
    <Button size="lg" block loading={busy} onclick={finish}>{m.action_continue()}</Button>
  </div>
{/if}
