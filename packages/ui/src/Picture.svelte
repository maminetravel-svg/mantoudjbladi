<script lang="ts">
  import { decode } from 'blurhash'

  import type { Media } from './types'

  // AVIF with WebP fallback, sized by `sizes`; blurhash shows while loading.
  let {
    media,
    alt = '',
    sizes = '100vw',
    eager = false,
    class: cls = '',
  }: { media: Media; alt?: string; sizes?: string; eager?: boolean; class?: string } = $props()

  let loaded = $state(false)
  let canvas = $state<HTMLCanvasElement>()
  const set = (f: 'avif' | 'webp') =>
    [media.thumb, media.card, media.full].map((v) => `${v[f]} ${v.width}w`).join(', ')

  $effect(() => {
    if (!canvas || !media.blurhash || loaded) return
    try {
      const px = decode(media.blurhash, 32, 32)
      const ctx = canvas.getContext('2d')!
      const img = ctx.createImageData(32, 32)
      img.data.set(px)
      ctx.putImageData(img, 0, 0)
    } catch {
      /* bad hash: plain background */
    }
  })
</script>

<div
  class="bg-surface-sunken relative overflow-hidden {cls}"
  style:aspect-ratio="{media.width} / {media.height}"
>
  {#if media.blurhash && !loaded}
    <canvas
      bind:this={canvas}
      width="32"
      height="32"
      class="absolute inset-0 size-full"
      aria-hidden="true"
    ></canvas>
  {/if}
  <picture>
    <source type="image/avif" srcset={set('avif')} {sizes} />
    <img
      src={media.card.webp}
      srcset={set('webp')}
      {sizes}
      {alt}
      width={media.width}
      height={media.height}
      loading={eager ? 'eager' : 'lazy'}
      fetchpriority={eager ? 'high' : undefined}
      decoding="async"
      onload={() => (loaded = true)}
      class="absolute inset-0 size-full object-cover transition-opacity duration-300 {loaded
        ? 'opacity-100'
        : 'opacity-0'}"
    />
  </picture>
</div>
