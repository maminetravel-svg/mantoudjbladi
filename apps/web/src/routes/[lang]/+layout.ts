import { error } from '@sveltejs/kit'
import { content, LANGS, type Lang } from '#lib/content'

export function load({ params, url }) {
  const lang = params.lang as Lang
  if (!LANGS.includes(lang)) error(404)
  // Same page in the other language, for the switcher and hreflang.
  const rest = url.pathname.slice(3)
  return { lang, t: content[lang], rest }
}
