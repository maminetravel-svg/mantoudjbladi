<script lang="ts">
  import type { Snippet } from 'svelte'
  import { fade, scale } from 'svelte/transition'

  let {
    open = $bindable(false),
    title,
    children,
    actions,
  }: { open?: boolean; title: string; children?: Snippet; actions: Snippet } = $props()
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-6"
    transition:fade={{ duration: 150 }}
  >
    <div
      role="alertdialog"
      aria-modal="true"
      aria-label={title}
      class="bg-surface shadow-raised w-full max-w-sm rounded-lg p-6"
      transition:scale={{ start: 0.94, duration: 180 }}
    >
      <h2 class="text-lg font-semibold">{title}</h2>
      {#if children}<div class="text-text-muted mt-2">{@render children()}</div>{/if}
      <div class="mt-6 flex justify-end gap-2">{@render actions()}</div>
    </div>
  </div>
{/if}
