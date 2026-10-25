<script lang="ts">
  import { Button, Card, EmptyState, StatusPill, TopAppBar } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { sync } from '#lib/sync/engine.svelte'
  import { errorMessage, ApiError } from '#lib/api'
  import { ago } from '#lib/format'

  const label = (op: string, p: Record<string, unknown>) =>
    op === 'create_farmer'
      ? `${m.agent_add_farmer()} · ${p.display_name}`
      : op === 'upload_image'
        ? m.field_photos()
        : String(p.title ?? m.wizard_title_edit())
</script>

<TopAppBar
  title={m.sync_title()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
>
  {#snippet actions()}<Button
      size="sm"
      variant="ghost"
      loading={sync.running}
      onclick={() => sync.run()}>{m.sync_retry()}</Button
    >{/snippet}
</TopAppBar>
{#if sync.items.length}
  <div class="flex flex-col gap-2 p-4">
    {#each sync.items as i (i.id)}
      <Card>
        <div class="flex items-center justify-between gap-2">
          <div>
            <p class="font-semibold">{label(i.op, i.payload)}</p>
            <p class="text-text-muted text-sm">{ago(new Date(i.created_at).toISOString())}</p>
          </div>
          <StatusPill
            status={i.status === 'queued' || i.status === 'sending' ? 'draft' : 'rejected'}
            label={i.status === 'queued' || i.status === 'sending'
              ? m.status_draft_offline()
              : m.sync_needs_attention()}
          />
        </div>
        {#if i.last_error && (i.status === 'failed' || i.status === 'conflict')}
          <p class="text-danger mt-2 text-sm">
            {errorMessage(
              new ApiError(400, { code: i.last_error, title: '', status: 400 } as never),
            )}
          </p>
          <div class="mt-2 flex justify-end gap-2">
            <Button size="sm" variant="ghost" onclick={() => sync.discard(i.id)}
              >{m.sync_discard()}</Button
            >
            <Button size="sm" onclick={() => sync.retry(i.id)}>{m.sync_retry()}</Button>
          </div>
        {/if}
      </Card>
    {/each}
  </div>
{:else}
  <EmptyState title={m.sync_all_done()} />
{/if}
