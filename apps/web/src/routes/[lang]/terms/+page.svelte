<script lang="ts">
  import { terms } from '#lib/legal'
  import LegalPage from '#lib/components/LegalPage.svelte'
  let { data } = $props()
</script>

<LegalPage doc={terms[data.lang]} t={data.t} lang={data.lang} path="/terms" />
