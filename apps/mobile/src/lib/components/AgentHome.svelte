<script lang="ts">
  import { createMutation, useQueryClient } from '@tanstack/svelte-query'
  import { Plus, Sprout, UserPlus } from '@lucide/svelte'
  import { Avatar, Button, Card, Tabs, toasts, haptic } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { session } from '#lib/session.svelte'
  import { myListings, myMandates, incomingRequests, myFarmers, keys } from '#lib/queries'
  import { requestTypeLabel } from '#lib/labels'
  import { ago } from '#lib/format'
  import QueryState from './QueryState.svelte'
  import { askPushOnce } from '#lib/push'
  import { sync } from '#lib/sync/engine.svelte'
  import ListingTile from './ListingTile.svelte'
  import Section from './Section.svelte'

  const listings = myListings()
  const mandates = myMandates()
  const incoming = incomingRequests()
  const farmers = myFarmers()
  const qc = useQueryClient()
  let status = $state<'pending' | 'approved' | 'rejected'>('pending')

  const requests = $derived(mandates.data?.filter((x) => x.status === 'requested') ?? [])
  const pendingIncoming = $derived(incoming.data?.items.filter((r) => r.status === 'pending') ?? [])

  const decide = createMutation(() => ({
    mutationFn: ({ id, accept }: { id: string; accept: boolean }) =>
      unwrap(
        api.POST(accept ? '/v1/mandates/{id}/accept' : '/v1/mandates/{id}/decline', {
          params: { path: { id } },
        }),
      ),
    onSuccess: () => {
      haptic()
      void askPushOnce()
      qc.invalidateQueries({ queryKey: keys.mandates })
      qc.invalidateQueries({ queryKey: keys.myFarmers })
    },
    onError: (e) => toasts.show(errorMessage(e), 'error'),
  }))
</script>

<header class="px-4 pb-2 pt-[calc(1rem+env(safe-area-inset-top))]">
  <h1 class="text-2xl font-bold">
    {m.agent_home_title({ name: session.user?.display_name ?? '' })}
  </h1>
</header>

<div class="grid grid-cols-2 gap-3 px-4 pt-2">
  <Button size="lg" href="/listings/new?kind=crop"><Sprout size={20} />{m.agent_new_crop()}</Button>
  <Button size="lg" variant="secondary" href="/farmers/new"
    ><UserPlus size={20} />{m.agent_add_farmer()}</Button
  >
</div>

{#if requests.length}
  <Section title={m.agent_mandate_requests()}>
    <div class="flex flex-col gap-2 px-4">
      {#each requests as r (r.id)}
        <Card>
          <div class="flex items-center gap-3">
            <Avatar name={r.farmer_name} />
            <div class="flex-1">
              <p class="font-semibold">{r.farmer_name}</p>
              <p class="text-text-muted text-sm">
                {ago(r.requested_at)}{r.commission_pct != null ? ` · ${r.commission_pct}%` : ''}
              </p>
            </div>
          </div>
          <div class="mt-3 grid grid-cols-2 gap-2">
            <Button
              variant="ghost"
              size="sm"
              onclick={() => decide.mutate({ id: r.id, accept: false })}
              >{m.mandate_decline()}</Button
            >
            <Button size="sm" onclick={() => decide.mutate({ id: r.id, accept: true })}
              >{m.mandate_accept()}</Button
            >
          </div>
        </Card>
      {/each}
    </div>
  </Section>
{/if}

{#if pendingIncoming.length}
  <Section title={m.agent_incoming()}>
    {#snippet action()}<a href="/requests" class="text-primary text-sm font-semibold"
        >{m.action_load_more()}</a
      >{/snippet}
    <div class="flex flex-col gap-2 px-4">
      {#each pendingIncoming.slice(0, 3) as r (r.id)}
        <Card href="/requests/{r.id}">
          <p class="font-semibold">{r.listing_title}</p>
          <p class="text-text-muted text-sm">
            {requestTypeLabel(r.type)} · {r.from_name ?? ''} · {ago(r.created_at)}
          </p>
        </Card>
      {/each}
    </div>
  </Section>
{/if}

<Section title={m.agent_my_farmers()}>
  {#snippet action()}<a href="/farmers" class="text-primary text-sm font-semibold"
      >{m.action_load_more()}</a
    >{/snippet}
  <QueryState
    query={farmers}
    empty={{ title: m.agent_no_farmers() }}
    isEmpty={(d) => d.items.length === 0}
  >
    {#snippet children(d)}
      <div class="flex gap-3 overflow-x-auto px-4 pb-1">
        {#each d.items.slice(0, 12) as f (f.id)}
          <a
            href="/farmers/{f.id}"
            class="flex w-20 shrink-0 flex-col items-center gap-1 text-center text-sm"
          >
            <Avatar name={f.display_name} size={56} /><span class="line-clamp-2"
              >{f.display_name}</span
            >
          </a>
        {/each}
      </div>
    {/snippet}
  </QueryState>
</Section>

<Section title={m.agent_my_listings()}>
  {#snippet action()}<Button size="sm" variant="ghost" href="/listings/new"
      ><Plus size={16} /></Button
    >{/snippet}
  <div class="px-4 pb-3">
    <Tabs
      bind:value={status}
      tabs={[
        { key: 'pending', label: m.status_pending() },
        { key: 'approved', label: m.status_approved() },
        { key: 'rejected', label: m.status_rejected() },
      ]}
    />
  </div>
  <QueryState query={listings}>
    {#snippet children(d)}
      {@const items = d.items.filter((l) => l.status === status)}
      {@const drafts = status === 'pending' ? sync.drafts : []}
      {#if items.length || drafts.length}
        <div class="grid grid-cols-2 gap-3 px-4">
          {#each drafts as l (l.id)}<ListingTile listing={l} offline />{/each}
          {#each items as l (l.id)}<ListingTile listing={l} />{/each}
        </div>
      {:else}
        <p class="text-text-muted px-4 py-6 text-center">{m.state_empty()}</p>
      {/if}
    {/snippet}
  </QueryState>
</Section>
