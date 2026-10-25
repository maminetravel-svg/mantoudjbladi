<script lang="ts">
  import type { Snippet } from 'svelte'
  let { title, action, children }: { title: string; action?: Snippet; children: Snippet } = $props()
</script>

<section class="mt-6">
  <div class="mb-2 flex items-center justify-between px-4">
    <h2 class="text-lg font-semibold">{title}</h2>
    {#if action}{@render action()}{/if}
  </div>
  {@render children()}
</section>
