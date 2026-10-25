<script lang="ts">
  import { createInfiniteQuery, createMutation } from '@tanstack/svelte-query'
  import { BadgeCheck, Search, Plus } from '@lucide/svelte'
  import { BottomSheet, Button, Card, Input, Textarea, TopAppBar, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { ago } from '#lib/format'
  import QueryState from '#lib/components/QueryState.svelte'

  let text = $state('')
  let q = $state('')
  let t: ReturnType<typeof setTimeout>
  const posts = createInfiniteQuery(() => ({
    queryKey: ['knowledge', q],
    queryFn: ({ pageParam }) =>
      unwrap(
        api.GET('/v1/knowledge', {
          params: { query: { q: q || undefined, cursor: pageParam, limit: 20 } },
        }),
      ),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (l) => l.next_cursor ?? undefined,
  }))
  const items = $derived(posts.data?.pages.flatMap((p) => p.items) ?? [])

  let open = $state(false)
  let topic = $state('')
  let content = $state('')
  const share = createMutation(() => ({
    mutationFn: () =>
      unwrap(api.POST('/v1/knowledge', { body: { topic: topic.trim(), content: content.trim() } })),
    onSuccess: () => {
      open = false
      topic = content = ''
      toasts.show(m.knowledge_sent(), 'success')
    },
    onError: (e) => toasts.show(errorMessage(e), 'error'),
  }))
</script>

<TopAppBar
  title={m.knowledge_title()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
>
  {#snippet actions()}<Button size="sm" variant="ghost" onclick={() => (open = true)}
      ><Plus size={18} />{m.knowledge_share()}</Button
    >{/snippet}
</TopAppBar>
<div class="px-4 pb-3">
  <label class="rounded-pill bg-surface shadow-soft flex min-h-12 items-center gap-2 px-4">
    <Search size={18} class="text-text-muted" />
    <input
      bind:value={text}
      oninput={() => {
        clearTimeout(t)
        t = setTimeout(() => (q = text.trim()), 350)
      }}
      placeholder={m.search_placeholder()}
      aria-label={m.action_search()}
      class="flex-1 bg-transparent outline-none"
    />
  </label>
</div>
<QueryState query={posts} empty={{ title: m.knowledge_empty() }} isEmpty={() => items.length === 0}>
  {#snippet children()}
    <div class="flex flex-col gap-3 px-4">
      {#each items as p (p.id)}
        <Card>
          <p class="text-primary flex items-center gap-1 text-sm font-semibold">
            {p.topic}{#if p.verified}<BadgeCheck
                size={16}
                aria-label={m.knowledge_verified()}
              />{/if}
          </p>
          <p class="mt-1 whitespace-pre-line">{p.content}</p>
          <p class="text-text-muted mt-2 text-xs">{p.author_name ?? ''} · {ago(p.created_at)}</p>
        </Card>
      {/each}
      {#if posts.hasNextPage}<Button
          variant="ghost"
          loading={posts.isFetchingNextPage}
          onclick={() => posts.fetchNextPage()}>{m.action_load_more()}</Button
        >{/if}
    </div>
  {/snippet}
</QueryState>

<BottomSheet bind:open title={m.knowledge_share()}>
  <div class="flex flex-col gap-3">
    <Input id="topic" label={m.knowledge_topic()} bind:value={topic} maxlength={80} />
    <Textarea id="content" label={m.knowledge_content()} rows={6} bind:value={content} />
  </div>
  {#snippet footer()}<Button
      block
      size="lg"
      disabled={!topic.trim() || content.trim().length < 10}
      loading={share.isPending}
      onclick={() => share.mutate()}>{m.action_submit()}</Button
    >{/snippet}
</BottomSheet>
