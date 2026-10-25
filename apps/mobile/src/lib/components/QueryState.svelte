<script lang="ts" generics="T">
  import type { Snippet } from 'svelte'
  import { Button, EmptyState, Skeleton } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { errorMessage, ApiError } from '#lib/api'

  // Loading (skeleton), error (retry), empty and data states for one query.
  type Q = {
    data?: T
    isPending: boolean
    isError: boolean
    error: unknown
    refetch: () => unknown
  }
  let {
    query,
    empty,
    isEmpty = (d: T) => Array.isArray(d) && d.length === 0,
    skeleton,
    children,
  }: {
    query: Q
    empty?: { title: string; text?: string; action?: Snippet }
    isEmpty?: (d: T) => boolean
    skeleton?: Snippet
    children: Snippet<[T]>
  } = $props()

  const offline = $derived(query.error instanceof ApiError && query.error.code === 'network')
</script>

{#if query.data !== undefined}
  {#if offline}
    <p class="bg-warning-soft text-warning mx-4 mb-2 rounded-md px-3 py-2 text-sm" role="status">
      {m.state_offline()}
    </p>
  {/if}
  {#if empty && isEmpty(query.data)}
    <EmptyState title={empty.title} text={empty.text} action={empty.action} />
  {:else}
    {@render children(query.data)}
  {/if}
{:else if query.isPending}
  {#if skeleton}{@render skeleton()}{:else}
    <div class="flex flex-col gap-3 p-4" aria-busy="true" aria-label={m.state_loading()}>
      {#each [0, 1, 2] as i (i)}<Skeleton class="h-20 w-full rounded-lg" />{/each}
    </div>
  {/if}
{:else if query.isError}
  <EmptyState
    kind={offline ? 'offline' : 'error'}
    title={offline ? m.state_offline() : m.state_error()}
    text={offline ? undefined : errorMessage(query.error)}
  >
    {#snippet action()}<Button variant="secondary" onclick={() => query.refetch()}
        >{m.action_retry()}</Button
      >{/snippet}
  </EmptyState>
{/if}
