import { test, expect } from '../../lib/fixtures'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { settled, startFromLessonIfShown } from '../../lib/nav'
import { BASE_URL, type World } from '../../lib/api'
import { freshUsername, runPassword } from '../../lib/users'
import type { Page } from '@playwright/test'

// Cycle 34 (player suggestion #15): the Learn page's planet overview, a space map. Planets (one per
// world, in order) sit along a dotted flight path on a starry scene, the default for everyone;
// tapping one opens that world's map alone (`/learn/world/<key>`) at its next playable skill, with
// the way back and to the previous / next world. "Planets | Map" is remembered on the account.
// Roles (seed/roles.mjs): `planets_<width>` (worlds 1–3 done, one per viewport since the test opens
// a skill), `planets_switch`, `newplanets`; the new-player tests register their own users.

const CASES = [
  { width: 320, height: 640 },
  { width: 390, height: 844 },
  { width: 1280, height: 800 },
] as const

/**
 * The space map's rules: every planet stop wholly inside the scene and the screen, no planet or
 * label on another, no decoration on a planet, label or the flight path's stops, decorations
 * wholly in view, and the stops in world order down the page along the path.
 */
async function spaceProblems(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const out: string[] = []
    const scene = document.querySelector('[data-testid="planets"]')!.getBoundingClientRect()
    const vw = document.documentElement.clientWidth
    const hit = (a: DOMRect, b: DOMRect) => a.left < b.right - 0.5 && a.right > b.left + 0.5 && a.top < b.bottom - 0.5 && a.bottom > b.top + 0.5
    const inside = (r: DOMRect, c: DOMRect) => r.left >= c.left - 0.5 && r.right <= c.right + 0.5 && r.top >= c.top - 0.5 && r.bottom <= c.bottom + 0.5
    const figs = Array.from(document.querySelectorAll('.planet-figure')).map((e) => e.getBoundingClientRect())
    const labels = Array.from(document.querySelectorAll('.planet-label')).map((e) => e.getBoundingClientRect())
    const things = [...figs.map((r, i) => ({ r, n: `planet ${i + 1}` })), ...labels.map((r, i) => ({ r, n: `label ${i + 1}` }))]
    for (const t of things) {
      if (!inside(t.r, scene)) out.push(`${t.n} cut by the scene's edge`)
      if (t.r.left < -0.5 || t.r.right > vw + 0.5) out.push(`${t.n} outside the screen`)
    }
    for (let i = 0; i < things.length; i++)
      for (let j = i + 1; j < things.length; j++) {
        const same = things[i].n.split(' ')[1] === things[j].n.split(' ')[1]
        if (!same && hit(things[i].r, things[j].r)) out.push(`${things[i].n} overlaps ${things[j].n}`)
      }
    for (const d of Array.from(document.querySelectorAll('[data-testid="space-deco"]'))) {
      const r = d.getBoundingClientRect()
      if (!inside(r, scene)) out.push(`decoration ${d.getAttribute('class')} cut by the scene's edge`)
      for (const t of things) if (hit(r, t.r)) out.push(`decoration on ${t.n}`)
    }
    // path order: centres go down the page in world order, one trail hop between each pair
    for (let i = 1; i < figs.length; i++) if (figs[i].top <= figs[i - 1].top) out.push(`planet ${i + 1} not below planet ${i}`)
    const hops = document.querySelectorAll('[data-testid="trail-seg"]').length
    if (hops !== figs.length - 1) out.push(`${hops} trail hops for ${figs.length} planets`)
    return out
  })
}

/** The skip-exam card's button is on screen and not under the phone's bottom tab bar. */
async function examButtonShown(page: Page): Promise<boolean> {
  return page.evaluate(() => {
    const b = document.querySelector('section.world .exam-btn')?.getBoundingClientRect()
    const bar = document.querySelector('.header .nav')?.getBoundingClientRect()
    const bottom = bar && bar.top > innerHeight / 2 ? bar.top : innerHeight
    return !!b && b.top >= 0 && b.bottom <= bottom
  })
}

async function registerFresh(page: Page, tag: string): Promise<World[]> {
  const username = freshUsername(tag)
  const reg = await page.request.post(`${BASE_URL}/api/auth/register`, { data: { email: `${username}@example.com`, username, password: runPassword(), age: { group: '14plus' }, locale: 'en' } })
  expect(reg.status(), await reg.text()).toBe(201)
  const cur = (await (await page.request.get(`${BASE_URL}/api/curriculum`)).json()) as { worlds: World[] }
  return [...cur.worlds].sort((a, b) => a.order - b.order)
}

