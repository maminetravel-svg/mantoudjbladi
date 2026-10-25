<script lang="ts">
  import { page } from '$app/state'
  import type { Schemas } from '@mfb/api-client'
  import ListingForm from '#lib/components/ListingForm.svelte'

  const q = page.url.searchParams
  const kind = (q.get('kind') as Schemas['Kind'] | null) ?? undefined
  const intent = (q.get('intent') as Schemas['Intent'] | null) ?? undefined
</script>

<ListingForm
  initialKind={kind}
  initialIntent={intent}
  initialFarmer={q.get('farmer') ?? undefined}
/>
