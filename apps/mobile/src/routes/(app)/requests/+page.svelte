<script lang="ts">
  import { Tabs, TopAppBar } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { session } from '#lib/session.svelte'
  import { incomingRequests, outgoingRequests } from '#lib/queries'
  import QueryState from '#lib/components/QueryState.svelte'
  import RequestCard from '#lib/components/RequestCard.svelte'

  // Buyers mostly send; Farmers and Agents mostly receive.
  let tab = $state<'incoming' | 'outgoing'>(session.role === 'buyer' ? 'outgoing' : 'incoming')
  const incoming = incomingRequests()
  const outgoing = outgoingRequests()
  const pending = $derived(incoming.data?.items.filter((r) => r.status === 'pending').length)
</script>

<TopAppBar title={m.requests_title()} />
<div class="px-4 pb-3">
  <Tabs
    bind:value={tab}
    tabs={[
      { key: 'incoming', label: m.requests_incoming(), count: pending },
      { key: 'outgoing', label: m.requests_outgoing() },
    ]}
  />
</div>
{#key tab}
  <QueryState
    query={tab === 'incoming' ? incoming : outgoing}
    empty={{
      title: tab === 'incoming' ? m.requests_empty_incoming() : m.requests_empty_outgoing(),
    }}
    isEmpty={(d) => d.items.length === 0}
  >
    {#snippet children(d)}
      <div class="flex flex-col gap-3 px-4">
        {#each d.items as r (r.id)}<RequestCard {r} incoming={tab === 'incoming'} />{/each}
      </div>
    {/snippet}
  </QueryState>
{/key}
