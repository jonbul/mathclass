import { test, expect } from '../../lib/fixtures'

test.describe('PWA', () => {
  test('manifest is valid and linked @full', async ({ page }) => {
    await page.goto('/')
    const href = await page.locator('link[rel=manifest]').getAttribute('href')
    expect(href).toBeTruthy()
    const r = await page.request.get(href!)
    expect(r.ok()).toBe(true)
    expect(r.headers()['content-type']).toContain('manifest+json')
    const m = await r.json()
    expect(m.name).toBeTruthy()
    expect(m.start_url).toBeTruthy()
    expect(['standalone', 'fullscreen', 'minimal-ui']).toContain(m.display)
    expect(m.icons.some((i: any) => /192/.test(i.sizes))).toBe(true)
    expect(m.icons.some((i: any) => /512/.test(i.sizes))).toBe(true)
  })

  test('service worker registers; offline navigation opens the app shell; update toast @full', async ({ page, context, loginAs }) => {
    await loginAs('pwa')
    // install a slightly different (but always the same) worker first, so only the real /sw.js
    // counts as a new version later (a changing body would let navigations install extra versions)
    await context.route('**/sw.js', async (route) => {
      const resp = await route.fetch()
      await route.fulfill({ response: resp, body: (await resp.text()) + "\n// e2e old version\n" })
    })
    await page.goto('/learn')
    await expect(page.getByTestId('planet').first()).toBeVisible() // cycle 34: the planet overview
    const scope = await page.evaluate(async () => {
      const reg = await Promise.race([
        navigator.serviceWorker.ready,
        new Promise<null>((r) => setTimeout(() => r(null), 15000)),
      ])
      return reg ? reg.scope : null
    })
    expect(scope, 'service worker active').toMatch(/\/$/)
    // let it take control of the page
    await page.reload()
    await expect.poll(() => page.evaluate(() => !!navigator.serviceWorker.controller)).toBe(true)

    // cycle 41: a navigation with no connection opens the app itself (the cached app shell), which
    // says it is offline (the offline page is only the fallback when the shell is not cached)
    await context.setOffline(true)
    await page.goto('/learn').catch(() => undefined)
    await expect(page.getByTestId('offline-banner')).toBeVisible()
    await expect(page.getByTestId('offline-banner').getByRole('heading', { level: 2 })).toHaveText('You’re offline')
    await context.setOffline(false)
    await page.reload()
    await expect(page.locator('#main h1')).toBeVisible()

    // a new service worker version (the real one) → "update ready" toast; Reload activates it
    await context.unroute('**/sw.js')
    await page.evaluate(async () => (await navigator.serviceWorker.getRegistration())?.update())
    const toast = page.getByTestId('update-toast')
    await expect(toast).toBeVisible({ timeout: 20_000 })
    await page.getByTestId('update-reload').click()
    await page.waitForLoadState('load')
    await expect(page.locator('#main')).toBeVisible()
    await expect(toast).toHaveCount(0)
  })
})
