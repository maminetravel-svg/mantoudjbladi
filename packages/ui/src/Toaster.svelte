<script lang="ts">
  import { fly } from 'svelte/transition'
  import { flip } from 'svelte/animate'
  import { toasts } from './toast.svelte'

  const tone = {
    info: 'bg-soil-900 text-soil-50',
    success: 'bg-success text-white',
    error: 'bg-danger text-white',
  }
</script>

<div
  class="pointer-events-none fixed inset-x-0 bottom-[calc(5rem+env(safe-area-inset-bottom))] z-[60] flex flex-col items-center gap-2 px-4"
  aria-live="polite"
>
  {#each toasts.items as t (t.id)}
    <div
      animate:flip={{ duration: 200 }}
      transition:fly={{ y: 24, duration: 220 }}
      class="shadow-raised pointer-events-auto rounded-md px-4 py-3 text-sm font-medium {tone[
        t.kind
      ]}"
    >
      {t.text}
    </div>
  {/each}
</div>
