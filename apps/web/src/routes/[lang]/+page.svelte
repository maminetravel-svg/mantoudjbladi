<script lang="ts">
  import {
    Download,
    Sprout,
    Handshake,
    ShoppingBasket,
    Map,
    WifiOff,
    Sparkles,
    Bell,
    Tractor,
    Languages,
    Apple,
  } from '@lucide/svelte'
  import { SITE } from '#lib/content'
  import Seo from '#lib/components/Seo.svelte'

  let { data } = $props()
  const t = $derived(data.t)
  const roleIcons = [Sprout, Handshake, ShoppingBasket]
  const featureIcons = [Map, WifiOff, Sparkles, Bell, Tractor, Languages]
  const nf = $derived(new Intl.NumberFormat(data.lang === 'ar' ? 'ar-DZ-u-nu-latn' : 'fr-DZ'))
  const topWilayas = $derived(
    Object.entries(data.stats.listings_by_wilaya)
      .sort((a, b) => b[1] - a[1])
      .slice(0, 8),
  )
  const max = $derived(Math.max(1, ...topWilayas.map(([, n]) => n)))
  const jsonld = $derived([
    {
      '@context': 'https://schema.org',
      '@type': 'MobileApplication',
      name: t.name,
      operatingSystem: 'Android',
      applicationCategory: 'BusinessApplication',
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'DZD' },
      ...(data.release
        ? { softwareVersion: data.release.version_name, downloadUrl: `${SITE}/apk/latest` }
        : {}),
    },
    {
      '@context': 'https://schema.org',
      '@type': 'Organization',
      name: t.name,
      url: SITE,
      logo: `${SITE}/icon.png`,
    },
    {
      '@context': 'https://schema.org',
      '@type': 'FAQPage',
      mainEntity: t.faq.map(([q, a]) => ({
        '@type': 'Question',
        name: q,
        acceptedAnswer: { '@type': 'Answer', text: a },
      })),
    },
  ])
</script>

<Seo title="{t.name} — {t.tagline}" description={t.heroText} lang={data.lang} path="" {jsonld} />

<section class="relative overflow-hidden">
  <div
    class="absolute inset-0 -z-10 bg-[radial-gradient(ellipse_at_top,var(--color-leaf-100),transparent_70%)] dark:bg-[radial-gradient(ellipse_at_top,var(--color-leaf-950),transparent_70%)]"
  ></div>
  <div class="mx-auto grid max-w-6xl items-center gap-10 px-5 pb-16 pt-10 md:grid-cols-2">
    <div>
      <h1 class="text-4xl font-bold leading-tight md:text-5xl">{t.heroTitle}</h1>
      <p class="text-text-muted mt-4 text-lg">{t.heroText}</p>
      <div class="mt-8 flex flex-wrap items-center gap-3">
        <a
          href="/{data.lang}/download"
          class="bg-primary text-on-primary shadow-raised inline-flex min-h-14 items-center gap-2 rounded-md px-6 text-lg font-semibold"
          ><Download size={22} />{t.download}</a
        >
        <span
          class="border-border text-text-muted inline-flex min-h-14 items-center gap-2 rounded-md border px-5"
          ><Apple size={20} />{t.iosSoon}</span
        >
      </div>
      <p class="text-text-muted mt-3 text-sm">
        {t.safe}{data.release ? ` · v${data.release.version_name}` : ''}
      </p>
    </div>
    <div class="relative mx-auto w-64 md:w-72">
      <div
        class="border-soil-900 bg-soil-900 shadow-raised aspect-[9/19] overflow-hidden rounded-[2.5rem] border-[10px]"
      >
        <img
          src="/screenshots/{data.lang}-home.webp"
          alt=""
          width="360"
          height="760"
          fetchpriority="high"
          class="size-full object-cover"
        />
      </div>
    </div>
  </div>
</section>

