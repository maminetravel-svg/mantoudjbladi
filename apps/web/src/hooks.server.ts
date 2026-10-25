import type { Handle } from '@sveltejs/kit/hooks'

// `/ar/...` is right-to-left; `/fr/...` left-to-right. The root redirect page is Arabic.
export const handle: Handle = ({ event, resolve }) => {
  const lang = event.url.pathname.startsWith('/fr') ? 'fr' : 'ar'
  return resolve(event, {
    transformPageChunk: ({ html }) =>
      html.replace('%lang%', lang).replace('%dir%', lang === 'ar' ? 'rtl' : 'ltr'),
  })
}
