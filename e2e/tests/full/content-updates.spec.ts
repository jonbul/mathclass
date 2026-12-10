import { test, expect } from '../../lib/fixtures'

// Cycle 24: "New in MathClass". An account older than the world 12 release (role `newcontent`,
// backdated by the seed) gets a one-time notice on /learn, announced politely, with "Take me there"
// (scrolls to and focuses the new world), and "New" badges on the world header and its new skill
// nodes until they are opened.
const UPDATE_ID = '2026-12-world-12'
/** Cycle 26: five skills appended to worlds 2, 3, 5, 7 and 8 (one `kind: "skills"` entry). */
const SKILLS_ID = '2026-12-extra-skills'
/** Cycle 27: world 13 (coordinate geometry & vectors), the newest entry. */
const WORLD13_ID = '2026-12-world-13'

test('content update: one-time notice, "Take me there", New badges until opened @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newcontent')
  const api = await apiAs('newcontent')
  // the newer cycle 26 and cycle 27 notices would be shown first (newest first): this test is
  // about world 12
  await api.post('/content-updates/seen', { ids: [WORLD13_ID, SKILLS_ID] })
  const unseen: any[] = await api.get('/content-updates/unseen')
  const entry = unseen.find((u) => u.id === UPDATE_ID)
  expect(entry, 'the backdated account has the world 12 notice').toBeTruthy()
  const cur = await api.get('/curriculum')
  const w12 = cur.worlds.find((w: any) => w.key === 'statistics')
  expect(w12).toBeTruthy()
  // is_new lasts 30 days after the release (a long-lived QA database may be past it; CI never is)
  const badges: boolean = w12.is_new
  if (!badges) test.info().annotations.push({ type: 'note', description: 'world 12 is no longer new on this server (30-day window): badges not checked' })

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toBeVisible()
  await expect(notice).toHaveAttribute('data-id', UPDATE_ID)
  await expect(notice.locator('h2')).toHaveText(entry.title.en)
  await expect(page.getByTestId('suggestion-notice')).toHaveCount(0) // never two notices
  await expect(page.getByTestId('live-announcer')).toContainText(entry.title.en)

  const section = page.locator('section.world[data-scene="fairground"]')
  await expect(section).toHaveClass(/theme-magenta/)
  if (badges) {
    await expect(section.getByTestId('new-world')).toHaveText('New')
    await expect(section.getByTestId('new-skill')).toHaveCount(w12.skills.filter((s: any) => s.is_new).length)
    await expect(section.locator(`.node[data-skill-id="${w12.skills[0].id}"]`)).toHaveAttribute('aria-label', /New skill:/)
  }

  await notice.getByTestId('content-update-go').click()
  await expect(notice).toHaveCount(0)
  const heading = page.locator(`#world-${w12.id}`)
  await expect(heading).toBeFocused()
  await expect(heading).toBeInViewport()

  // seen on the server: not shown again, also after a reload
  await expect.poll(async () => ((await api.get('/content-updates/unseen')) as any[]).some((u) => u.id === UPDATE_ID)).toBe(false)
  await page.reload()
  await expect(page.locator('a.node').first()).toBeVisible()
  await expect(notice).toHaveCount(0)

  if (badges) {
    // "Take me there" opened the world: its badge is gone; the skills stay new until opened
    await expect(section.getByTestId('new-world')).toHaveCount(0)
    const first = w12.skills[0]
    const firstTag = page.locator(`.node-wrap:has(.node[data-skill-id="${first.id}"]) [data-testid="new-skill"]`)
    await expect(firstTag).toBeVisible()
    await page.goto(`/lesson/${first.id}`)
    await expect(page.locator('#main h1')).toBeVisible()
    await page.goto('/learn')
    await expect(page.locator('a.node').first()).toBeVisible()
    await expect(firstTag).toHaveCount(0)
    await expect(section.getByTestId('new-skill')).toHaveCount(w12.skills.filter((s: any) => s.is_new).length - 1)
  }
})

