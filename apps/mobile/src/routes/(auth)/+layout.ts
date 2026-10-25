import { redirect } from '@sveltejs/kit'
import { prefs } from '#lib/prefs.svelte'
import { session } from '#lib/session.svelte'

export async function load({ url, parent }) {
  await parent()
  const path = url.pathname
  if (!prefs.chosenLocale && path !== '/welcome') redirect(307, '/welcome')
  if (session.signedIn && !session.needsOnboarding) redirect(307, '/')
  if (session.needsOnboarding && path !== '/onboarding') redirect(307, '/onboarding')
  if (!session.signedIn && path === '/onboarding') redirect(307, '/login')
}
