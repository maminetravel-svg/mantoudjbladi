<script lang="ts">
  import { goto } from '$app/navigation'
  import { Check } from '@lucide/svelte'
  import { Button } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { prefs, type Locale } from '#lib/prefs.svelte'

  let choice = $state<Locale>(prefs.locale)
  const options: { l: Locale; label: string }[] = [
    { l: 'ar', label: 'العربية' },
    { l: 'fr', label: 'Français' },
  ]

  async function go() {
    await prefs.setLocale(choice)
    goto('/login', { replaceState: true })
  }
</script>

<div class="flex flex-1 flex-col items-center justify-center text-center">
  <img src="/logo.webp" alt="" width="112" height="112" class="rounded-lg" />
  <h1 class="mt-4 text-2xl font-bold">منتوج بلادي · Mantoudj Bladi</h1>
  <p class="text-text-muted mt-6">اختر لغتك · Choisissez votre langue</p>
  <div class="mt-4 flex w-full flex-col gap-3" role="radiogroup">
    {#each options as o (o.l)}
      <button
        role="radio"
        aria-checked={choice === o.l}
        lang={o.l}
        onclick={() => (choice = o.l)}
        class="bg-surface flex min-h-16 items-center justify-between rounded-lg border-2 px-5 text-lg font-semibold transition
          {choice === o.l ? 'border-primary' : 'border-border'}"
      >
        {o.label}
        {#if choice === o.l}<Check class="text-primary" />{/if}
      </button>
    {/each}
  </div>
</div>
<Button size="lg" block onclick={go}>{choice === 'ar' ? 'متابعة' : 'Continuer'}</Button>
<span class="sr-only">{m.lang_pick_title()}</span>
