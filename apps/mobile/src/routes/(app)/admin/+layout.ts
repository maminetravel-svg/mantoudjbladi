import { redirect } from '@sveltejs/kit'
import { api, unwrap } from '#lib/api'
import { session } from '#lib/session.svelte'

export async function load({ parent }) {
  await parent()
  // The cached user may predate an admin grant: ask the server before turning away.
  if (!session.isAdmin) await session.refresh(() => unwrap(api.GET('/v1/me')))
  if (!session.isAdmin) redirect(307, '/')
}
