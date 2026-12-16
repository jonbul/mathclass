import { test, expect } from '../../lib/fixtures'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { settled, startFromLessonIfShown } from '../../lib/nav'
import type { World } from '../../lib/api'
import type { Page } from '@playwright/test'

// Cycle 34 (player suggestion #15): the Learn page's planet overview. A player with ≥3 worlds
// reached gets one planet per world (automatic view); tapping a planet opens that world's map alone
// (`/learn/world/<key>`) at its next playable skill, with the way back and to the previous / next
// world. "Planets | Map" is remembered on the account. Roles (seed/roles.mjs): `planets_<width>`
// (worlds 1–3 done, one per viewport since the test opens a skill), `planets_switch`, `newplanets`.

const CASES = [
  { width: 320, height: 640, cols: [2] },
  { width: 390, height: 844, cols: [2] },
  { width: 1280, height: 800, cols: [4, 5, 6] },
] as const

/** Distinct planet columns on screen (left edges of the grid items in the first row). */
async function columns(page: Page): Promise<number> {
  return page.locator('li.planet').evaluateAll((els) => {
    const rs = els.map((e) => e.getBoundingClientRect())
    const top = Math.min(...rs.map((r) => Math.round(r.top)))
    return rs.filter((r) => Math.abs(Math.round(r.top) - top) < 4).length
  })
}

/** Every planet card is wholly inside the screen and nothing scrolls sideways. */
async function expectFits(page: Page, width: number, what: string) {
  expect(await horizontalOverflow(page), `${what}: no sideways scroll at ${width}px`).toBeLessThanOrEqual(0)
  const out = await page.locator('.planet-link, .view-switch, .world-nav, .world-steps').evaluateAll((els, w) =>
    els
      .map((e) => ({ c: (e as HTMLElement).className, r: e.getBoundingClientRect(), sw: e.scrollWidth, cw: e.clientWidth }))
      .filter((x) => x.r.left < -0.5 || x.r.right > w + 0.5 || x.sw > x.cw + 1)
      .map((x) => `${x.c} ${Math.round(x.r.left)}..${Math.round(x.r.right)} (scroll ${x.sw} > ${x.cw})`),
  width)
  expect(out, `${what}: nothing clipped at ${width}px`).toEqual([])
}

for (const c of CASES) {
  test(`planets: overview → planet → world map → play its next skill → back, at ${c.width}px @full`, async ({ page, loginAs, apiAs }, info) => {
    await page.setViewportSize({ width: c.width, height: c.height })
    const role = `planets_${c.width}`
    await loginAs(role)
    const api = await apiAs(role)
    const cur = (await api.get('/curriculum')) as { worlds: World[] }
    const worlds = [...cur.worlds].sort((a, b) => a.order - b.order)
    const axe = new AxeAudit(page, info)
    if (c.width === 390) await page.emulateMedia({ colorScheme: 'dark' })

    // ---- the overview: automatic for 3 worlds reached, one planet per world, in order ----
    await page.goto('/learn')
    const planets = page.getByTestId('planet')
    await expect(planets).toHaveCount(worlds.length)
    await expect(page.getByTestId('view-planets')).toHaveAttribute('aria-pressed', 'true')
    await expect(page.locator('a.node')).toHaveCount(0)
    await settled(page)
    expect(c.cols as readonly number[]).toContain(await columns(page))
    await expectFits(page, c.width, 'overview')
    await axe.scan(`overview ${c.width}`)

    const items = page.locator('li.planet')
    for (let i = 0; i < 3; i++) {
      await expect(items.nth(i)).toHaveAttribute('data-state', 'completed')
      await expect(items.nth(i).getByTestId('planet-medal')).toBeVisible()
    }
    const current = items.nth(3)
    await expect(current).toHaveAttribute('data-state', 'current')
    await expect(current.getByTestId('planet-continue')).toHaveText('Continue')
    const w4 = worlds[3]
    await expect(planets.nth(3)).toHaveAttribute('aria-label', new RegExp(`^World 4, ${w4.title.en.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}, 0 of ${w4.skills.length * 3} stars, current world`))
    await expect(items.nth(4)).toHaveAttribute('data-state', 'locked')
    await expect(items.nth(4).getByTestId('planet-lock')).toBeVisible()
    await expect(planets.nth(4)).toHaveAttribute('href', `/learn/world/${worlds[4].key}`)

    // ---- tap the current planet: that world's map alone, at its next skill ----
    await planets.nth(3).click()
    await expect(page).toHaveURL(new RegExp(`/learn/world/${w4.key}$`))
    await expect(page.locator('section.world')).toHaveCount(1)
    await expect(page.locator('section.world h2')).toHaveText(w4.title.en)
    const next = page.locator('a.node.next')
    await expect(next).toBeVisible()
    await expect(next).toBeInViewport()
    await expect(next).toBeFocused()
    await expect(page.getByTestId('world-back')).toBeVisible()
    await expectFits(page, c.width, 'world map')
    await axe.scan(`world map ${c.width}`)

    // ---- previous / next world: the locked world 5 opens in its locked state, never a dead tap ----
    await page.getByTestId('world-next').click()
    await expect(page).toHaveURL(new RegExp(`/learn/world/${worlds[4].key}$`))
    await expect(page.locator('section.world')).toHaveClass(/locked/)
    await expect(page.locator('section.world button.node-locked').first()).toBeVisible()
    await page.getByTestId('world-prev').click()
    await expect(page).toHaveURL(new RegExp(`/learn/world/${w4.key}$`))

    // ---- play its next skill, then back to the world map and on to the overview ----
    const id = await page.locator('a.node.next').getAttribute('data-skill-id')
    await page.locator('a.node.next').click()
    await expect(page).toHaveURL(new RegExp(`/(practice|lesson)/${id}$`))
    await startFromLessonIfShown(page)
    await expect(page.locator('.qcard')).toBeVisible()
    await page.goto(`/learn/world/${w4.key}`)
    await expect(page.locator('section.world')).toHaveCount(1)
    await page.getByTestId('world-back').click()
    await expect(page).toHaveURL(/\/learn$/)
    await expect(planets).toHaveCount(worlds.length)
    await axe.assertClean()
  })
}

