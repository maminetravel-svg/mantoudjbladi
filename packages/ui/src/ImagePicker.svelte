<script lang="ts">
  import { Camera, X, ArrowUp } from '@lucide/svelte'

  import type { PickedImage } from './types'

  // Thumbnails with reorder/remove; the app does compression and upload.
  let {
    images,
    max = 10,
    addLabel,
    removeLabel,
    moveLabel,
    onadd,
    onremove,
    onmove,
  }: {
    images: PickedImage[]
    max?: number
    addLabel: string
    removeLabel: string
    moveLabel: string
    onadd: (files: File[]) => void
    onremove: (key: string) => void
    onmove: (from: number, to: number) => void
  } = $props()

  let input: HTMLInputElement
</script>

<div class="grid grid-cols-3 gap-2">
  {#each images as img, i (img.key)}
    <div class="bg-surface-sunken relative aspect-square overflow-hidden rounded-md">
      <img src={img.preview} alt="" class="size-full object-cover" />
      {#if img.progress < 1}
        <div class="absolute inset-x-0 bottom-0 h-1.5 bg-black/30">
          <div class="bg-accent h-full transition-all" style:width="{img.progress * 100}%"></div>
        </div>
      {/if}
      {#if img.error}<div
          class="bg-danger/70 absolute inset-0 flex items-center justify-center p-1 text-center text-xs text-white"
        >
          {img.error}
        </div>{/if}
      <button
        type="button"
        aria-label={removeLabel}
        onclick={() => onremove(img.key)}
        class="rounded-pill absolute end-1 top-1 flex size-8 items-center justify-center bg-black/60 text-white"
        ><X size={16} /></button
      >
      {#if i > 0}
        <button
          type="button"
          aria-label={moveLabel}
          onclick={() => onmove(i, i - 1)}
          class="rounded-pill absolute bottom-1 start-1 flex size-8 items-center justify-center bg-black/60 text-white"
          ><ArrowUp size={16} class="-rotate-90 rtl:rotate-90" /></button
        >
      {/if}
    </div>
  {/each}
  {#if images.length < max}
    <button
      type="button"
      onclick={() => input.click()}
      class="border-border text-text-muted flex aspect-square flex-col items-center justify-center gap-1 rounded-md border-2 border-dashed text-sm"
    >
      <Camera size={26} />{addLabel}
    </button>
  {/if}
</div>
<input
  bind:this={input}
  type="file"
  accept="image/*"
  multiple
  hidden
  onchange={(e) => {
    const files = [...((e.currentTarget as HTMLInputElement).files ?? [])].slice(
      0,
      max - images.length,
    )
    if (files.length) onadd(files)
    ;(e.currentTarget as HTMLInputElement).value = ''
  }}
/>
