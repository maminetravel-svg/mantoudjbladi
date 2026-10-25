<script lang="ts">
  import { onMount } from 'svelte'
  import { Download } from '@lucide/svelte'
  import { BottomSheet, Button, Illustration } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { kv } from '#lib/kv'
  import { prefs } from '#lib/prefs.svelte'
  import { checkVersion, installUpdate, type VersionInfo } from '#lib/update'

  let info = $state<VersionInfo | null>(null)
  let open = $state(false)
  let progress = $state<number | null>(null)
  let error = $state<string>()

  const notes = $derived(
    info?.latest ? (prefs.locale === 'ar' ? info.latest.notes_ar : info.latest.notes_fr) : '',
  )

  async function check() {
    try {
      info = await checkVersion()
    } catch {
      return // offline: try again next start
    }
    if (!info?.latest || !info.update_available) return
    const skipped = await kv.get<number>('update_skipped')
    open = info.update_required || skipped !== info.latest.version_code
  }

  onMount(() => {
    check()
    const daily = setInterval(check, 24 * 60 * 60_000)
    return () => clearInterval(daily)
  })

  async function update() {
    if (!info?.latest) return
    error = undefined
    progress = 0
    try {
      await installUpdate(info.latest, (p) => (progress = p))
    } catch (e) {
      error = String(e).includes('sha256')
        ? m.update_verify_failed()
        : String(e).includes('permission')
          ? m.update_allow_install()
          : String(e)
    } finally {
      progress = null
    }
  }

  async function later() {
    if (info?.latest) await kv.set('update_skipped', info.latest.version_code)
    open = false
  }
</script>

{#snippet body()}
  {#if notes}<p class="text-text-muted whitespace-pre-line">{notes}</p>{/if}
  {#if error}<p class="text-danger mt-2 text-sm" role="alert">{error}</p>{/if}
  <Button size="lg" block class="mt-4" loading={progress != null} onclick={update}>
    <Download size={18} />{progress != null
      ? m.update_downloading({ percent: Math.round(progress * 100) })
      : m.update_now()}
  </Button>
{/snippet}

{#if info?.update_required && info.latest}
  <div
    class="bg-bg fixed inset-0 z-[70] flex flex-col items-center justify-center p-6 text-center"
    role="alertdialog"
    aria-modal="true"
    aria-label={m.update_required_title()}
  >
    <Illustration kind="field" />
    <h1 class="mt-4 text-2xl font-bold">{m.update_required_title()}</h1>
    <p class="text-text-muted mt-2">{m.update_required_text()}</p>
    <p class="mt-1 font-semibold">{m.update_version({ version: info.latest.version_name })}</p>
    <div class="mt-6 w-full max-w-sm text-start">{@render body()}</div>
  </div>
{:else if info?.latest}
  <BottomSheet bind:open title={m.update_title()}>
    <p class="font-semibold">{m.update_version({ version: info.latest.version_name })}</p>
    {@render body()}
    <Button variant="ghost" block class="mt-2" onclick={later}>{m.update_later()}</Button>
  </BottomSheet>
{/if}
