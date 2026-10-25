<script lang="ts">
  import { createInfiniteQuery, createMutation, useQueryClient } from '@tanstack/svelte-query'
  import { Users, ListTree, BarChart3, Upload, Check, X } from '@lucide/svelte'
  import type { Schemas } from '@mfb/api-client'
  import {
    BottomSheet,
    Button,
    Card,
    Chip,
    Textarea,
    TopAppBar,
    YouTubeLite,
    toasts,
    haptic,
  } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { kindLabel, intentLabel } from '#lib/labels'
  import { wilayasQuery, wilayaName } from '#lib/geo'
  import { ago } from '#lib/format'
  import QueryState from '#lib/components/QueryState.svelte'

  const qc = useQueryClient()
  const wilayas = wilayasQuery()
  const queue = createInfiniteQuery(() => ({
    queryKey: ['admin', 'queue'],
    queryFn: ({ pageParam }) =>
      unwrap(api.GET('/v1/admin/queue', { params: { query: { cursor: pageParam, limit: 20 } } })),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (l) => l.next_cursor ?? undefined,
  }))
  const items = $derived(queue.data?.pages.flatMap((p) => p.items) ?? [])

  const reasons = [
    m.admin_reason_photos,
    m.admin_reason_info,
    m.admin_reason_duplicate,
    m.admin_reason_rules,
  ]
  let rejecting = $state<Schemas['QueueItem'] | null>(null)
  let open = $state(false)
  let reason = $state('')

  const decide = createMutation(() => ({
    mutationFn: ({ id, ok, why }: { id: string; ok: boolean; why?: string }) =>
      ok
        ? unwrap(api.POST('/v1/admin/listings/{id}/approve', { params: { path: { id } } }))
        : unwrap(
            api.POST('/v1/admin/listings/{id}/reject', {
              params: { path: { id } },
              body: { reason: why! },
            }),
          ),
    onMutate: ({ id }) => {
      // Drop the card at once; the server is the source of truth on refetch.
      qc.setQueryData(
        ['admin', 'queue'],
        (d: { pages: Schemas['Page_QueueItem'][]; pageParams: unknown[] } | undefined) =>
          d && {
            ...d,
            pages: d.pages.map((p) => ({ ...p, items: p.items.filter((x) => x.id !== id) })),
          },
      )
    },
    onSuccess: (_d, v) => {
      haptic()
      toasts.show(v.ok ? m.admin_approved_toast() : m.admin_rejected_toast(), 'success')
    },
    onError: (e) => toasts.show(errorMessage(e), 'error'),
    onSettled: () => qc.invalidateQueries({ queryKey: ['admin', 'queue'] }),
  }))

  // Swipe: end → approve, start → reject (mirrored in RTL).
  function swipe(node: HTMLElement, item: Schemas['QueueItem']) {
    let x0 = 0
    let dx = 0
    const rtl = () => document.documentElement.dir === 'rtl'
    const start = (e: TouchEvent) => {
      x0 = e.touches[0].clientX
      dx = 0
      node.style.transition = 'none'
    }
    const move = (e: TouchEvent) => {
      dx = e.touches[0].clientX - x0
      node.style.translate = `${dx}px 0`
    }
    const end = () => {
      node.style.transition = 'translate 200ms'
      const forward = rtl() ? -dx : dx
      if (forward > 120) decide.mutate({ id: item.id, ok: true })
      else if (forward < -120) {
        rejecting = item
        open = true
      }
      node.style.translate = '0 0'
    }
    node.addEventListener('touchstart', start, { passive: true })
    node.addEventListener('touchmove', move, { passive: true })
    node.addEventListener('touchend', end)
    return {
      destroy() {
        node.removeEventListener('touchstart', start)
        node.removeEventListener('touchmove', move)
        node.removeEventListener('touchend', end)
      },
    }
  }

  const sections = [
    { href: '/admin/users', icon: Users, label: m.admin_users },
    { href: '/admin/catalog', icon: ListTree, label: m.admin_catalog },
    { href: '/admin/stats', icon: BarChart3, label: m.admin_stats },
    { href: '/admin/releases', icon: Upload, label: m.admin_releases },
  ]
</script>

<TopAppBar title={m.admin_title()} />
<div class="grid grid-cols-4 gap-2 px-4">
  {#each sections as s (s.href)}
    <a
      href={s.href}
      class="bg-surface shadow-soft flex flex-col items-center gap-1 rounded-md p-3 text-center text-xs font-medium"
      ><s.icon size={22} class="text-primary" />{s.label()}</a
    >
  {/each}
</div>

<h2 class="px-4 pb-2 pt-6 text-lg font-semibold">{m.admin_queue()}</h2>
<QueryState
  query={queue}
  empty={{ title: m.admin_queue_empty() }}
  isEmpty={() => items.length === 0}
>
  {#snippet children()}
    <div class="flex flex-col gap-3 px-4">
      {#each items as it (it.id)}
        <div use:swipe={it}>
          <Card>
            <p class="text-text-muted text-sm">
              {intentLabel(it.intent)} · {kindLabel(it.kind)} · {wilayaName(
                wilayas.data,
                it.wilaya_code,
              )} · {ago(it.updated_at)}
            </p>
            <a href="/listings/{it.id}" class="mt-1 block text-lg font-semibold">{it.title}</a>
            <p class="text-sm">{it.owner_name}</p>
            {#if it.description}<p class="mt-2 line-clamp-4 whitespace-pre-line text-sm">
                {it.description}
              </p>{/if}
            {#each it.youtube_video_ids as v (v)}<div class="mt-2">
                <YouTubeLite id={v} title={it.title} playLabel={m.video_play()} />
              </div>{/each}
            <div class="mt-3 grid grid-cols-2 gap-2">
              <Button
                variant="ghost"
                class="text-danger"
                onclick={() => {
                  rejecting = it
                  open = true
                }}><X size={18} />{m.admin_reject()}</Button
              >
              <Button onclick={() => decide.mutate({ id: it.id, ok: true })}
                ><Check size={18} />{m.admin_approve()}</Button
              >
            </div>
          </Card>
        </div>
      {/each}
    </div>
  {/snippet}
</QueryState>

<BottomSheet bind:open title={m.admin_reject_reason()}>
  <div class="mb-3 flex flex-wrap gap-2">
    {#each reasons as r (r)}<Chip selected={reason === r()} onclick={() => (reason = r())}
        >{r()}</Chip
      >{/each}
  </div>
  <Textarea id="reason" label={m.admin_reject_reason()} rows={3} bind:value={reason} />
  {#snippet footer()}
    <Button
      block
      variant="danger"
      disabled={reason.trim().length < 3}
      onclick={() => {
        decide.mutate({ id: rejecting!.id, ok: false, why: reason.trim() })
        open = false
        reason = ''
      }}>{m.admin_reject()}</Button
    >
  {/snippet}
</BottomSheet>
