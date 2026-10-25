import { test, expect } from '@playwright/test'

// Plan 9.5: visual regression for the component gallery in all four theme × language combinations.
for (const theme of ['light', 'dark']) {
  for (const lang of ['ar', 'fr']) {
    test(`showcase ${theme} ${lang}`, async ({ page }) => {
      await page.goto(`/dev/ui?theme=${theme}&lang=${lang}`)
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme)
      await expect(page.locator('html')).toHaveAttribute('dir', lang === 'ar' ? 'rtl' : 'ltr')
      await page.evaluate(() => document.fonts.ready)
      await expect(page).toHaveScreenshot(`showcase-${theme}-${lang}.png`, {
        fullPage: true,
        maxDiffPixelRatio: 0.01,
      })
    })
  }
}
