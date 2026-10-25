<script lang="ts">
  import { Star } from '@lucide/svelte'
  // Read-only when `onrate` is absent.
  let {
    value = 0,
    label,
    size = 18,
    onrate,
  }: { value?: number; label: string; size?: number; onrate?: (n: number) => void } = $props()
</script>

<div
  class="inline-flex items-center gap-0.5"
  role={onrate ? 'radiogroup' : 'img'}
  aria-label={label}
>
  {#each [1, 2, 3, 4, 5] as n (n)}
    {@const on = n <= Math.round(value)}
    {#if onrate}
      <button
        type="button"
        role="radio"
        aria-checked={n === value}
        aria-label={String(n)}
        onclick={() => onrate(n)}
        class="p-1.5"
      >
        <Star size={size + 10} class={on ? 'fill-accent text-accent' : 'text-border'} />
      </button>
    {:else}
      <Star {size} class={on ? 'fill-accent text-accent' : 'text-border'} />
    {/if}
  {/each}
</div>
