<script lang="ts">
  import { privacy } from '#lib/legal'
  import LegalPage from '#lib/components/LegalPage.svelte'
  let { data } = $props()
</script>

<LegalPage doc={privacy[data.lang]} t={data.t} lang={data.lang} path="/privacy" />
