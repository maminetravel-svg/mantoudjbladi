<script lang="ts">
  import { page } from '$app/state'
  import { createQuery } from '@tanstack/svelte-query'
  import type { Schemas } from '@mfb/api-client'
  import { ApiError, authFetch } from '#lib/api'
  import { API_URL } from '#lib/platform'
  import ListingForm from '#lib/components/ListingForm.svelte'
  import QueryState from '#lib/components/QueryState.svelte'

  // Read with the ETag so the save can detect edits made elsewhere (412).
  const q = createQuery(() => ({
    queryKey: ['listings', 'edit', page.params.id],
    queryFn: async () => {
      const res = await authFetch(new Request(`${API_URL}/v1/listings/${page.params.id}`))
      if (!res.ok) throw new ApiError(res.status, await res.json().catch(() => null))
      return { listing: (await res.json()) as Schemas['Listing'], etag: res.headers.get('etag') }
    },
    staleTime: 0,
  }))
</script>

<QueryState query={q}>
  {#snippet children(d)}<ListingForm existing={d.listing} etag={d.etag} />{/snippet}
</QueryState>
