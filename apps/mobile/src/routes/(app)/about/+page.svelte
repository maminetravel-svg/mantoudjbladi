<script lang="ts">
  import { Phone, ShieldCheck, FileText } from '@lucide/svelte'
  import { Button, Card, TopAppBar } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { prefs } from '#lib/prefs.svelte'
  import { openExternal } from '#lib/external'

  const SUPPORT_PHONE = import.meta.env.PUBLIC_SUPPORT_PHONE ?? '+213000000000'
  const SITE = import.meta.env.PUBLIC_SITE_URL ?? 'https://mantoudjbladi.dz'
  const version = import.meta.env.PUBLIC_VERSION_NAME ?? 'dev'
</script>

<TopAppBar
  title={m.about_title()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
<div class="flex flex-col gap-4 p-4">
  <div class="flex flex-col items-center py-4 text-center">
    <img src="/logo.webp" alt="" width="96" height="96" class="rounded-lg" />
    <h1 class="mt-3 text-xl font-bold">{m.app_name()}</h1>
    <p class="text-text-muted text-sm">{m.about_version({ version })}</p>
  </div>
  <Card><p>{m.about_text()}</p></Card>
  <Button size="lg" href="tel:{SUPPORT_PHONE}"><Phone size={20} />{m.about_support()}</Button>
  <Button variant="secondary" onclick={() => openExternal(`${SITE}/${prefs.locale}/privacy`)}
    ><ShieldCheck size={18} />{m.about_privacy()}</Button
  >
  <Button variant="secondary" onclick={() => openExternal(`${SITE}/${prefs.locale}/terms`)}
    ><FileText size={18} />{m.about_terms()}</Button
  >
</div>
