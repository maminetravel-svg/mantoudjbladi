<script lang="ts">
  let { class: cls = 'h-4 w-full' }: { class?: string } = $props()
</script>

<div
  aria-hidden="true"
  class="animate-shimmer rounded-sm bg-[linear-gradient(90deg,var(--color-surface-sunken)_25%,var(--color-border)_50%,var(--color-surface-sunken)_75%)] bg-[length:200%_100%] {cls}"
></div>
