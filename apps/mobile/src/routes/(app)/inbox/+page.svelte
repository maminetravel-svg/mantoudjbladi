<script lang="ts">
  import { goto } from '$app/navigation'
  import { createInfiniteQuery, createMutation, useQueryClient } from '@tanstack/svelte-query'
  import type { Schemas } from '@mfb/api-client'
  import { Button, TopAppBar } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap } from '#lib/api'
  import { keys } from '#lib/queries'
  import { notificationText, notificationLink } from '#lib/labels'
  import { ago } from '#lib/format'
  import QueryState from '#lib/components/QueryState.svelte'

  const qc = useQueryClient()
  const list = createInfiniteQuery(() => ({
    queryKey: keys.notifications,
    queryFn: ({ pageParam }) =>
      unwrap(api.GET('/v1/notifications', { params: { query: { cursor: pageParam, limit: 30 } } })),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (l) => l.next_cursor ?? undefined,
  }))
  const items = $derived(list.data?.pages.flatMap((p) => p.items) ?? [])

  const read = createMutation(() => ({
    mutationFn: (ids?: string[]) => unwrap(api.POST('/v1/notifications/read', { body: { ids } })),
    onSettled: () => {
      qc.invalidateQueries({ queryKey: keys.unread })
      qc.invalidateQueries({ queryKey: keys.notifications })
    },
  }))

  function open(n: Schemas['Notification']) {
    if (!n.read) read.mutate([n.id])
    goto(notificationLink(n))
  }
</script>

<TopAppBar title={m.inbox_title()}>
  {#snippet actions()}
    {#if items.some((n) => !n.read)}<Button
        size="sm"
        variant="ghost"
        onclick={() => read.mutate(undefined)}>{m.inbox_mark_all()}</Button
      >{/if}
  {/snippet}
</TopAppBar>

<QueryState query={list} empty={{ title: m.inbox_empty() }} isEmpty={() => items.length === 0}>
  {#snippet children()}
    <ul class="flex flex-col">
      {#each items as n (n.id)}
        <li>
          <button
            onclick={() => open(n)}
            class="border-border flex w-full items-start gap-3 border-b px-4 py-3 text-start {n.read
              ? ''
              : 'bg-primary-soft/40'}"
          >
            <span
              class="rounded-pill mt-2 size-2.5 shrink-0 {n.read ? 'bg-transparent' : 'bg-primary'}"
              aria-hidden="true"
            ></span>
            <span class="flex-1">
              <span class="block {n.read ? '' : 'font-semibold'}">{notificationText(n)}</span>
              <span class="text-text-muted text-sm">{ago(n.created_at)}</span>
            </span>
          </button>
        </li>
      {/each}
    </ul>
    {#if list.hasNextPage}<div class="p-4">
        <Button
          block
          variant="ghost"
          loading={list.isFetchingNextPage}
          onclick={() => list.fetchNextPage()}>{m.action_load_more()}</Button
        >
      </div>{/if}
  {/snippet}
</QueryState>
