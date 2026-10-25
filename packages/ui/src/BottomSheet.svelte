<script lang="ts">
  import type { Snippet } from 'svelte'
  import { fade, fly } from 'svelte/transition'
  import { cubicOut } from 'svelte/easing'

  let {
    open = $bindable(false),
    title,
    children,
    footer,
  }: { open?: boolean; title?: string; children: Snippet; footer?: Snippet } = $props()

  let startY = 0
  let dy = $state(0)
  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape') open = false
  }
</script>

<svelte:window onkeydown={open ? onKey : undefined} />

{#if open}
  <div
    class="fixed inset-0 z-40 bg-black/40"
    transition:fade={{ duration: 160 }}
    onclick={() => (open = false)}
    aria-hidden="true"
  ></div>
  <div
    role="dialog"
    aria-modal="true"
    aria-label={title}
    class="bg-surface shadow-raised fixed inset-x-0 bottom-0 z-50 flex max-h-[85dvh] flex-col rounded-t-lg pb-[env(safe-area-inset-bottom)]"
    style:translate="0 {dy}px"
    transition:fly={{ y: 400, duration: 280, easing: cubicOut }}
  >
    <div
      role="presentation"
      class="flex cursor-grab touch-none justify-center py-3"
      ontouchstart={(e) => (startY = e.touches[0].clientY)}
      ontouchmove={(e) => (dy = Math.max(0, e.touches[0].clientY - startY))}
      ontouchend={() => {
        if (dy > 100) open = false
        dy = 0
      }}
    >
      <span class="rounded-pill bg-border h-1.5 w-10"></span>
    </div>
    {#if title}<h2 class="px-5 pb-2 text-lg font-semibold">{title}</h2>{/if}
    <div class="flex-1 overflow-y-auto overscroll-contain px-5 pb-4">{@render children()}</div>
    {#if footer}<div class="border-border border-t px-5 py-3">{@render footer()}</div>{/if}
  </div>
{/if}
