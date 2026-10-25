<script lang="ts">
  import { Heart, Megaphone } from '@lucide/svelte'
  import { Button } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import Market from './Market.svelte'
</script>

<Market title={m.buyer_home_title()}>
  {#snippet extra()}
    <div class="grid grid-cols-2 gap-2 px-4 pb-2">
      <Button variant="secondary" href="/listings/new?intent=wanted"
        ><Megaphone size={18} />{m.buyer_post_wanted()}</Button
      >
      <Button variant="ghost" href="/favorites"><Heart size={18} />{m.buyer_favorites()}</Button>
    </div>
  {/snippet}
</Market>
