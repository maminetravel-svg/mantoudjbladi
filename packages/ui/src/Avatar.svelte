<script lang="ts">
  let {
    name = '',
    src,
    size = 44,
  }: { name?: string | null; src?: string | null; size?: number } = $props()
  const initials = $derived(
    (name ?? '')
      .trim()
      .split(/\s+/)
      .slice(0, 2)
      .map((w) => w[0] ?? '')
      .join('')
      .toUpperCase(),
  )
</script>

{#if src}
  <img
    {src}
    alt=""
    width={size}
    height={size}
    class="rounded-pill shrink-0 object-cover"
    style:width="{size}px"
    style:height="{size}px"
  />
{:else}
  <span
    class="rounded-pill bg-primary-soft text-on-primary-soft inline-flex shrink-0 items-center justify-center font-semibold"
    style:width="{size}px"
    style:height="{size}px"
    style:font-size="{size * 0.38}px"
    aria-hidden="true">{initials || '•'}</span
  >
{/if}
