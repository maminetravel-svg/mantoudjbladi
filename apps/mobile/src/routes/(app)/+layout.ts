import { redirect } from '@sveltejs/kit'
import { prefs } from '#lib/prefs.svelte'
import { session } from '#lib/session.svelte'

export async function load({ parent, url }) {
  await parent()
  if (!prefs.chosenLocale) redirect(307, '/welcome')
  if (!session.signedIn) redirect(307, `/login?next=${encodeURIComponent(url.pathname)}`)
  if (session.needsOnboarding) redirect(307, '/onboarding')
}