for (const c of CASES) {
  test(`planets: space map → planet → world map → play its next skill → back, at ${c.width}px @full`, async ({ page, loginAs, apiAs }, info) => {
    await page.setViewportSize({ width: c.width, height: c.height })
    const role = `planets_${c.width}`
    await loginAs(role)
    const api = await apiAs(role)
    const cur = (await api.get('/curriculum')) as { worlds: World[] }
    const worlds = [...cur.worlds].sort((a, b) => a.order - b.order)
    const axe = new AxeAudit(page, info)
    if (c.width === 390) await page.emulateMedia({ colorScheme: 'dark' })

    // ---- the space map: one planet per world, in order, along the flight path ----
    await page.goto('/learn')
    const planets = page.getByTestId('planet')
    await expect(planets).toHaveCount(worlds.length)
    // on load the page goes to the rocket (world 4), also once the daily card and the other cards
    // above the map have loaded and pushed it down (checked before axe, which scrolls to the top)
    await expect(page.getByTestId('daily-card').or(page.getByTestId('planets')).first()).toBeVisible()
    await expect(page.locator('li.planet').nth(3).getByTestId('planet-continue')).toBeInViewport()
    await expect(page.getByTestId('view-planets')).toHaveAttribute('aria-pressed', 'true')
    await expect(page.locator('a.node')).toHaveCount(0)
    await settled(page)
    expect(await planets.evaluateAll((as) => as.map((a) => a.getAttribute('href')))).toEqual(worlds.map((w) => `/learn/world/${w.key}`))
    expect(await spaceProblems(page)).toEqual([])
    expect(await horizontalOverflow(page), `no sideways scroll at ${c.width}px`).toBeLessThanOrEqual(0)
    // tap targets
    for (const b of await planets.evaluateAll((as) => as.map((a) => a.getBoundingClientRect().toJSON()))) {
      expect(b.width).toBeGreaterThanOrEqual(44)
      expect(b.height).toBeGreaterThanOrEqual(44)
    }
    await axe.scan(`space map ${c.width}`)

    const items = page.locator('li.planet')
    for (let i = 0; i < 3; i++) {
      await expect(items.nth(i)).toHaveAttribute('data-state', 'completed')
      await expect(items.nth(i).getByTestId('planet-medal')).toBeVisible()
    }
    // the rocket on world 4, scrolled into view on load
    const current = items.nth(3)
    await expect(current).toHaveAttribute('data-state', 'current')
    await expect(current.getByTestId('planet-rocket')).toBeAttached()
    const w4 = worlds[3]
    await expect(planets.nth(3)).toHaveAttribute('aria-label', new RegExp(`^World 4, ${w4.title.en.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}, 0 of ${w4.skills.length * 3} stars, current world`))
    await expect(items.nth(4)).toHaveAttribute('data-state', 'locked')
    await expect(items.nth(4).getByTestId('planet-lock')).toBeVisible()
    await expect(planets.nth(4)).toHaveAttribute('href', `/learn/world/${worlds[4].key}`)

    // ---- tap the current planet: that world's map alone, focus on its next skill ----
    await planets.nth(3).click()
    await expect(page).toHaveURL(new RegExp(`/learn/world/${w4.key}$`))
    await expect(page.locator('section.world')).toHaveCount(1)
    await expect(page.locator('section.world h2')).toHaveText(w4.title.en)
    const next = page.locator('a.node.next')
    await expect(next).toBeFocused()
    await expect(next).toBeInViewport()
    await expect(page.getByTestId('world-back')).toBeVisible()
    expect(await horizontalOverflow(page)).toBeLessThanOrEqual(0)
    await axe.scan(`world map ${c.width}`)

    // ---- previous / next world: the locked world 5 opens in its locked state, never a dead tap ----
    await page.getByTestId('world-next').click()
    await expect(page).toHaveURL(new RegExp(`/learn/world/${worlds[4].key}$`))
    await expect(page.locator('section.world')).toHaveClass(/locked/)
    await expect(page.locator('section.world button.node-locked').first()).toBeVisible()
    await page.getByTestId('world-prev').click()
    await expect(page).toHaveURL(new RegExp(`/learn/world/${w4.key}$`))

    // ---- play its next skill, then back: "All worlds" focuses world 4's planet ----
    const id = await page.locator('a.node.next').getAttribute('data-skill-id')
    await page.locator('a.node.next').click()
    await expect(page).toHaveURL(new RegExp(`/lesson/${id}$`)) // a node opens the lesson first
    await page.getByTestId('lesson-practise-top').click()
    await expect(page).toHaveURL(new RegExp(`/practice/${id}$`))
    await startFromLessonIfShown(page)
    await expect(page.locator('.qcard')).toBeVisible()
    await page.goto(`/learn/world/${w4.key}`)
    await expect(page.locator('a.node.next')).toBeFocused() // a deep link focuses the skill too
    await page.getByTestId('world-back').click()
    await expect(page).toHaveURL(/\/learn$/)
    await expect(planets.nth(3)).toBeFocused()
    await expect(planets.nth(3)).toBeInViewport()
    await axe.assertClean()
  })
}

