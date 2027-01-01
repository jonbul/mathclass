// Cycle 57 (GDPR): players from before the age question answer it once; sign-up asks it too.
import { test, expect } from '../../lib/fixtures'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'

test.use({ viewport: { width: 390, height: 844 } })

test('the age question: asked once, then back to the page; hidden from the leaderboards @full', async ({ page, loginAs }, info) => {
  const axe = new AxeAudit(page, info)
  await loginAs('asks_age')
  await page.goto('/badges')
  await expect(page).toHaveURL(/\/age\?redirect=\/badges$/)
  await expect(page.locator('header nav.nav')).toHaveCount(0)
  await axe.scan('age')
  await page.getByTestId('age-save').click()
  await expect(page.getByRole('alert')).toBeVisible()
  await axe.scan('age: error')
  // one's own data can be reached before answering
  await page.goto('/profile')
  await expect(page).toHaveURL(/\/profile$/)
  await page.goto('/badges')
  await page.getByTestId('age-14plus').check()
  await expect(page.getByTestId('age-board')).not.toBeChecked()
  await page.getByTestId('age-save').click()
  await expect(page).toHaveURL(/\/badges$/)
  const me = await page.request.get('/api/auth/me').then((r) => r.json())
  expect(me.user).toMatchObject({ needs_age: false, show_on_leaderboard: false })
  await page.goto('/learn')
  await expect(page).toHaveURL(/\/learn$/)
  await axe.assertClean()
})

test('under 14: a parent gives permission, or nothing is saved @full', async ({ page, loginAs }, info) => {
  const axe = new AxeAudit(page, info)
  await loginAs('asks_age_kid')
  await page.goto('/learn')
  await page.getByTestId('age-under14').check()
  await page.getByTestId('age-save').click()
  await expect(page.getByRole('alert')).toBeVisible()
  await axe.scan('age: under 14')
  expect(await horizontalOverflow(page)).toBeLessThanOrEqual(0)
  expect((await page.request.get('/api/auth/me').then((r) => r.json())).user.needs_age).toBe(true)
  await page.getByTestId('age-parent').check()
  await page.getByTestId('age-save').click()
  await expect(page).toHaveURL(/\/learn$/)
  await axe.assertClean()
})
