// Locale-aware formatting. Western digits in both locales (common in Algeria).
import { prefs } from './prefs.svelte'

const tag = () => (prefs.locale === 'ar' ? 'ar-DZ-u-nu-latn' : 'fr-DZ')

/** Integer DZD centimes → "12 500 DA". */
export function dzd(centimes: number): string {
  return new Intl.NumberFormat(tag(), {
    style: 'currency',
    currency: 'DZD',
    maximumFractionDigits: centimes % 100 === 0 ? 0 : 2,
  }).format(centimes / 100)
}

export function number(n: number): string {
  return new Intl.NumberFormat(tag()).format(n)
}

export function date(iso: string, opts: Intl.DateTimeFormatOptions = { dateStyle: 'medium' }) {
  return new Intl.DateTimeFormat(tag(), opts).format(new Date(iso))
}

/** "3 h ago" style relative time. */
export function ago(iso: string): string {
  const s = Math.round((new Date(iso).getTime() - Date.now()) / 1000)
  const rtf = new Intl.RelativeTimeFormat(tag(), { numeric: 'auto' })
  const steps: [Intl.RelativeTimeFormatUnit, number][] = [
    ['year', 31536000],
    ['month', 2592000],
    ['week', 604800],
    ['day', 86400],
    ['hour', 3600],
    ['minute', 60],
  ]
  for (const [unit, secs] of steps)
    if (Math.abs(s) >= secs) return rtf.format(Math.round(s / secs), unit)
  return rtf.format(s, 'second')
}
