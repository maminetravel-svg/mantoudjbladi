<script lang="ts">
  import { goto } from '$app/navigation'
  import { page } from '$app/state'
  import { Button, PhoneInput, haptic } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage, fieldMessage, ApiError } from '#lib/api'
  import { prefs } from '#lib/prefs.svelte'

  let phone = $state(page.url.searchParams.get('phone') ?? '')
  let error = $state<string>()
  let busy = $state(false)

  async function send(e: SubmitEvent) {
    e.preventDefault()
    error = undefined
    if (phone.replace(/\D/g, '').length < 9) {
      error = m.error_invalid_phone()
      return
    }
    busy = true
    try {
      await unwrap(api.POST('/v1/auth/otp/request', { body: { phone, locale: prefs.locale } }))
      haptic()
      const next = page.url.searchParams.get('next')
      goto(
        `/verify?phone=${encodeURIComponent(phone)}${next ? `&next=${encodeURIComponent(next)}` : ''}`,
      )
    } catch (err) {
      error =
        err instanceof ApiError && err.fields.phone
          ? fieldMessage(err.fields.phone)
          : errorMessage(err)
    } finally {
      busy = false
    }
  }
</script>

<form class="flex flex-1 flex-col" onsubmit={send} novalidate>
  <div class="flex flex-col items-center pt-8 text-center">
    <img src="/logo.webp" alt="" width="88" height="88" class="rounded-lg" />
    <h1 class="mt-5 text-2xl font-bold">{m.login_title()}</h1>
    <p class="text-text-muted mt-1">{m.login_subtitle()}</p>
  </div>
  <div class="mt-10">
    <PhoneInput id="phone" label={m.login_phone_label()} bind:value={phone} {error} autofocus />
  </div>
  <div class="mt-auto flex flex-col gap-3 pt-8">
    <Button type="submit" size="lg" block loading={busy}>{m.login_send_code()}</Button>
    <p class="text-text-muted text-center text-xs">{m.login_terms()}</p>
  </div>
</form>
