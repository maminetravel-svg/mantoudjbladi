<script lang="ts">
  import { page } from '$app/state'
  import { EmptyState, Skeleton, TopAppBar } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { incomingRequests, outgoingRequests } from '#lib/queries'
  import RequestCard from '#lib/components/RequestCard.svelte'

  // Opened from a notification: find the request on either side.
  const incoming = incomingRequests()
  const outgoing = outgoingRequests()
  const found = $derived.by(() => {
    const i = incoming.data?.items.find((r) => r.id === page.params.id)
    if (i) return { r: i, incoming: true }
    const o = outgoing.data?.items.find((r) => r.id === page.params.id)
    return o ? { r: o, incoming: false } : null
  })
</script>

<TopAppBar
  title={m.requests_title()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
<div class="p-4">
  {#if found}
    <RequestCard r={found.r} incoming={found.incoming} />
  {:else if incoming.isPending || outgoing.isPending}
    <Skeleton class="h-40 w-full rounded-lg" />
  {:else}
    <EmptyState kind="search" title={m.error_not_found()} />
  {/if}
</div>
