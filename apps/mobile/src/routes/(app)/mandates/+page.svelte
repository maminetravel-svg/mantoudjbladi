<script lang="ts">
  import { createMutation, useQueryClient } from '@tanstack/svelte-query'
  import { Avatar, Button, Card, StatusPill, TopAppBar, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { session } from '#lib/session.svelte'
  import { myMandates, keys } from '#lib/queries'
  import { statusLabel } from '#lib/labels'
  import { ago } from '#lib/format'
  import QueryState from '#lib/components/QueryState.svelte'

  const mandates = myMandates()
  const qc = useQueryClient()
  const act = createMutation(() => ({
    mutationFn: ({ id, a }: { id: string; a: 'accept' | 'decline' | 'end' }) =>
      unwrap(api.POST(`/v1/mandates/{id}/${a}`, { params: { path: { id } } })),
    onSuccess: () => qc.invalidateQueries({ queryKey: keys.mandates }),
    onError: (e) => toasts.show(errorMessage(e), 'error'),
  }))
  const isAgent = $derived(session.role === 'agent')
</script>

<TopAppBar
  title={m.nav_mandates()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
<QueryState query={mandates} empty={{ title: m.state_empty() }}>
  {#snippet children(list)}
    <div class="flex flex-col gap-2 p-4">
      {#each list as x (x.id)}
        <Card>
          <div class="flex items-center gap-3">
            <Avatar name={isAgent ? x.farmer_name : x.agent_name} />
            <div class="flex-1">
              <p class="font-semibold">{isAgent ? x.farmer_name : x.agent_name}</p>
              <p class="text-text-muted text-sm">
                {ago(x.requested_at)}{x.commission_pct != null ? ` · ${x.commission_pct}%` : ''}
              </p>
            </div>
            <StatusPill status={x.status} label={statusLabel(x.status)} />
          </div>
          {#if x.status === 'requested' && isAgent}
            <div class="mt-3 grid grid-cols-2 gap-2">
              <Button
                size="sm"
                variant="ghost"
                onclick={() => act.mutate({ id: x.id, a: 'decline' })}>{m.mandate_decline()}</Button
              >
              <Button size="sm" onclick={() => act.mutate({ id: x.id, a: 'accept' })}
                >{m.mandate_accept()}</Button
              >
            </div>
          {:else if x.status === 'active'}
            <Button
              size="sm"
              variant="ghost"
              class="mt-2"
              onclick={() => act.mutate({ id: x.id, a: 'end' })}>{m.farmer_end_mandate()}</Button
            >
          {/if}
        </Card>
      {/each}
    </div>
  {/snippet}
</QueryState>
