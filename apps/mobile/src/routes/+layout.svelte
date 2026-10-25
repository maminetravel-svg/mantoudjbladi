<script lang="ts">
  import '../app.css'
  import { QueryClientProvider } from '@tanstack/svelte-query'
  import { Toaster } from '@mfb/ui'
  import { onNavigate } from '$app/navigation'
  import { queryClient } from '#lib/query'
  import { prefs } from '#lib/prefs.svelte'
  import { initBackButton } from '#lib/back'
  import { onMount } from 'svelte'

  let { children } = $props()

  onMount(() => {
    const mq = matchMedia('(prefers-color-scheme: dark)')
    const onScheme = () => prefs.apply()
    mq.addEventListener('change', onScheme)
    const stopBack = initBackButton()
    return () => {
      mq.removeEventListener('change', onScheme)
      stopBack()
    }
  })

  // Cross-fade between pages where the View Transitions API exists.
  onNavigate((nav) => {
    if (!document.startViewTransition || nav.from?.url.pathname === nav.to?.url.pathname) return
    return new Promise((resolve) => {
      document.startViewTransition(async () => {
        resolve()
        await nav.complete
      })
    })
  })
</script>

<QueryClientProvider client={queryClient}>
  {#key prefs.locale}
    {@render children()}
  {/key}
  <Toaster />
</QueryClientProvider>
