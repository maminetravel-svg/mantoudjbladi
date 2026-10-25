<script lang="ts">
  import { createQuery, createMutation, useQueryClient } from '@tanstack/svelte-query'
  import { Search, BadgeCheck } from '@lucide/svelte'
  import { Avatar, Badge, Button, Card, TopAppBar, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'

  let text = $state('')
  let q = $state('')
  let t: ReturnType<typeof setTimeout>
  const users = createQuery(() => ({
    queryKey: ['admin', 'users', q],
    queryFn: () =>
      unwrap(api.GET('/v1/admin/users', { params: { query: { q: q || undefined, limit: 50 } } })),
  }))
  const qc = useQueryClient()
  const act = createMutation(() => ({
    mutationFn: ({ id, a }: { id: string; a: 'block' | 'unblock' | 'verify' }) =>
      unwrap(
        a === 'verify'
          ? api.POST('/v1/admin/agents/{id}/verify', { params: { path: { id } } })
          : api.POST(`/v1/admin/users/{id}/${a}`, { params: { path: { id } } }),
      ),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['admin', 'users'] }),
    onError: (e) => toasts.show(errorMessage(e), 'error'),
  }))
  const roleLabel = (r?: string | null) =>
    r === 'farmer'
      ? m.role_farmer()
      : r === 'agent'
        ? m.role_agent()
        : r === 'buyer'
          ? m.role_buyer()
          : '—'
</script>

<TopAppBar
  title={m.admin_users()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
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
<div class="flex flex-col gap-2 px-4">
  {#each users.data?.items ?? [] as u (u.id)}
    <Card>
      <div class="flex items-center gap-3">
        <Avatar name={u.display_name} />
        <div class="flex-1">
          <p class="flex items-center gap-1 font-semibold">
            {u.display_name ?? '—'}{#if u.verified}<BadgeCheck
                size={16}
                class="text-primary"
              />{/if}
          </p>
          <p class="text-text-muted text-sm" dir="ltr">{u.phone}</p>
          <div class="mt-1 flex gap-1">
            <Badge>{roleLabel(u.role)}</Badge>{#if u.is_blocked}<Badge tone="danger"
                >{m.admin_blocked()}</Badge
              >{/if}
          </div>
        </div>
      </div>
      <div class="mt-3 flex justify-end gap-2">
        {#if u.role === 'agent' && !u.verified}<Button
            size="sm"
            variant="secondary"
            onclick={() => act.mutate({ id: u.id, a: 'verify' })}>{m.admin_verify_agent()}</Button
          >{/if}
        <Button
          size="sm"
          variant={u.is_blocked ? 'secondary' : 'ghost'}
          onclick={() => act.mutate({ id: u.id, a: u.is_blocked ? 'unblock' : 'block' })}
          >{u.is_blocked ? m.admin_unblock() : m.admin_block()}</Button
        >
      </div>
    </Card>
  {/each}
</div>