test('planets: "Map" is remembered after a reload, and "Planets" too @full', async ({ page, loginAs, apiAs }, info) => {
  await page.setViewportSize({ width: 390, height: 844 })
  await loginAs('planets_switch')
  const api = await apiAs('planets_switch')
  const axe = new AxeAudit(page, info)
  await page.goto('/learn')
  await expect(page.getByTestId('planets')).toBeVisible()

  await page.getByTestId('view-map').click()
  await expect(page.getByTestId('view-map')).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('section.world').first()).toBeVisible()
  await expect(page.getByTestId('planets')).toHaveCount(0)
  await expect.poll(async () => (await api.get('/auth/me')).user.learn_view).toBe('map')
  await page.reload()
  await expect(page.locator('a.node').first()).toBeVisible()
  await expect(page.getByTestId('planets')).toHaveCount(0)
  await expect(page.getByTestId('view-map')).toHaveAttribute('aria-pressed', 'true')
  await settled(page)
  expect(await horizontalOverflow(page)).toBeLessThanOrEqual(0)
  await axe.scan('full map 390')

  await page.getByTestId('view-planets').click()
  await expect(page.getByTestId('planets')).toBeVisible()
  await expect.poll(async () => (await api.get('/auth/me')).user.learn_view).toBe('planets')
  await page.reload()
  await expect(page.getByTestId('planet').first()).toBeVisible()
  await expect(page.locator('section.world')).toHaveCount(0)

  // reduced motion: no orbiting moon on the current planet (it is there otherwise)
  await expect(page.getByTestId('planet-orbit')).toHaveCount(1)
  await page.emulateMedia({ reducedMotion: 'reduce' })
  await page.reload()
  await expect(page.getByTestId('planet').first()).toBeVisible()
  await expect(page.getByTestId('planet-orbit')).toHaveCount(0)
  await axe.assertClean()
})

test('planets: content update "Take me there" opens the new world\'s own map @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newplanets')
  const api = await apiAs('newplanets')
  const unseen: any[] = await api.get('/content-updates/unseen')
  expect(unseen.length, 'the backdated account has unseen content updates').toBeGreaterThan(0)
  const cur = (await api.get('/curriculum')) as { worlds: (World & { is_new?: boolean })[] }
  const first = unseen[0]
  const target = cur.worlds.find((w) => w.key === first.world_key) ?? cur.worlds.find((w) => w.skills.some((s) => (first.skill_keys ?? []).includes(s.key)))
  expect(target, 'the newest update points at a world on the map').toBeTruthy()

  await page.goto('/learn')
  await expect(page.getByTestId('planets')).toBeVisible()
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toBeVisible()
  await expect(notice).toHaveAttribute('data-id', first.id)
  if (target!.is_new) await expect(page.locator(`li.planet[data-world-key="${target!.key}"]`).getByTestId('planet-new')).toBeVisible()

  await notice.getByTestId('content-update-go').click()
  await expect(page).toHaveURL(new RegExp(`/learn/world/${target!.key}(\\?|$)`))
  await expect(page.locator('section.world')).toHaveCount(1)
  await expect(page.locator(`#world-${target!.id}`)).toBeAttached()
  await expect(page.locator('.node:focus')).toBeInViewport()
  await expect.poll(async () => ((await api.get('/content-updates/unseen')) as any[]).some((u) => u.id === first.id)).toBe(false)
  // back on the overview, the notice is gone and the world is no longer new
  await page.getByTestId('world-back').click()
  await expect(page.getByTestId('planets')).toBeVisible()
  await expect(notice).toHaveCount(0)
  await expect(page.locator(`li.planet[data-world-key="${target!.key}"]`).getByTestId('planet-new')).toHaveCount(target!.skills.some((s: any) => s.is_new) ? 1 : 0)
})
