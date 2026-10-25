<script lang="ts">
  import { page } from '$app/state'
  import { createQuery } from '@tanstack/svelte-query'
  import { Sprout, Phone } from '@lucide/svelte'
  import { Avatar, Badge, Button, Card, TopAppBar } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap } from '#lib/api'
  import { keys } from '#lib/queries'
  import { wilayasQuery, wilayaName } from '#lib/geo'
  import QueryState from '#lib/components/QueryState.svelte'

  const id = $derived(page.params.id!)
  const farmer = createQuery(() => ({
    queryKey: keys.farmer(id),
    queryFn: () => unwrap(api.GET('/v1/farmers/{id}', { params: { path: { id } } })),
  }))
  const wilayas = wilayasQuery()
</script>

<QueryState query={farmer}>
  {#snippet children(f)}
    <TopAppBar
      title={f.display_name}
      large={false}
      back={() => history.back()}
      backLabel={m.action_back()}
    />
    <div class="flex flex-col gap-4 p-4">
      <Card>
        <div class="flex items-center gap-4">
          <Avatar name={f.display_name} size={64} />
          <div>
            <p class="text-lg font-semibold">{f.display_name}</p>
            <p class="text-text-muted text-sm">{wilayaName(wilayas.data, f.wilaya_code)}</p>
            <Badge tone="primary">{m.farmer_trust({ deals: f.deals_completed })}</Badge>
          </div>
        </div>
        {#if f.bio}<p class="mt-3 text-sm">{f.bio}</p>{/if}
        {#if f.phone}<Button variant="secondary" block class="mt-3" href="tel:{f.phone}"
            ><Phone size={18} /><span dir="ltr">{f.phone}</span></Button
          >{/if}
      </Card>
      <Button size="lg" href="/listings/new?kind=crop&farmer={f.id}"
        ><Sprout size={20} />{m.agent_new_crop()}</Button
      >
    </div>
  {/snippet}
</QueryState>
