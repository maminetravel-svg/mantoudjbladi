import QRCode from 'qrcode'
import { SITE } from '#lib/content'

export const prerender = true

export async function GET() {
  const svg = await QRCode.toString(`${SITE}/ar/download`, {
    type: 'svg',
    margin: 1,
    color: { dark: '#1b4332', light: '#ffffff' },
  })
  return new Response(svg, { headers: { 'content-type': 'image/svg+xml' } })
}