<section class="mx-auto max-w-6xl px-5 py-12">
  <h2 class="text-3xl font-bold">{t.forWho}</h2>
  <div class="mt-6 grid gap-4 md:grid-cols-3">
    {#each t.roles as r, i (r.t)}
      {@const Icon = roleIcons[i]}
      <div class="reveal bg-surface shadow-soft rounded-lg p-6">
        <span
          class="bg-primary-soft text-on-primary-soft flex size-12 items-center justify-center rounded-md"
          ><Icon size={26} /></span
        >
        <h3 class="mt-4 text-xl font-semibold">{r.t}</h3>
        <p class="text-text-muted mt-2">{r.d}</p>
      </div>
    {/each}
  </div>
</section>

<section class="mx-auto max-w-6xl px-5 py-12">
  <h2 class="text-3xl font-bold">{t.howTitle}</h2>
  <ol class="mt-6 grid gap-4 md:grid-cols-3">
    {#each t.how as step, i (step)}
      <li class="reveal bg-surface shadow-soft flex gap-4 rounded-lg p-6">
        <span
          class="rounded-pill bg-accent text-on-accent flex size-10 shrink-0 items-center justify-center font-bold"
          >{i + 1}</span
        >
        <p class="pt-1.5">{step}</p>
      </li>
    {/each}
  </ol>
</section>

<section class="mx-auto max-w-6xl px-5 py-12">
  <h2 class="text-3xl font-bold">{t.featuresTitle}</h2>
  <div class="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
    {#each t.features as [title, text], i (title)}
      {@const Icon = featureIcons[i]}
      <div class="reveal flex gap-4 rounded-lg p-4">
        <Icon size={26} class="text-primary shrink-0" />
        <div>
          <h3 class="font-semibold">{title}</h3>
          <p class="text-text-muted">{text}</p>
        </div>
      </div>
    {/each}
  </div>
</section>

{#if data.stats.approved_listings}
  <section class="mx-auto max-w-6xl px-5 py-12">
    <h2 class="text-3xl font-bold">{t.mapTitle}</h2>
    <div class="mt-6 grid grid-cols-3 gap-4 text-center">
      {#each [[data.stats.approved_listings, t.statsListings], [data.stats.farmers, t.statsFarmers], [data.stats.agents, t.statsAgents]] as [n, label] (label)}
        <div class="bg-surface shadow-soft rounded-lg p-5">
          <p class="text-primary text-3xl font-bold">{nf.format(Number(n))}</p>
          <p class="text-text-muted text-sm">{label}</p>
        </div>
      {/each}
    </div>
    <ul class="mt-6 flex flex-col gap-2">
      {#each topWilayas as [code, n] (code)}
        <li class="flex items-center gap-3 text-sm">
          <span class="text-text-muted w-8">{code.padStart(2, '0')}</span>
          <span class="rounded-pill bg-primary h-3" style:width="{(n / max) * 70}%"></span>
          <span>{nf.format(n)}</span>
        </li>
      {/each}
    </ul>
  </section>
{/if}

{#if data.videos.length}
  <section class="mx-auto max-w-6xl px-5 py-12">
    <h2 class="text-3xl font-bold">{t.videosTitle}</h2>
    <div class="mt-6 grid gap-4 md:grid-cols-3">
      {#each data.videos as v (v.id)}
        <a
          href="https://www.youtube.com/watch?v={v.id}"
          class="reveal bg-surface shadow-soft block overflow-hidden rounded-lg"
          rel="noopener"
        >
          <img
            src="https://i.ytimg.com/vi/{v.id}/hqdefault.jpg"
            alt=""
            loading="lazy"
            width="480"
            height="360"
            class="aspect-video w-full object-cover"
          />
          <p class="p-3 font-medium">{v.title}</p>
        </a>
      {/each}
    </div>
  </section>
{/if}

<section class="mx-auto max-w-3xl px-5 py-12">
  <h2 class="text-3xl font-bold">{t.faqTitle}</h2>
  <div class="mt-6 flex flex-col gap-2">
    {#each t.faq as [q, a] (q)}
      <details class="bg-surface shadow-soft group rounded-lg p-5">
        <summary class="cursor-pointer list-none font-semibold">{q}</summary>
        <p class="text-text-muted mt-2">{a}</p>
      </details>
    {/each}
  </div>
</section>
