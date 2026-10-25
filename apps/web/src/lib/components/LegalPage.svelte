<script lang="ts">
  import type { Doc } from '#lib/legal'
  import { fill, type Content } from '#lib/content'
  import Seo from './Seo.svelte'
  let { doc, t, lang, path }: { doc: Doc; t: Content; lang: string; path: string } = $props()
</script>

<Seo title="{doc.title} — {t.name}" description={doc.sections[0].p[0]} {lang} {path} />
<article class="mx-auto max-w-3xl px-5 py-10">
  <h1 class="text-3xl font-bold">{doc.title}</h1>
  <p class="text-text-muted mt-1 text-sm">{fill(t.updated, { d: doc.updated })}</p>
  {#each doc.sections as s (s.h)}
    <section class="bg-surface shadow-soft mt-6 rounded-lg p-6">
      <h2 class="text-primary text-lg font-semibold">{s.h}</h2>
      {#each s.p as p (p)}<p class="mt-2">{p}</p>{/each}
    </section>
  {/each}
</article>
