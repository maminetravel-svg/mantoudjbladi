<script lang="ts">
  import type { Snippet } from 'svelte'
  let {
    children,
    padded = true,
    href,
    class: cls = '',
  }: { children: Snippet; padded?: boolean; href?: string; class?: string } = $props()
  const c = $derived(`block rounded-lg bg-surface shadow-soft ${padded ? 'p-4' : ''} ${cls}`)
</script>

{#if href}
  <a {href} class="{c} transition active:scale-[0.99]">{@render children()}</a>
{:else}
  <div class={c}>{@render children()}</div>
{/if}
