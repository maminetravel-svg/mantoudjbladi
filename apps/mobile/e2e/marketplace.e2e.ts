import { test, expect, type Browser, type Page } from '@playwright/test'
import { freshPhone, onboard, signIn, sql } from './helpers'

// Plan 10 acceptance: farmer requests mandate → agent accepts; agent creates crop →
// admin approves → buyer pre-orders → farmer accepts → both see contact → complete → review.

async function user(browser: Browser, role: 'Agriculteur' | 'Agent' | 'Acheteur', name: string) {
  const ctx = await browser.newContext({
    locale: 'fr-FR',
    viewport: { width: 412, height: 915 },
    permissions: [],
  })
  const page = await ctx.newPage()
  const phone = freshPhone()
  await signIn(page, phone)
  await onboard(page, role, name)
  return { page, phone }
}

const tab = (p: Page, name: string) => p.getByRole('navigation').getByRole('link', { name })

test('end-to-end marketplace flow across roles', async ({ browser }) => {
  test.setTimeout(180_000)
  const stamp = Date.now().toString().slice(-6)
  const agent = await user(browser, 'Agent', `Agent ${stamp}`)
  const farmer = await user(browser, 'Agriculteur', `Farmer ${stamp}`)

  // Farmer finds the agent (same wilaya) and requests a mandate.
  await farmer.page.getByRole('link', { name: /Trouver un agent/ }).click()
  await farmer.page
    .locator('div.rounded-lg')
    .filter({ hasText: `Agent ${stamp}` })
    .getByRole('button', { name: 'Demander à être représenté' })
    .click()
  await farmer.page
    .getByRole('dialog')
    .getByRole('button', { name: 'Demander à être représenté' })
    .click()
  await expect(farmer.page.getByText('Demande envoyée').first()).toBeVisible()

  // Agent accepts.
  await agent.page.reload()
  await agent.page.getByRole('button', { name: 'Accepter' }).first().click()
  await expect(agent.page.getByText(`Farmer ${stamp}`).first()).toBeVisible()

  // Agent creates a crop for the farmer.
  await agent.page.getByRole('link', { name: 'Nouvelle récolte pour un agriculteur' }).click()
  await agent.page.getByRole('button', { name: /Pour quel agriculteur/ }).click()
  await agent.page.getByRole('option', { name: `Farmer ${stamp}` }).click()
  await agent.page.getByRole('button', { name: 'Suivant' }).click()
  const title = `Tomates ${stamp}`
  await agent.page.getByLabel('Titre').fill(title)
  await agent.page.getByRole('button', { name: 'Type de culture' }).click()
  await agent.page.getByRole('option').first().click()
  await agent.page.getByLabel('Quantité estimée (kg)').fill('2000')
  for (let i = 0; i < 3; i++) await agent.page.getByRole('button', { name: 'Suivant' }).click()
  await agent.page.getByRole('textbox', { name: 'Prix' }).fill('80')
  await agent.page.getByRole('button', { name: 'Suivant' }).click()
  await agent.page.getByRole('button', { name: 'Publier' }).click()
  await expect(agent.page).toHaveURL(/\/listings\/[0-9a-f-]{36}/)
  const listingUrl = agent.page.url()

  // Admin approves.
  const admin = await user(browser, 'Acheteur', `Admin ${stamp}`)
  sql(
    `UPDATE users SET is_admin = true, admin_level = 1 WHERE phone = '+213${admin.phone.slice(1)}'`,
  )
  await admin.page.goto('/admin')
  await admin.page
    .locator('div.rounded-lg')
    .filter({ hasText: title })
    .getByRole('button', { name: 'Approuver' })
    .click()
  await expect(admin.page.getByText('Approuvée').first()).toBeVisible()

  // Buyer pre-orders.
  const buyer = await user(browser, 'Acheteur', `Buyer ${stamp}`)
  await buyer.page.goto(listingUrl)
  await buyer.page.getByRole('button', { name: 'Pré-commander' }).click()
  await buyer.page.getByLabel('Quantité (kg)').fill('500')
  await buyer.page.getByRole('dialog').getByRole('button', { name: 'Envoyer' }).click()
  await expect(buyer.page.getByText('Demande envoyée').first()).toBeVisible()

  // Farmer accepts and sees the buyer's contact.
  await farmer.page.goto('/requests')
  await farmer.page.getByRole('button', { name: 'Accepter' }).first().click()
  await expect(farmer.page.getByRole('link', { name: 'Appeler' }).first()).toBeVisible()

  // Buyer sees the contact, completes, reviews.
  await buyer.page.goto('/')
  await tab(buyer.page, 'Demandes').click()
  await expect(buyer.page.getByRole('link', { name: 'Appeler' }).first()).toBeVisible()
  // The Listing side marks the deal done; then the buyer can review.
  await farmer.page.getByRole('button', { name: 'Marquer comme terminée' }).first().click()
  await expect(farmer.page.getByText('Terminée').first()).toBeVisible()
  await buyer.page.reload()
  await buyer.page.getByRole('button', { name: 'Laisser un avis' }).first().click()
  await buyer.page.getByRole('radio', { name: '5' }).click()
  await buyer.page.getByRole('dialog').getByRole('button', { name: 'Envoyer' }).click()
  await expect(buyer.page.getByText('Merci pour votre avis')).toBeVisible()
})
