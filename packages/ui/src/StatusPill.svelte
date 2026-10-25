<script lang="ts">
  import Badge from './Badge.svelte'
  // Status → tone; the label comes translated from the app.
  let { status, label }: { status: string; label: string } = $props()
  const tone = $derived(
    (
      {
        pending: 'warning',
        approved: 'success',
        accepted: 'success',
        completed: 'primary',
        active: 'success',
        rejected: 'danger',
        declined: 'danger',
        cancelled: 'neutral',
        ended: 'neutral',
        archived: 'neutral',
        draft: 'info',
      } as const
    )[status] ?? 'neutral',
  )
</script>

<Badge {tone}>{label}</Badge>
