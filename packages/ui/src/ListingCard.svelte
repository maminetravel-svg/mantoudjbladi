<script lang="ts">
  import type { Snippet } from 'svelte'
  import { MapPin, ImageOff } from '@lucide/svelte'
  import Picture from './Picture.svelte'
  import type { Media } from './types'

  // Text comes formatted from the app (price, place, badges) so this stays locale-agnostic.
  let {
    href,
    title,
    cover,
    price,
    place,
    badges,
    meta,
  }: {
    href: string
    title: string
    cover?: Media | null
    price?: string
    place: string
    badges?: Snippet
    meta?: Snippet
  } = $props()
</script>

<a
  {href}
  class="bg-surface shadow-soft flex flex-col overflow-hidden rounded-lg transition active:scale-[0.98]"
>
  {#if cover}
    <Picture media={cover} sizes="(min-width: 640px) 33vw, 50vw" class="aspect-[4/3]! w-full" />
  {:else}
    <div class="bg-surface-sunken text-text-muted flex aspect-[4/3] items-center justify-center">
      <ImageOff size={28} />
    </div>
  {/if}
  <div class="flex flex-1 flex-col gap-1.5 p-3">
    {#if badges}<div class="flex flex-wrap gap-1">{@render badges()}</div>{/if}
    <h3 class="line-clamp-2 font-semibold leading-snug">{title}</h3>
    {#if price}<p class="text-primary font-bold">{price}</p>{/if}
    <p class="text-text-muted mt-auto flex items-center gap-1 text-sm">
      <MapPin size={14} />{place}
    </p>
    {#if meta}{@render meta()}{/if}
  </div>
</a>
