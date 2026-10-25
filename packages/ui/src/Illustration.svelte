<script lang="ts">
  // One flat style in brand colours: rolling fields + a motif per kind.
  let {
    kind = 'field',
    size = 160,
  }: { kind?: 'field' | 'inbox' | 'search' | 'offline' | 'error'; size?: number } = $props()
</script>

<svg width={size} height={size * 0.75} viewBox="0 0 160 120" aria-hidden="true">
  <circle cx="122" cy="30" r="14" fill="var(--color-wheat-300)" />
  <path d="M0 86 C40 66 80 72 160 80 V120 H0Z" fill="var(--color-leaf-200)" />
  <path d="M0 100 C50 84 110 92 160 96 V120 H0Z" fill="var(--color-leaf-400)" />
  <path d="M0 110 C60 102 100 106 160 108 V120 H0Z" fill="var(--color-leaf-600)" />
  {#if kind === 'inbox'}
    <rect
      x="52"
      y="34"
      width="56"
      height="40"
      rx="6"
      fill="var(--color-surface)"
      stroke="var(--color-leaf-700)"
      stroke-width="3"
    />
    <path d="M52 40 L80 58 L108 40" fill="none" stroke="var(--color-leaf-700)" stroke-width="3" />
  {:else if kind === 'search'}
    <circle
      cx="74"
      cy="50"
      r="18"
      fill="var(--color-surface)"
      stroke="var(--color-leaf-700)"
      stroke-width="4"
    />
    <path
      d="M87 63 L102 78"
      stroke="var(--color-leaf-700)"
      stroke-width="6"
      stroke-linecap="round"
    />
  {:else if kind === 'offline'}
    <path
      d="M50 62 a16 16 0 0 1 4-31 a22 22 0 0 1 42 4 a14 14 0 0 1 2 27Z"
      fill="var(--color-surface)"
      stroke="var(--color-leaf-700)"
      stroke-width="3"
    />
    <path d="M58 30 L104 72" stroke="var(--color-danger)" stroke-width="4" stroke-linecap="round" />
  {:else if kind === 'error'}
    <path
      d="M80 26 L106 72 H54Z"
      fill="var(--color-wheat-200)"
      stroke="var(--color-wheat-700)"
      stroke-width="3"
      stroke-linejoin="round"
    />
    <path
      d="M80 42 V56 M80 63 V64"
      stroke="var(--color-wheat-800)"
      stroke-width="4"
      stroke-linecap="round"
    />
  {:else}
    <path d="M80 80 V44" stroke="var(--color-leaf-700)" stroke-width="3" />
    <path
      d="M80 56 C68 54 62 46 62 38 C72 38 80 44 80 56Z M80 50 C92 48 98 40 98 32 C88 32 80 38 80 50Z"
      fill="var(--color-leaf-500)"
    />
  {/if}
</svg>
