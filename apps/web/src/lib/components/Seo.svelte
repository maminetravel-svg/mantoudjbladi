<script lang="ts">
  import { SITE } from '#lib/content'
  let {
    title,
    description,
    lang,
    path,
    jsonld,
  }: { title: string; description: string; lang: string; path: string; jsonld?: object[] } =
    $props()
  const url = $derived(`${SITE}/${lang}${path}`)
</script>

<svelte:head>
  <title>{title}</title>
  <meta name="description" content={description} />
  <meta property="og:type" content="website" />
  <meta property="og:title" content={title} />
  <meta property="og:description" content={description} />
  <meta property="og:url" content={url} />
  <meta property="og:image" content="{SITE}/og-{lang}.png" />
  <meta property="og:locale" content={lang === 'ar' ? 'ar_DZ' : 'fr_DZ'} />
  <meta name="twitter:card" content="summary_large_image" />
  {#each jsonld ?? [] as j, i (i)}
    {@html `<script type="application/ld+json">${JSON.stringify(j).replace(/</g, '\\u003c')}</` +
      'script>'}
  {/each}
</svelte:head>
