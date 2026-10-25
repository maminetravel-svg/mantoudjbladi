<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query'
  import { Card, TopAppBar } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap } from '#lib/api'
  import { number } from '#lib/format'
  import { kindLabel, statusLabel } from '#lib/labels'
  import QueryState from '#lib/components/QueryState.svelte'

  const stats = createQuery(() => ({
    queryKey: ['admin', 'stats'],
    queryFn: () => unwrap(api.GET('/v1/admin/stats')),
  }))
  const sum = (o: unknown) =>
    Object.values((o ?? {}) as Record<string, number>).reduce((a, b) => a + b, 0)

  // 30-day sign-ups as a sparkline path, zero-filled for missing days.
  function spark(rows: { day: string; count: number }[]) {
    const byDay = new Map(rows.map((r) => [r.day, r.count]))
    const days = Array.from({ length: 30 }, (_, i) =>
      new Date(Date.now() - (29 - i) * 864e5).toISOString().slice(0, 10),
    )
    const vals = days.map((d) => byDay.get(d) ?? 0)
    const max = Math.max(1, ...vals)
    return {
      total: vals.reduce((a, b) => a + b, 0),
      d: vals.map((v, i) => `${i ? 'L' : 'M'}${(i / 29) * 100},${30 - (v / max) * 28}`).join(' '),
    }
  }
</script>

<TopAppBar
  title={m.admin_stats()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
<QueryState query={stats}>
  {#snippet children(s)}
    {@const sp = spark(s.signups_last_30_days as { day: string; count: number }[])}
    {@const listings = s.listings as Record<string, Record<string, number>>}
    <div class="grid grid-cols-2 gap-3 p-4">
      <Card
        ><p class="text-text-muted text-sm">{m.admin_stats_users()}</p>
        <p class="text-2xl font-bold">{number(sum(s.users_by_role))}</p></Card
      >
      <Card
        ><p class="text-text-muted text-sm">{m.admin_stats_pending()}</p>
        <p class="text-warning text-2xl font-bold">{number(s.pending_queue)}</p></Card
      >
      <Card class="col-span-2">
        <p class="text-text-muted text-sm">{m.admin_stats_signups()}</p>
        <p class="text-2xl font-bold">{number(sp.total)}</p>
        <svg
          viewBox="0 0 100 32"
          preserveAspectRatio="none"
          class="mt-2 h-12 w-full"
          aria-hidden="true"
        >
          <path
            d={sp.d}
            fill="none"
            stroke="var(--color-primary)"
            stroke-width="1.5"
            vector-effect="non-scaling-stroke"
          />
        </svg>
      </Card>
      {#each Object.entries(listings) as [kind, byStatus] (kind)}
        <Card>
          <p class="text-text-muted text-sm">{m.admin_stats_listings()} · {kindLabel(kind)}</p>
          <p class="text-2xl font-bold">{number(sum(byStatus))}</p>
          <ul class="text-text-muted mt-1 text-xs">
            {#each Object.entries(byStatus) as [st, n] (st)}<li>
                {statusLabel(st)}: {number(n)}
              </li>{/each}
          </ul>
        </Card>
      {/each}
    </div>
  {/snippet}
</QueryState>
