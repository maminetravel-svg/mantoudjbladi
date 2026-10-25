<script lang="ts">
  import { EmptyState, TopAppBar } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { favorites } from '#lib/favorites.svelte'
  import ListingTile from '#lib/components/ListingTile.svelte'
</script>

<TopAppBar
  title={m.buyer_favorites()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
{#if favorites.items.length}
  <div class="grid grid-cols-2 gap-3 p-4">
    {#each favorites.items as l (l.id)}<ListingTile listing={l} />{/each}
  </div>
{:else}
  <EmptyState title={m.favorites_empty()} />
{/if}
