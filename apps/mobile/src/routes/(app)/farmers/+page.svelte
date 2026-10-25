<script lang="ts">
  import { UserPlus, Search, CloudOff } from '@lucide/svelte'
  import { Avatar, Badge, Button, Card, TopAppBar } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { myFarmers } from '#lib/queries'
  import { sync } from '#lib/sync/engine.svelte'
  import { wilayasQuery, wilayaName } from '#lib/geo'
  import QueryState from '#lib/components/QueryState.svelte'

  const farmers = myFarmers()
  const wilayas = wilayasQuery()
  let q = $state('')
  const queued = $derived(sync.items.filter((i) => i.op === 'create_farmer'))
  const match = (name: string) => name.toLowerCase().includes(q.trim().toLowerCase())
</script>

<TopAppBar title={m.agent_my_farmers()}>
  {#snippet actions()}<Button size="sm" href="/farmers/new"
      ><UserPlus size={18} />{m.agent_add_farmer()}</Button
    >{/snippet}
</TopAppBar>
<div class="px-4 pb-3">
  <label class="rounded-pill bg-surface shadow-soft flex min-h-12 items-center gap-2 px-4">
    <Search size={18} class="text-text-muted" /><input
      bind:value={q}
      placeholder={m.farmer_search()}
      aria-label={m.farmer_search()}
      class="flex-1 bg-transparent outline-none"
    />
  </label>
</div>
<div class="flex flex-col gap-2 px-4">
  {#each queued.filter((i) => match(String(i.payload.display_name))) as i (i.id)}
    <Card
      ><div class="flex items-center gap-3">
        <Avatar name={String(i.payload.display_name)} /><span class="flex-1 font-semibold"
          >{i.payload.display_name}</span
        ><Badge tone="info"><CloudOff size={12} />{m.status_draft_offline()}</Badge>
      </div></Card
    >
  {/each}
</div>
<QueryState
  query={farmers}
  empty={queued.length ? undefined : { title: m.agent_no_farmers() }}
  isEmpty={(d) => d.items.length === 0}
>
  {#snippet children(d)}
    <div class="mt-2 flex flex-col gap-2 px-4">
      {#each d.items.filter((f) => match(f.display_name)) as f (f.id)}
        <Card href="/farmers/{f.id}">
          <div class="flex items-center gap-3">
            <Avatar name={f.display_name} />
            <div class="flex-1">
              <p class="font-semibold">{f.display_name}</p>
              <p class="text-text-muted text-sm">
                {wilayaName(wilayas.data, f.wilaya_code)} · {m.farmer_trust({
                  deals: f.deals_completed,
                })}
              </p>
            </div>
          </div>
        </Card>
      {/each}
    </div>
  {/snippet}
</QueryState>
