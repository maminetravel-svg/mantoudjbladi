<script lang="ts" generics="K extends string">
  let {
    tabs,
    value = $bindable(),
  }: { tabs: { key: K; label: string; count?: number }[]; value: K } = $props()
</script>

<div role="tablist" class="bg-surface-sunken flex gap-1 rounded-md p-1">
  {#each tabs as t (t.key)}
    <button
      role="tab"
      aria-selected={value === t.key}
      onclick={() => (value = t.key)}
      class="flex min-h-10 flex-1 items-center justify-center gap-1.5 rounded-sm text-sm font-semibold transition
        {value === t.key ? 'bg-surface text-text shadow-soft' : 'text-text-muted'}"
    >
      {t.label}
      {#if t.count}<span class="rounded-pill bg-primary text-on-primary px-1.5 text-xs"
          >{t.count}</span
        >{/if}
    </button>
  {/each}
</div>
