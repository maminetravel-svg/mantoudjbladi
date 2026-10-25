import { LANGS, SITE } from '#lib/content'

export const prerender = true
const PAGES = ['', '/download', '/privacy', '/terms', '/delete-account']

export function GET() {
  const urls = PAGES.flatMap((p) =>
    LANGS.map(
      (l) =>
        `<url><loc>${SITE}/${l}${p}</loc>${LANGS.map((a) => `<xhtml:link rel="alternate" hreflang="${a}" href="${SITE}/${a}${p}"/>`).join('')}</url>`,
    ),
  )
  return new Response(
    `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">${urls.join('')}</urlset>`,
    { headers: { 'content-type': 'application/xml' } },
  )
}
