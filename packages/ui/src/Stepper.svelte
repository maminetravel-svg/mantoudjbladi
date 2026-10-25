<script lang="ts">
  let { steps, current, label }: { steps: string[]; current: number; label: string } = $props()
</script>

<div aria-label={label}>
  <div class="flex gap-1" aria-hidden="true">
    {#each steps as _, i (i)}
      <div
        class="rounded-pill h-1.5 flex-1 transition-colors {i <= current
          ? 'bg-primary'
          : 'bg-border'}"
      ></div>
    {/each}
  </div>
  <p class="text-text-muted mt-2 text-sm" aria-live="polite">
    {current + 1} / {steps.length} · {steps[current]}
  </p>
</div>