test('planets: a new player gets the space map, the rocket on world 1, and its exam card in view at 360x760 @full', async ({ page }, info) => {
  await page.setViewportSize({ width: 360, height: 760 })
  const worlds = await registerFresh(page, 'pnew')
  await page.goto('/learn')
  await expect(page.getByTestId('planets')).toBeVisible()
  const first = page.locator(`li.planet[data-world-key="${worlds[0].key}"]`)
  await expect(first).toHaveAttribute('data-state', 'current')
  await expect(first.getByTestId('planet-rocket')).toBeAttached()
  await expect(first.getByTestId('planet-exam-hint')).toBeVisible()
  expect(await spaceProblems(page)).toEqual([])

  // the owner's bug: world 1's map must show the skip-exam card, not scroll it away
  await first.getByTestId('planet').click()
  await expect(page).toHaveURL(new RegExp(`/learn/world/${worlds[0].key}$`))
  await expect.poll(() => examButtonShown(page), 'the exam button shows above the tab bar').toBe(true)
  await expect(page.locator(`a.node[data-skill-id="${worlds[0].skills[0].id}"]`)).toBeFocused()
  // a deep link (fresh load) does the same
  await page.goto(`/learn/world/${worlds[0].key}`)
  await expect.poll(() => examButtonShown(page), 'the exam button shows above the tab bar').toBe(true)
  await expect(page.locator(`a.node[data-skill-id="${worlds[0].skills[0].id}"]`)).toBeFocused()
  const axe = new AxeAudit(page, info)
  await axe.scan('world 1 map 360x760')
  await axe.assertClean()
})

test('planets: a skill far down its map is scrolled to, and the exam stays reachable as a chip @full', async ({ page, loginAs, apiAs }) => {
  await page.setViewportSize({ width: 360, height: 760 })
  await loginAs('planets_switch')
  const api = await apiAs('planets_switch')
  const cur = (await api.get('/curriculum')) as { worlds: (World & { exam?: { available: boolean } })[] }
  // world 4 is open with its exam available; its first skill is near the top: the card shows
  const w4 = [...cur.worlds].sort((a, b) => a.order - b.order)[3]
  await page.goto(`/learn/world/${w4.key}`)
  await expect.poll(() => examButtonShown(page), 'the exam button shows above the tab bar').toBe(true)
  await expect(page.locator('a.node.next')).toBeFocused()
  // scrolled away from the card: the chip appears and leads to the exam
  await page.locator('section.world .exam-card').evaluate((e) => window.scrollTo(0, e.getBoundingClientRect().bottom + window.scrollY + 40))
  const chip = page.getByTestId('world-exam-chip')
  await expect(chip).toBeVisible()
  await expect(chip).toHaveAttribute('href', `/exam/${w4.key}`)
})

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

  // reduced motion: no orbiting moon, and the rocket is still there but does not move
  await expect(page.getByTestId('planet-orbit')).toHaveCount(1)
  await page.emulateMedia({ reducedMotion: 'reduce' })
  await page.reload()
  await expect(page.getByTestId('planet').first()).toBeVisible()
  await expect(page.getByTestId('planet-orbit')).toHaveCount(0)
  await expect(page.getByTestId('planet-rocket')).toHaveCount(1)
  expect(await page.getByTestId('planet-rocket').evaluate((e) => getComputedStyle(e).animationName)).toBe('none')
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
  // back on the overview: the notice is gone, focus is on that world's planet
  await page.getByTestId('world-back').click()
  await expect(page.getByTestId('planets')).toBeVisible()
  await expect(notice).toHaveCount(0)
  await expect(page.locator(`li.planet[data-world-key="${target!.key}"] [data-testid="planet"]`)).toBeFocused()
})
