<script lang="ts">
  import { Download, ShieldCheck } from '@lucide/svelte'
  import { SITE } from '#lib/content'
  import Seo from '#lib/components/Seo.svelte'

  let { data } = $props()
  const t = $derived(data.t)
</script>

<Seo title="{t.dlTitle} — {t.name}" description={t.dlText} lang={data.lang} path="/download" />

<div class="mx-auto max-w-2xl px-5 py-10">
  <h1 class="text-3xl font-bold">{t.dlTitle}</h1>
  <p class="text-text-muted mt-2">{t.dlText}</p>
  {#if data.release}
    <!-- /apk/latest always redirects to the newest signed build. -->
    <a
      href="/apk/latest"
      class="bg-primary text-on-primary shadow-raised mt-6 inline-flex min-h-14 items-center gap-2 rounded-md px-6 text-lg font-semibold"
    >
      <Download size={22} />{t.dlButton} · v{data.release.version_name}
    </a>
    <div class="bg-surface-sunken mt-4 rounded-md p-3 text-sm">
      <p class="flex items-center gap-1 font-medium">
        <ShieldCheck size={16} class="text-primary" />{t.dlChecksum}
      </p>
      <code dir="ltr" class="mt-1 block break-all text-xs">{data.release.sha256}</code>
    </div>
  {:else}
    <p class="bg-warning-soft text-warning mt-6 rounded-md p-4">{t.dlNone}</p>
  {/if}

  <h2 class="mt-10 text-xl font-bold">{t.dlSteps}</h2>
  <ol class="mt-4 flex flex-col gap-3">
    {#each t.dlStepList as s, i (s)}
      <li class="flex gap-3">
        <span
          class="rounded-pill bg-primary-soft text-on-primary-soft flex size-8 shrink-0 items-center justify-center font-bold"
          >{i + 1}</span
        >
        <p class="pt-1">{s}</p>
      </li>
    {/each}
  </ol>

  <div class="bg-surface shadow-soft mt-10 hidden items-center gap-4 rounded-lg p-5 md:flex">
    <img src="/qr-download.svg" alt="" width="120" height="120" />
    <p>
      {t.dlQr}<br /><span dir="ltr" class="text-text-muted text-sm"
        >{SITE}/{data.lang}/download</span
      >
    </p>
  </div>
</div>
