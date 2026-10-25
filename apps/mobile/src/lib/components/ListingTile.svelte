<script lang="ts">
  import { Badge, ListingCard, StatusPill } from '@mfb/ui'
  import { CloudOff } from '@lucide/svelte'
  import type { ListingSummary } from '#lib/queries'
  import { m } from '#lib/paraglide/messages.js'
  import { kindLabel, priceText, stageLabel, dealLabel, statusLabel } from '#lib/labels'
  import { wilayaName, wilayasQuery } from '#lib/geo'
  import { number } from '#lib/format'

  let {
    listing,
    showStatus = false,
    offline = false,
  }: { listing: ListingSummary; showStatus?: boolean; offline?: boolean } = $props()
  const wilayas = wilayasQuery()
  const place = $derived(
    wilayaName(wilayas.data, listing.wilaya_code) +
      (listing.distance_km != null
        ? ` · ${m.km_away({ km: number(Math.round(listing.distance_km)) })}`
        : ''),
  )
</script>

<ListingCard
  href="/listings/{listing.id}"
  title={listing.title}
  cover={listing.cover}
  price={priceText(listing.price, listing.negotiable)}
  {place}
>
  {#snippet badges()}
    {#if offline}<Badge tone="info"><CloudOff size={12} />{m.status_draft_offline()}</Badge>
    {:else if showStatus}<StatusPill
        status={listing.status}
        label={statusLabel(listing.status)}
      />{/if}
    {#if listing.intent === 'wanted'}<Badge tone="accent">{m.intent_wanted()}</Badge>{:else}<Badge
        tone="primary">{kindLabel(listing.kind)}</Badge
      >{/if}
    {#if listing.stage}<Badge>{stageLabel(listing.stage)}</Badge>{/if}
    {#if listing.deal_type}<Badge>{dealLabel(listing.deal_type)}</Badge>{/if}
  {/snippet}
</ListingCard>
