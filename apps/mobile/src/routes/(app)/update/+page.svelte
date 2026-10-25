<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query'
  import { Button, EmptyState, TopAppBar } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { prefs } from '#lib/prefs.svelte'
  import { checkVersion, installUpdate } from '#lib/update'

  // Opened from the "update available" notification.
  const info = createQuery(() => ({
    queryKey: ['app', 'version'],
    queryFn: checkVersion,
    staleTime: 0,
  }))
  let progress = $state<number | null>(null)
</script>

<TopAppBar
  title={m.update_title()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
{#if info.data?.update_available && info.data.latest}
  {@const r = info.data.latest}
  <div class="flex flex-col gap-4 p-4">
    <h2 class="text-xl font-bold">{m.update_version({ version: r.version_name })}</h2>
    <p class="text-text-muted whitespace-pre-line">
      {prefs.locale === 'ar' ? r.notes_ar : r.notes_fr}
    </p>
    <Button
      size="lg"
      block
      loading={progress != null}
      onclick={async () => {
        progress = 0
        try {
          await installUpdate(r, (p) => (progress = p))
        } finally {
          progress = null
        }
      }}
    >
      {progress != null
        ? m.update_downloading({ percent: Math.round(progress * 100) })
        : m.update_now()}
    </Button>
  </div>
{:else}
  <EmptyState title={m.update_none()} />
{/if}
