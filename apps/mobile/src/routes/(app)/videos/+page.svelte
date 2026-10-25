<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query'
  import { TopAppBar, YouTubeLite } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap } from '#lib/api'
  import { date } from '#lib/format'
  import QueryState from '#lib/components/QueryState.svelte'

  const videos = createQuery(() => ({
    queryKey: ['videos'],
    queryFn: () => unwrap(api.GET('/v1/videos')),
    staleTime: 30 * 60_000,
  }))
</script>

<TopAppBar
  title={m.videos_title()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
<QueryState query={videos} empty={{ title: m.videos_empty() }}>
  {#snippet children(list)}
    <div class="flex flex-col gap-5 p-4">
      {#each list as v (v.id)}
        <article>
          <YouTubeLite id={v.id} title={v.title} playLabel={m.video_play()} />
          <h2 class="mt-2 font-semibold">{v.title}</h2>
          <p class="text-text-muted text-sm">{date(v.published)}</p>
        </article>
      {/each}
    </div>
  {/snippet}
</QueryState>
