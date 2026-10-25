import { test } from '@playwright/test'
import { freshPhone, onboard, signIn } from './helpers'

// Captures the website's phone-mockup screenshots: SITE_SHOTS=1 bunx playwright test site-screenshots
test.skip(!process.env.SITE_SHOTS, 'asset generation only')

for (const lang of ['ar', 'fr'] as const) {
  test(`home screenshot ${lang}`, async ({ page }) => {
    await page.setViewportSize({ width: 360, height: 760 })
    await signIn(page, freshPhone(), 'fr')
    await onboard(page, 'Acheteur', lang === 'ar' ? 'كريم' : 'Karim')
    await page.goto('/profile')
    await page.getByRole('button', { name: lang === 'ar' ? 'العربية' : 'Français' }).click()
    await page.goto('/')
    await page.waitForTimeout(1500)
    await page.screenshot({ path: `../web/static/screenshots/${lang}-home.png` })
  })
}
