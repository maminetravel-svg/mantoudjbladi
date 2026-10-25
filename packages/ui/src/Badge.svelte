<script lang="ts">
  import type { Snippet } from 'svelte'
  let {
    tone = 'neutral',
    children,
  }: {
    tone?: 'neutral' | 'primary' | 'accent' | 'success' | 'warning' | 'danger' | 'info'
    children: Snippet
  } = $props()
  const tones = {
    neutral: 'bg-surface-sunken text-text-muted',
    primary: 'bg-primary-soft text-on-primary-soft',
    accent: 'bg-wheat-100 text-wheat-900 dark:bg-wheat-950 dark:text-wheat-200',
    success: 'bg-success-soft text-success',
    warning: 'bg-warning-soft text-warning',
    danger: 'bg-danger-soft text-danger',
    info: 'bg-info-soft text-info',
  }
</script>

<span
  class="rounded-pill inline-flex items-center gap-1 px-2.5 py-0.5 text-xs font-semibold {tones[
    tone
  ]}">{@render children()}</span
>
