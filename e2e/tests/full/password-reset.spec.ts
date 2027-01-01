import { test, expect } from '../../lib/fixtures'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { BASE_URL } from '../../lib/api'
import { freshUsername, runPassword } from '../../lib/users'

// Cycle 47: an administrator gives a player who forgot their password a temporary one (/claude →
// Users) → the player's session is closed → they log in with it, must choose their own, and play.
test('admin resets a password → temporary login → own password → everything normal @full', async ({ page, browser, loginAs }, info) => {
  test.skip(process.env.E2E_ADMIN !== '1', 'admin flows need the CI-only admin test account (E2E_ADMIN=1)')
  const username = freshUsername('pwr')
  const ctx = await browser.newContext({ baseURL: BASE_URL, ignoreHTTPSErrors: true, viewport: { width: 320, height: 700 }, locale: 'en-US' })
  try {
    const player = await ctx.newPage()
    const reg = await player.request.post(`${BASE_URL}/api/auth/register`, {
      data: { email: `${username}@example.com`, username, password: runPassword(), age: { group: '14plus' }, locale: 'en' },
    })
    expect(reg.status(), await reg.text()).toBe(201)

    // ---- the administrator: email → whose password → temporary password ----
    await loginAs('claude_admin')
    await page.goto('/claude#teachers')
    await page.getByTestId('reset-login').fill(`${username}@example.com`.toUpperCase())
    await page.getByTestId('reset-submit').click()
    const dialog = page.locator('dialog[open]')
    await expect(dialog).toContainText(`Reset ${username}'s password?`)
    await expect(dialog).not.toContainText('example.com')
    const answer = page.waitForResponse('**/api/admin/users/reset-password')
    await dialog.getByTestId('dialog-confirm').click()
    expect((await answer).headers()['cache-control']).toBe('no-store')
    const temp = (await page.getByTestId('temporary-password').innerText()).trim()
    expect(temp).toMatch(/^[a-z2-9]{5}(-[a-z2-9]{5}){2}$/)
    await expect(page.getByTestId('reset-result')).toContainText('72 hours')
    await new AxeAudit(page, info).scan('temporary password')
    // Shown once: gone after a reload, and in no cache of the service worker.
    await page.reload()
    await expect(page.getByTestId('reset-login')).toBeVisible()
    await expect(page.getByTestId('temporary-password')).toHaveCount(0)
    const cached = await page.evaluate(async () => {
      const urls: string[] = []
      for (const k of await caches.keys()) for (const r of await (await caches.open(k)).keys()) urls.push(r.url)
      return urls.filter((u) => u.includes('/api/'))
    })
    expect(cached).toEqual([])

    // ---- the player: logged out, in with the temporary password, own password first ----
    expect((await player.request.get(`${BASE_URL}/api/auth/me`)).status()).toBe(401)
    await player.goto('/login')
    await player.locator('input[autocomplete="username"]').fill(username)
    await player.locator('input[autocomplete="current-password"]').fill(temp)
    await player.locator('form button[type="submit"]').click()
    await expect(player).toHaveURL(/\/change-password$/)
    await player.goto('/learn')
    await expect(player).toHaveURL(/\/change-password$/)
    expect((await player.request.get(`${BASE_URL}/api/curriculum`)).status()).toBe(403)
    await expect(player.locator('main')).toContainText('If you were given a temporary password, type it here.')
    expect(await horizontalOverflow(player)).toBeLessThanOrEqual(0)
    await new AxeAudit(player, info).scan('forced change 320')
    const own = `${runPassword()}-own`
    await player.locator('input[autocomplete="current-password"]').fill(temp)
    for (const f of await player.locator('input[autocomplete="new-password"]').all()) await f.fill(own)
    await player.locator('main form button[type="submit"]').click()
    await expect(player).toHaveURL(/\/learn$/)
    await expect(player.locator('[data-nav="learn"]')).toBeVisible()

    // The new password works and the temporary one does not.
    const login = (password: string) => player.request.post(`${BASE_URL}/api/auth/login`, { data: { login: username, password } })
    expect((await login(temp)).status()).toBe(401)
    expect((await login(own)).status()).toBe(200)
  } finally {
    await ctx.close()
  }
})
