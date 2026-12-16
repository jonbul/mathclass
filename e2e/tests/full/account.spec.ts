import { readFileSync } from 'node:fs'
import { test, expect } from '../../lib/fixtures'
import { runPassword, runUser } from '../../lib/users'

test('suggestions: statuses, notice, create one @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('suggest')
  // reviewed suggestions show a one-time notice on the map
  await page.goto('/learn')
  const notice = page.getByTestId('suggestion-notice')
  await expect(notice).toBeVisible()
  await page.getByTestId('suggestion-notice-ok').click()
  await expect(notice).toHaveCount(0)
  await page.reload()
  await expect(page.getByTestId('planet').first()).toBeVisible() // cycle 34: the planet overview
  await expect(notice).toHaveCount(0)

  await page.goto('/suggestions')
  await expect(page.locator('li.item[data-status="accepted"]')).toContainText('[e2e] ok')
  await expect(page.locator('li.item[data-status="rejected"]')).toContainText('[e2e] not now')
  const text = `[e2e] automated test suggestion ${Date.now()}`
  await page.locator('textarea').fill(text)
  await page.locator('form button[type=submit]').click()
  await expect(page.locator('li.item[data-status="pending"]').first()).toContainText(text)
  const mine = await (await apiAs('suggest')).get('/suggestions/mine')
  expect(JSON.stringify(mine)).toContain(text)
})

test('suggestions: admin accepts a pending one @full', async ({ page, loginAs, apiAs }) => {
  test.skip(process.env.E2E_ADMIN !== '1', 'admin flows need the CI-only admin test account (E2E_ADMIN=1)')
  await loginAs('suggest_admin')
  await page.goto('/claude#suggestions')
  const item = page.locator('.sugg-item', { hasText: '[e2e] automated test suggestion (pending)' }).first()
  await expect(item).toBeVisible()
  await item.locator('.sg-accept').click()
  await item.locator('textarea').fill('[e2e] accepted by the admin test')
  await item.locator('form button[type=submit]').click()
  await expect.poll(async () => {
    const mine = await (await apiAs('suggest_pend')).get('/suggestions/mine')
    const list = mine.suggestions ?? mine
    return list[0]?.status
  }).toBe('accepted')
})

test('profile: data export downloads my data @full', async ({ page, loginAs }) => {
  const me = await loginAs('profile')
  await page.goto('/profile')
  await expect(page.locator('#main h1')).toHaveText(me.username)
  const dl = page.waitForEvent('download')
  await page.getByTestId('export-btn').click()
  const file = await (await dl).path()
  const data = JSON.parse(readFileSync(file!, 'utf8'))
  expect(data.format).toBe('mathclass-export')
  expect(data.profile.username).toBe(me.username)
  expect(data.progress.map((p: any) => p.skill_key)).toContain('count_to_20')
  expect(JSON.stringify(data)).not.toMatch(/password_hash|argon2|token_hash/)
})

test('profile: account deletion logs out and removes the account @full', async ({ page, loginAs, apiAs }) => {
  const me = await loginAs('deleteme')
  await page.goto('/profile')
  await page.getByTestId('delete-start').click()
  const form = page.getByTestId('delete-form')
  await form.locator('input[autocomplete="current-password"]').fill(runPassword())
  await page.getByTestId('delete-confirm').fill(me.username)
  await page.getByTestId('delete-submit').click()
  const confirm = page.locator('dialog[open]')
  await expect(confirm).toContainText(me.username) // last-step confirmation names the account
  await confirm.locator('button.btn-red').click()
  await expect(page).toHaveURL(/\/goodbye$/)
  await expect(page.getByTestId('goodbye')).toBeVisible()
  const r = await (await apiAs('deleteme')).raw('GET', '/auth/me')
  expect(r.status()).toBe(401)
  const login = await (await apiAs(null)).raw('POST', '/auth/login', { login: me.username, password: runPassword() })
  expect(login.status()).toBe(401)
  expect(runUser('deleteme').username).toBe(me.username)
})
