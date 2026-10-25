<script lang="ts">
  import { goto } from '$app/navigation'
  import { page } from '$app/state'
  import { onDestroy } from 'svelte'
  import { Button, OtpInput, TopAppBar, haptic } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { session, deviceId } from '#lib/session.svelte'
  import { prefs } from '#lib/prefs.svelte'

  const phone = page.url.searchParams.get('phone') ?? ''
  let code = $state('')
  let error = $state<string>()
  let busy = $state(false)
  let wait = $state(60)
  const timer = setInterval(() => wait > 0 && wait--, 1000)
  onDestroy(() => clearInterval(timer))

  async function verify(c = code) {
    if (busy || c.length !== 6) return
    busy = true
    error = undefined
    try {
      const s = await unwrap(
        api.POST('/v1/auth/otp/verify', { body: { phone, code: c, device_id: await deviceId() } }),
      )
      await session.signIn(s)
      haptic('success')
      const next = page.url.searchParams.get('next')
      goto(s.needs_onboarding ? '/onboarding' : next || '/', { replaceState: true })
    } catch (e) {
      error = errorMessage(e)
      code = ''
    } finally {
      busy = false
    }
  }

  async function resend() {
    error = undefined
    try {
      await unwrap(api.POST('/v1/auth/otp/request', { body: { phone, locale: prefs.locale } }))
      wait = 60
    } catch (e) {
      error = errorMessage(e)
    }
  }
</script>

<div class="-mx-5 -mt-6">
  <TopAppBar
    title={m.verify_title()}
    large={false}
    back={() => history.back()}
    backLabel={m.action_back()}
  />
</div>
<div class="flex flex-1 flex-col">
  <h1 class="mt-6 text-2xl font-bold">{m.verify_title()}</h1>
  <p class="text-text-muted mt-1">
    {m.verify_subtitle({ phone: `+213 ${phone.replace(/^0/, '')}` })}
  </p>
  <div class="mt-8">
    <OtpInput bind:value={code} label={m.verify_title()} error={!!error} oncomplete={verify} />
    {#if error}<p class="text-danger mt-3 text-center text-sm" role="alert">{error}</p>{/if}
  </div>
  <div class="mt-6 flex justify-center">
    {#if wait > 0}
      <p class="text-text-muted text-sm" aria-live="polite">
        {m.verify_resend_in({ seconds: wait })}
      </p>
    {:else}
      <Button variant="ghost" onclick={resend}>{m.verify_resend()}</Button>
    {/if}
  </div>
  <div class="mt-auto flex flex-col gap-2 pt-8">
    <Button size="lg" block loading={busy} disabled={code.length !== 6} onclick={() => verify()}
      >{m.action_confirm()}</Button
    >
    <Button variant="ghost" block href="/login?phone={encodeURIComponent(phone)}"
      >{m.verify_change_number()}</Button
    >
  </div>
</div>
