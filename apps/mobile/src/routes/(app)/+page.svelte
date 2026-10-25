<script lang="ts">
  import { session } from '#lib/session.svelte'
  import FarmerHome from '#lib/components/FarmerHome.svelte'
  import AgentHome from '#lib/components/AgentHome.svelte'
  import BuyerHome from '#lib/components/BuyerHome.svelte'
</script>

{#if session.role === 'farmer'}
  <FarmerHome />
{:else if session.role === 'agent'}
  <AgentHome />
{:else}
  <BuyerHome />
{/if}
