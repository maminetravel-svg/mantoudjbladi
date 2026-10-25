<script lang="ts">
  import type { Snippet } from 'svelte'
  import { ArrowLeft } from '@lucide/svelte'

  // Large title that collapses into the bar as the page scrolls.
  let {
    title,
    back,
    backLabel = 'Back',
    actions,
    large = true,
  }: {
    title: string
    back?: () => void
    backLabel?: string
    actions?: Snippet
    large?: boolean
  } = $props()

  let y = $state(0)
  const collapsed = $derived(!large || y > 40)
</script>

<svelte:window bind:scrollY={y} />

<header
  class="bg-bg/90 sticky top-0 z-20 pt-[env(safe-area-inset-top)] backdrop-blur transition-shadow {y >
  4
    ? 'shadow-soft'
    : ''}"
>
  <div class="flex h-14 items-center gap-1 px-2">
    {#if back}
      <button
        onclick={back}
        aria-label={backLabel}
        class="rounded-pill hover:bg-surface-sunken inline-flex size-12 items-center justify-center"
      >
        <ArrowLeft size={22} class="rtl:-scale-x-100" />
      </button>
    {/if}
    {#if large}
      <span
        aria-hidden="true"
        class="flex-1 truncate px-2 text-lg font-semibold transition-opacity duration-200 {collapsed
          ? 'opacity-100'
          : 'opacity-0'}">{title}</span
      >
    {:else}
      <h1 class="flex-1 truncate px-2 text-lg font-semibold">{title}</h1>
    {/if}
    {#if actions}<div class="flex items-center">{@render actions()}</div>{/if}
  </div>
</header>
{#if large}
  <h1
    class="px-4 pb-2 pt-1 text-2xl font-bold transition-opacity duration-200 {collapsed
      ? 'opacity-0'
      : 'opacity-100'}"
  >
    {title}
  </h1>
{/if}
