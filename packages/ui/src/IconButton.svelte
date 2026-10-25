<script lang="ts">
  import type { Snippet } from 'svelte'
  import type { HTMLButtonAttributes } from 'svelte/elements'

  type Props = HTMLButtonAttributes & { label: string; tone?: 'plain' | 'soft'; children: Snippet }
  let { label, tone = 'plain', children, class: cls = '', ...rest }: Props = $props()
</script>

<button
  aria-label={label}
  title={label}
  class="rounded-pill inline-flex size-12 shrink-0 items-center justify-center transition active:scale-95
    {tone === 'soft' ? 'bg-surface-sunken' : 'hover:bg-surface-sunken'} {cls}"
  {...rest}
>
  {@render children()}
</button>
