<script lang="ts">
  import type { Snippet } from 'svelte'

  // Label + control + hint/error, wired with ids for screen readers.
  let {
    id,
    label,
    hint,
    error,
    children,
  }: { id: string; label: string; hint?: string; error?: string; children: Snippet } = $props()
</script>

<div class="flex flex-col gap-1.5">
  <label for={id} class="text-sm font-medium">{label}</label>
  {@render children()}
  {#if error}
    <p id="{id}-msg" class="text-danger text-sm" role="alert">{error}</p>
  {:else if hint}
    <p id="{id}-msg" class="text-text-muted text-sm">{hint}</p>
  {/if}
</div>
