import { test, expect } from '@playwright/test'
import { freshPhone, onboard, signIn } from './helpers'

test('buyer signs up in French and lands on the market', async ({ page }) => {
  const phone = freshPhone()
  await signIn(page, phone)
  await onboard(page, 'Acheteur', 'Karim Test')
  await expect(page.getByRole('heading', { name: "Que cherchez-vous aujourd'hui ?" })).toBeVisible()
  await expect(page.locator('html')).toHaveAttribute('dir', 'ltr')
})

test('Arabic is right-to-left', async ({ page }) => {
  await page.goto('/welcome')
  // Device language (fr-FR) is preselected; pick Arabic.
  await page.getByRole('radio', { name: 'العربية' }).click()
  await page.getByRole('button', { name: 'متابعة' }).click()
  await expect(page.locator('html')).toHaveAttribute('dir', 'rtl')
  await expect(page.getByRole('heading', { name: 'مرحبا بك' })).toBeVisible()
})
