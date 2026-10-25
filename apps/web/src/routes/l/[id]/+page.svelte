<script lang="ts">
  import { page } from '$app/state'
  import { Download } from '@lucide/svelte'
  import { content, type Lang } from '#lib/content'

  const API = import.meta.env.PUBLIC_API_URL ?? 'http://localhost:8080'
  const lang: Lang = navigator.language?.startsWith('fr') ? 'fr' : 'ar'
  const t = content[lang]
  document.documentElement.lang = lang
  document.documentElement.dir = lang === 'ar' ? 'rtl' : 'ltr'

  type L = { title: string; description: string; media: { card: { webp: string } }[] }
  const listing: Promise<L | null> = fetch(`${API}/v1/listings/${page.params.id}`)
    .then((r) => (r.ok ? r.json() : null))
    .catch(() => null)
</script>

<svelte:head><title>{t.shareTitle}</title><meta name="robots" content="noindex" /></svelte:head>

<div class="mx-auto flex min-h-dvh max-w-md flex-col gap-4 p-5">
  <a href="/{lang}" class="flex items-center gap-2 font-bold"
    ><img src="/icon.png" alt="" width="36" height="36" class="rounded-md" />{t.name}</a
  >
  {#await listing}
    <p class="text-text-muted">{t.shareLoading}</p>
  {:then l}
    {#if l}
      <article class="bg-surface shadow-soft overflow-hidden rounded-lg">
        {#if l.media[0]}<img
            src={l.media[0].card.webp}
            alt=""
            class="aspect-[4/3] w-full object-cover"
          />{/if}
        <div class="p-4">
          <h1 class="text-xl font-bold">{l.title}</h1>
          <p class="text-text-muted mt-2 line-clamp-4">{l.description}</p>
        </div>
      </article>
    {:else}
      <p class="bg-surface-sunken rounded-md p-4">{t.shareMissing}</p>
    {/if}
  {/await}
  <a
    href="/{lang}/download"
    class="bg-primary text-on-primary inline-flex min-h-14 items-center justify-center gap-2 rounded-md px-6 text-lg font-semibold"
    ><Download size={22} />{t.download}</a
  >
</div>
