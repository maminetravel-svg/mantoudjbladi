<script lang="ts">
  import { createQuery, createMutation, useQueryClient } from '@tanstack/svelte-query'
  import { BadgeCheck } from '@lucide/svelte'
  import type { Schemas } from '@mfb/api-client'
  import {
    Avatar,
    Badge,
    BottomSheet,
    Button,
    Card,
    Input,
    RatingStars,
    TopAppBar,
    toasts,
  } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { session } from '#lib/session.svelte'
  import { keys } from '#lib/queries'
  import { currentPosition, type LatLng } from '#lib/location'
  import { number } from '#lib/format'
  import QueryState from '#lib/components/QueryState.svelte'

  // Nearby Agents by GPS, or by the Farmer's wilaya when location is unavailable.
  let pos = $state<LatLng | null>(null)
  currentPosition()
    .then((p) => (pos = p))
    .catch(() => {})
  const agents = createQuery(() => ({
    queryKey: ['agents', 'nearby', pos, session.user?.wilaya_code],
    queryFn: () =>
      unwrap(
        api.GET('/v1/agents/nearby', {
          params: {
            query: pos
              ? { lat: pos.lat, lng: pos.lng, radius_km: 100 }
              : { wilaya_code: session.user?.wilaya_code ?? undefined },
          },
        }),
      ),
  }))
  const qc = useQueryClient()
  let chosen = $state<Schemas['AgentCard'] | null>(null)
  let open = $state(false)
  let commission = $state<number | null>(null)

  const request = createMutation(() => ({
    mutationFn: () =>
      unwrap(
        api.POST('/v1/mandates', {
          body: { agent_id: chosen!.id, commission_pct: commission ? Number(commission) : null },
        }),
      ),
    onSuccess: () => {
      open = false
      toasts.show(m.mandate_requested_toast(), 'success')
      qc.invalidateQueries({ queryKey: keys.mandates })
      history.back()
    },
    onError: (e) => toasts.show(errorMessage(e), 'error'),
  }))
</script>

<TopAppBar
  title={m.agents_title()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
<QueryState query={agents} empty={{ title: m.agents_empty() }}>
  {#snippet children(list)}
    <div class="flex flex-col gap-3 p-4">
      {#each list as a (a.id)}
        <Card>
          <div class="flex items-center gap-3">
            <Avatar name={a.display_name} size={52} />
            <div class="flex-1">
              <p class="flex items-center gap-1 font-semibold">
                {a.display_name}{#if a.verified}<BadgeCheck
                    size={18}
                    class="text-primary"
                    aria-label={m.agent_verified()}
                  />{/if}
              </p>
              <div class="text-text-muted flex flex-wrap items-center gap-2 text-sm">
                {#if a.rating_count}<RatingStars
                    value={a.rating_avg ?? 0}
                    label={String(a.rating_avg)}
                    size={14}
                  />{/if}
                <span>{m.agent_farmers_count({ count: a.farmers_count })}</span>
                {#if a.distance_km != null}<Badge
                    >{m.km_away({ km: number(Math.round(a.distance_km)) })}</Badge
                  >{/if}
              </div>
            </div>
          </div>
          {#if a.bio}<p class="mt-2 text-sm">{a.bio}</p>{/if}
          <Button
            block
            size="sm"
            class="mt-3"
            onclick={() => {
              chosen = a
              open = true
            }}>{m.agent_request_mandate()}</Button
          >
        </Card>
      {/each}
    </div>
  {/snippet}
</QueryState>

<BottomSheet bind:open title={chosen?.display_name ?? ''}>
  <Input
    id="commission"
    label={m.field_commission()}
    type="number"
    inputmode="decimal"
    min="0"
    max="50"
    bind:value={commission}
  />
  {#snippet footer()}<Button
      block
      size="lg"
      loading={request.isPending}
      onclick={() => request.mutate()}>{m.agent_request_mandate()}</Button
    >{/snippet}
</BottomSheet>
