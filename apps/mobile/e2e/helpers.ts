import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { expect, type Page } from '@playwright/test'

const LOG = process.env.E2E_API_LOG ?? ''

/** Last OTP the console SMS provider "sent" to +213<national>. */
export async function otpFor(national: string): Promise<string> {
  const e164 = `+213${national.replace(/^0/, '')}`
  for (let i = 0; i < 20; i++) {
    const lines = readFileSync(LOG, 'utf8')
      .split('\n')
      .filter((l) => l.includes('ConsoleSms') && l.includes(e164))
    const code = lines.at(-1)?.match(/\b(\d{6})\b/)?.[1]
    if (code) return code
    await new Promise((r) => setTimeout(r, 250))
  }
  throw new Error(`no OTP for ${e164} in ${LOG}`)
}

/** Fresh phone per run so onboarding always starts clean. */
export const freshPhone = () => `05${String(Date.now()).slice(-8)}`

export async function signIn(page: Page, phone: string, locale: 'fr' | 'ar' = 'fr') {
  await page.goto('/welcome')
  await page.getByRole('radio', { name: locale === 'fr' ? 'Français' : 'العربية' }).click()
  await page.getByRole('button', { name: locale === 'fr' ? 'Continuer' : 'متابعة' }).click()
  await page.getByLabel(/Numéro|رقم/).fill(phone)
  await page.getByRole('button', { name: /Recevoir|أرسل/ }).click()
  await expect(page).toHaveURL(/\/verify/)
  await page
    .getByLabel(/Code|رمز/)
    .first()
    .fill(await otpFor(phone))
}

export async function onboard(
  page: Page,
  role: 'Agriculteur' | 'Agent' | 'Acheteur',
  name: string,
) {
  await expect(page).toHaveURL(/\/onboarding/)
  await page.getByRole('radio', { name: new RegExp(role) }).click()
  await page.getByRole('button', { name: 'Continuer' }).click()
  await page.getByLabel('Nom complet').fill(name)
  await page.getByRole('button', { name: 'Wilaya' }).click()
  await page.getByPlaceholder('Rechercher…').fill('Blida')
  await page.getByRole('option', { name: /Blida/ }).first().click()
  await page.getByRole('button', { name: 'Continuer' }).click()
  await expect(page).toHaveURL('/')
}

/** Runs SQL against the test database (setup only, e.g. granting admin). Uses
 *  $E2E_DATABASE_URL with psql when set (CI), else the local dev compose container. */
export function sql(query: string) {
  if (process.env.E2E_DATABASE_URL) {
    execFileSync('psql', [process.env.E2E_DATABASE_URL, '-c', query])
    return
  }
  execFileSync('docker', [
    'compose',
    '-f',
    '../../infra/docker-compose.dev.yml',
    'exec',
    '-T',
    'postgres',
    'psql',
    '-U',
    'mfb',
    '-d',
    'mfb',
    '-c',
    query,
  ])
}
