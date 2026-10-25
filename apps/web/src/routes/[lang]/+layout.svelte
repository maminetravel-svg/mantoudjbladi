<script lang="ts">
  import { Phone, MessageCircle } from '@lucide/svelte'
  import { SITE, fill } from '#lib/content'

  let { data, children } = $props()
  const t = $derived(data.t)
  const other = $derived(data.lang === 'ar' ? 'fr' : 'ar')
  const SUPPORT = '+213000000000'
</script>

<svelte:head>
  <link rel="alternate" hreflang="ar" href="{SITE}/ar{data.rest}" />
  <link rel="alternate" hreflang="fr" href="{SITE}/fr{data.rest}" />
  <link rel="alternate" hreflang="x-default" href="{SITE}/ar{data.rest}" />
  <link rel="canonical" href="{SITE}/{data.lang}{data.rest}" />
</svelte:head>

<header class="mx-auto flex max-w-6xl items-center justify-between px-5 py-4">
  <a href="/{data.lang}" class="flex items-center gap-2 font-bold"
    ><img src="/icon.png" alt="" width="40" height="40" class="rounded-md" />{t.name}</a
  >
  <nav class="flex items-center gap-4 text-sm font-medium">
    <a href="/{data.lang}/download" class="hidden sm:inline">{t.download}</a>
    <a
      href="/{other}{data.rest}"
      hreflang={other}
      lang={other}
      class="rounded-pill border-border border px-3 py-1.5"
      >{other === 'ar' ? 'العربية' : 'Français'}</a
    >
  </nav>
</header>

<main>{@render children()}</main>

<footer class="border-border bg-surface mt-20 border-t">
  <div class="mx-auto grid max-w-6xl gap-6 px-5 py-10 sm:grid-cols-3">
    <div>
      <p class="font-bold">{t.name}</p>
      <p class="text-text-muted mt-1 text-sm">{t.tagline}</p>
    </div>
    <div class="flex flex-col gap-2 text-sm">
      <p class="font-semibold">{t.support}</p>
      <a href="tel:{SUPPORT}" class="flex items-center gap-2"><Phone size={16} />{t.call}</a>
      <a href="https://wa.me/{SUPPORT.slice(1)}" class="flex items-center gap-2"
        ><MessageCircle size={16} />{t.whatsapp}</a
      >
    </div>
    <div class="flex flex-col gap-2 text-sm">
      <a href="/{data.lang}/privacy">{t.privacy}</a>
      <a href="/{data.lang}/terms">{t.terms}</a>
      <a href="/{data.lang}/delete-account">{t.deleteAccount}</a>
    </div>
  </div>
  <p class="text-text-muted pb-6 text-center text-xs">
    {fill(t.rights, { y: new Date().getFullYear() })}
  </p>
</footer>
