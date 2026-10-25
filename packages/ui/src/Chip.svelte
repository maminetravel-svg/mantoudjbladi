<script lang="ts">
  import type { Snippet } from 'svelte'
  let {
    selected = false,
    onclick,
    children,
  }: { selected?: boolean; onclick?: () => void; children: Snippet } = $props()
</script>

<button
  type="button"
  aria-pressed={selected}
  {onclick}
  class="rounded-pill inline-flex min-h-10 shrink-0 items-center gap-1.5 border px-4 text-sm font-medium transition active:scale-95
    {selected ? 'border-primary bg-primary text-on-primary' : 'border-border bg-surface'}"
>
  {@render children()}
</button>