// Cycle 26: a `kind: "skills"` update spanning several worlds. "Take me there" focuses the node of
// the first new skill (in curriculum order), and the five new skill nodes carry "New" badges.
test('content update (skills): notice, "Take me there" focuses the first new skill node @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newskills')
  const api = await apiAs('newskills')
  // the newer world 13 notice (cycle 27) would be shown first: this test is about the skills one
  await api.post('/content-updates/seen', { ids: [WORLD13_ID] })
  const unseen: any[] = await api.get('/content-updates/unseen')
  const entry = unseen.find((u) => u.id === SKILLS_ID)
  expect(entry, 'the backdated account has the extra-skills notice').toBeTruthy()
  expect(entry.kind).toBe('skills')
  const cur = await api.get('/curriculum')
  const skills = cur.worlds.flatMap((w: any) => w.skills)
  const first = skills.find((s: any) => s.key === entry.skill_keys[0])
  expect(first, 'the first new skill is on the map').toBeTruthy()
  const newOnes = skills.filter((s: any) => entry.skill_keys.includes(s.key) && s.is_new)

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toBeVisible()
  await expect(notice).toHaveAttribute('data-id', SKILLS_ID) // the newest update first
  await expect(notice.locator('h2')).toHaveText(entry.title.en)
  for (const s of newOnes) await expect(page.locator(`.node-wrap:has(.node[data-skill-id="${s.id}"]) [data-testid="new-skill"]`)).toBeVisible()

  await notice.getByTestId('content-update-go').click()
  await expect(notice).toHaveCount(0)
  const node = page.locator(`.node[data-skill-id="${first.id}"]`)
  await expect(node).toBeFocused()
  await expect(node).toBeInViewport()
  await expect.poll(async () => ((await api.get('/content-updates/unseen')) as any[]).some((u) => u.id === SKILLS_ID)).toBe(false)
})

// Cycle 27: world 13 is the newest entry. An account older than every release gets all three
// unseen updates newest first, and the notice shows world 13 first; "Take me there" focuses the
// harbour world. One notice covers all three, so none is left after a reload.
test('content update (world 13): newest first, notice, "Take me there" opens the harbour @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newworld13')
  const api = await apiAs('newworld13')
  const unseen: any[] = await api.get('/content-updates/unseen')
  const ids = unseen.map((u) => u.id).filter((id) => [WORLD13_ID, SKILLS_ID, UPDATE_ID].includes(id))
  expect(ids).toEqual([WORLD13_ID, SKILLS_ID, UPDATE_ID])
  const entry = unseen.find((u) => u.id === WORLD13_ID)
  expect(entry.kind).toBe('world')
  expect(entry.world_key).toBe('coordinates')
  const cur = await api.get('/curriculum')
  const w13 = cur.worlds.find((w: any) => w.key === 'coordinates')
  expect(w13, 'world 13 is on the map').toBeTruthy()

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toBeVisible()
  await expect(notice).toHaveAttribute('data-id', WORLD13_ID)
  await expect(notice.locator('h2')).toHaveText(entry.title.en)
  await expect(page.getByTestId('live-announcer')).toContainText(entry.title.en)
  const section = page.locator('section.world[data-scene="harbour"]')
  await expect(section).toHaveClass(/theme-navy/)
  if (w13.is_new) await expect(section.getByTestId('new-world')).toHaveText('New')

  await expect(notice.getByTestId('content-update-more')).toBeVisible()
  await notice.getByTestId('content-update-go').click()
  const heading = page.locator(`#world-${w13.id}`)
  await expect(heading).toBeFocused()
  await expect(heading).toBeInViewport()
  // one notice covers every unseen update ("…and 2 more new things"): all are marked seen together
  await expect.poll(async () => ((await api.get('/content-updates/unseen')) as any[]).filter((u) => [WORLD13_ID, SKILLS_ID, UPDATE_ID].includes(u.id)).length).toBe(0)
  await page.reload()
  await expect(page.locator('#main h1').first()).toBeVisible()
  await expect(notice).toHaveCount(0)
})
