<script lang="ts">
  import { createMutation, useQueryClient } from '@tanstack/svelte-query'
  import { Plus, MapPinned, ArrowLeftRight } from '@lucide/svelte'
  import { Avatar, Button, Card, Dialog, StatusPill, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { session } from '#lib/session.svelte'
  import { myListings, myMandates, incomingRequests, keys } from '#lib/queries'
  import { statusLabel } from '#lib/labels'
  import QueryState from './QueryState.svelte'
  import ListingTile from './ListingTile.svelte'
  import Section from './Section.svelte'

  const listings = myListings()
  const mandates = myMandates()
  const incoming = incomingRequests()
  const qc = useQueryClient()

  const pending = $derived(incoming.data?.items.filter((r) => r.status === 'pending').length ?? 0)
  const active = $derived(mandates.data?.find((x) => x.status === 'active'))
  const requested = $derived(mandates.data?.find((x) => x.status === 'requested'))
  let confirmEnd = $state(false)

  const end = createMutation(() => ({
    mutationFn: (id: string) =>
      unwrap(api.POST('/v1/mandates/{id}/end', { params: { path: { id } } })),
    onSuccess: () => qc.invalidateQueries({ queryKey: keys.mandates }),
    onError: (e) => toasts.show(errorMessage(e), 'error'),
  }))
</script>

<header class="px-4 pb-2 pt-[calc(1rem+env(safe-area-inset-top))]">
  <h1 class="text-2xl font-bold">
    {m.farmer_home_title({ name: session.user?.display_name ?? '' })}
  </h1>
</header>

{#if pending}
  <a
    href="/requests"
    class="bg-accent text-on-accent shadow-soft mx-4 mt-2 flex items-center gap-3 rounded-lg p-4 font-semibold"
  >
    <ArrowLeftRight size={20} />{m.farmer_pending_requests({ count: pending })}
  </a>
{/if}

<Section title={m.farmer_my_agent()}>
  <div class="px-4">
    {#if active}
      <Card>
        <div class="flex items-center gap-3">
          <Avatar name={active.agent_name} />
          <div class="flex-1">
            <p class="font-semibold">{active.agent_name}</p>
            <StatusPill status="active" label={statusLabel('active')} />
          </div>
          <Button variant="ghost" size="sm" onclick={() => (confirmEnd = true)}
            >{m.farmer_end_mandate()}</Button
          >
        </div>
      </Card>
    {:else if requested}
      <Card
        ><p class="text-text-muted">
          {m.farmer_mandate_pending({ name: requested.agent_name ?? '' })}
        </p></Card
      >
    {:else}
      <Card href="/agents">
        <div class="flex items-center gap-3">
          <span
            class="bg-primary-soft text-on-primary-soft flex size-12 items-center justify-center rounded-md"
            ><MapPinned /></span
          >
          <div>
            <p class="font-semibold">{m.farmer_find_agent()}</p>
            <p class="text-text-muted text-sm">{m.farmer_find_agent_desc()}</p>
          </div>
        </div>
      </Card>
    {/if}
  </div>
</Section>

<Section title={m.farmer_my_crops()}>
  {#snippet action()}<Button size="sm" variant="secondary" href="/listings/new?kind=crop"
      ><Plus size={16} />{m.farmer_add_crop()}</Button
    >{/snippet}
  <QueryState
    query={listings}
    empty={{ title: m.farmer_no_crops() }}
    isEmpty={(d) => d.items.length === 0}
  >
    {#snippet children(d)}
      <div class="grid grid-cols-2 gap-3 px-4">
        {#each d.items as l (l.id)}<ListingTile listing={l} showStatus />{/each}
      </div>
    {/snippet}
  </QueryState>
</Section>

<Dialog bind:open={confirmEnd} title={m.farmer_end_mandate()}>
  {m.farmer_end_mandate_confirm()}
  {#snippet actions()}
    <Button variant="ghost" onclick={() => (confirmEnd = false)}>{m.action_cancel()}</Button>
    <Button
      variant="danger"
      loading={end.isPending}
      onclick={() => active && end.mutate(active.id, { onSettled: () => (confirmEnd = false) })}
      >{m.action_confirm()}</Button
    >
  {/snippet}
</Dialog>
