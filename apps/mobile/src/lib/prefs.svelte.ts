// Device preferences: language and theme. Locale also drives <html lang dir>.
import { getLocale, setLocale, locales } from '#lib/paraglide/runtime.js'
import { kv } from './kv'

export type Locale = (typeof locales)[number]
export type Theme = 'system' | 'light' | 'dark'

class Prefs {
  locale = $state<Locale>(getLocale() as Locale)
  theme = $state<Theme>('system')
  /** First run: show the language picker. */
  chosenLocale = $state(false)
  ready = $state(false)

  get dir(): 'rtl' | 'ltr' {
    return this.locale === 'ar' ? 'rtl' : 'ltr'
  }

  async load() {
    const [locale, theme] = await Promise.all([kv.get<Locale>('locale'), kv.get<Theme>('theme')])
    if (locale && locales.includes(locale)) {
      this.locale = locale
      this.chosenLocale = true
    } else {
      this.locale = deviceLocale()
    }
    this.theme = theme ?? 'system'
    setLocale(this.locale, { reload: false })
    this.apply()
    this.ready = true
  }

  async setLocale(l: Locale) {
    this.locale = l
    this.chosenLocale = true
    setLocale(l, { reload: false })
    this.apply()
    await kv.set('locale', l)
  }

  async setTheme(t: Theme) {
    this.theme = t
    this.apply()
    await kv.set('theme', t)
  }

  apply() {
    const html = document.documentElement
    html.lang = this.locale
    html.dir = this.dir
    const dark =
      this.theme === 'dark' ||
      (this.theme === 'system' && matchMedia('(prefers-color-scheme: dark)').matches)
    html.dataset.theme = dark ? 'dark' : 'light'
  }
}

/** Device language → supported locale; Arabic otherwise. */
export function deviceLocale(langs: readonly string[] = navigator.languages ?? []): Locale {
  for (const l of langs) {
    const base = l.toLowerCase().split('-')[0]
    if (base === 'ar' || base === 'fr') return base
  }
  return 'ar'
}

export const prefs = new Prefs()
