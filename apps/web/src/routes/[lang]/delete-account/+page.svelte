<script lang="ts">
  import { deletion } from '#lib/legal'
  import LegalPage from '#lib/components/LegalPage.svelte'
  let { data } = $props()
</script>

<LegalPage doc={deletion[data.lang]} t={data.t} lang={data.lang} path="/delete-account" />
