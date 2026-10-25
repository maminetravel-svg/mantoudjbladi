<script lang="ts">
  import type { Snippet } from 'svelte'
  import Illustration from './Illustration.svelte'
  let {
    title,
    text,
    kind = 'field',
    action,
  }: {
    title: string
    text?: string
    kind?: 'field' | 'inbox' | 'search' | 'offline' | 'error'
    action?: Snippet
  } = $props()
</script>

<div class="flex flex-col items-center px-6 py-12 text-center">
  <Illustration {kind} />
  <h2 class="mt-4 text-lg font-semibold">{title}</h2>
  {#if text}<p class="text-text-muted mt-1 max-w-xs">{text}</p>{/if}
  {#if action}<div class="mt-5">{@render action()}</div>{/if}
</div>
