import { test, expect } from '../../lib/fixtures'
import { useLearnView } from '../../lib/nav'

// Cycle 24: "New in MathClass". An account older than the world 12 release (role `newcontent`,
// backdated by the seed) gets a one-time notice on /learn, announced politely, with "Take me there"
// (scrolls to and focuses the new world), and "New" badges on the world header and its new skill
// nodes until they are opened.
// Cycle 34: these old accounts have ≥3 worlds reached, so /learn would open the planet overview;
// the tests here are about the long map and pick it first ("Take me there" from the planets is in
// planets.spec.ts).
const UPDATE_ID = '2026-12-world-12'
/** Cycle 26: five skills appended to worlds 2, 3, 5, 7 and 8 (one `kind: "skills"` entry). */
const SKILLS_ID = '2026-12-extra-skills'
/** Cycle 27: world 13 (coordinate geometry & vectors). */
const WORLD13_ID = '2026-12-world-13'
/** Cycle 28: world 14 (exponentials, logarithms & series). */
const WORLD14_ID = '2026-12-world-14'
/** Cycle 29: world 15 (advanced calculus). */
const WORLD15_ID = '2026-12-world-15'
/** Cycle 30: world 16 (logic, sets & matrices). */
const WORLD16_ID = '2026-12-world-16'
/** Cycle 37: the triangle_angle_sum skill in world 8 (a `skills` entry). */
const TRIANGLE_ID = '2026-12-triangle-angles'
/** Cycle 45: six everyday word problem skills (a `skills` entry over six worlds). */
const STORIES_ID = '2026-12-word-problems'
/** Cycle 46: world 17 (algebra III). */
const WORLD17_ID = '2026-12-world-17'
/** Cycle 48: world 18 (the study of functions). */
const WORLD18_ID = '2026-12-world-18'
/** Cycle 49: linear programming (three skills at the end of world 17), the newest entry. */
const LINPROG_ID = '2026-12-linear-programming'

test('content update: one-time notice, "Take me there", New badges until opened @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newcontent')
  const api = await apiAs('newcontent')
  await useLearnView(api, 'map')
  // the newer cycle 26–30 notices would be shown first (newest first): this test is about world 12
  await api.post('/content-updates/seen', { ids: [LINPROG_ID, WORLD18_ID, WORLD17_ID, STORIES_ID, TRIANGLE_ID, WORLD16_ID, WORLD15_ID, WORLD14_ID, WORLD13_ID, SKILLS_ID] })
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
  await useLearnView(api, 'map')
  // the newer world 13–16 notices (cycles 27–30) would be shown first: this test is about the
  // skills one
  await api.post('/content-updates/seen', { ids: [LINPROG_ID, WORLD18_ID, WORLD17_ID, STORIES_ID, TRIANGLE_ID, WORLD16_ID, WORLD15_ID, WORLD14_ID, WORLD13_ID] })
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

// Cycle 27: world 13. An account older than every release that has already seen the newer world 14
// and 15 notices (cycles 28, 29) gets the three older unseen updates newest first, and the notice shows world 13
// first; "Take me there" focuses the harbour world. One notice covers all three, so none is left
// after a reload.
test('content update (world 13): newest first, notice, "Take me there" opens the harbour @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newworld13')
  const api = await apiAs('newworld13')
  await useLearnView(api, 'map')
  // the newer world 14, 15 and 16 notices would be shown first: this test is about world 13
  await api.post('/content-updates/seen', { ids: [LINPROG_ID, WORLD18_ID, WORLD17_ID, STORIES_ID, TRIANGLE_ID, WORLD16_ID, WORLD15_ID, WORLD14_ID] })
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

// Cycle 28: world 14. An account older than every release that has already seen the newer world
// 15 notice (cycle 29) gets the four older unseen updates newest first, and the notice shows world
// 14 first ("…and 3 more new things"); "Take me there" focuses the mountain observatory world and
// marks all four seen, so none is left after a reload.
test('content update (world 14): newest first, one notice for the rest, "Take me there" opens the summit @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newworld14')
  const api = await apiAs('newworld14')
  await useLearnView(api, 'map')
  // the newer world 15 and 16 notices would be shown first: this test is about world 14
  await api.post('/content-updates/seen', { ids: [LINPROG_ID, WORLD18_ID, WORLD17_ID, STORIES_ID, TRIANGLE_ID, WORLD16_ID, WORLD15_ID] })
  const ALL = [WORLD14_ID, WORLD13_ID, SKILLS_ID, UPDATE_ID]
  const unseen: any[] = await api.get('/content-updates/unseen')
  const ids = unseen.map((u) => u.id).filter((id) => ALL.includes(id))
  expect(ids).toEqual(ALL)
  const entry = unseen.find((u) => u.id === WORLD14_ID)
  expect(entry.kind).toBe('world')
  expect(entry.world_key).toBe('exp_log')
  const cur = await api.get('/curriculum')
  const w14 = cur.worlds.find((w: any) => w.key === 'exp_log')
  expect(w14, 'world 14 is on the map').toBeTruthy()

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toBeVisible()
  await expect(notice).toHaveAttribute('data-id', WORLD14_ID)
  await expect(notice.locator('h2')).toHaveText(entry.title.en)
  await expect(page.getByTestId('live-announcer')).toContainText(entry.title.en)
  await expect(page.getByTestId('suggestion-notice')).toHaveCount(0) // never two notices
  const section = page.locator('section.world[data-scene="summit"]')
  await expect(section).toHaveClass(/theme-copper/)
  if (w14.is_new) await expect(section.getByTestId('new-world')).toHaveText('New')

  await expect(notice.getByTestId('content-update-more')).toBeVisible()
  await notice.getByTestId('content-update-go').click()
  await expect(notice).toHaveCount(0)
  const heading = page.locator(`#world-${w14.id}`)
  await expect(heading).toBeFocused()
  await expect(heading).toBeInViewport()
  // one notice covers every unseen update: all four are marked seen together
  await expect.poll(async () => ((await api.get('/content-updates/unseen')) as any[]).filter((u) => ALL.includes(u.id)).length).toBe(0)
  await page.reload()
  await expect(page.locator('#main h1').first()).toBeVisible()
  await expect(notice).toHaveCount(0)
})

// Cycle 29: world 15. An account older than every release that has already seen the newer world
// 16 notice (cycle 30) gets the five older unseen updates newest first, and the notice shows world
// 15 first ("…and 4 more new things"); "Take me there" focuses the river delta world and marks all
// five seen, so none is left after a reload.
test('content update (world 15): newest first, one notice for the rest, "Take me there" opens the delta @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newworld15')
  const api = await apiAs('newworld15')
  await useLearnView(api, 'map')
  // the newer world 16 notice would be shown first: this test is about world 15
  await api.post('/content-updates/seen', { ids: [LINPROG_ID, WORLD18_ID, WORLD17_ID, STORIES_ID, TRIANGLE_ID, WORLD16_ID] })
  const ALL = [WORLD15_ID, WORLD14_ID, WORLD13_ID, SKILLS_ID, UPDATE_ID]
  const unseen: any[] = await api.get('/content-updates/unseen')
  const ids = unseen.map((u) => u.id).filter((id) => ALL.includes(id))
  expect(ids).toEqual(ALL)
  const entry = unseen.find((u) => u.id === WORLD15_ID)
  expect(entry.kind).toBe('world')
  expect(entry.world_key).toBe('adv_calculus')
  const cur = await api.get('/curriculum')
  const w15 = cur.worlds.find((w: any) => w.key === 'adv_calculus')
  expect(w15, 'world 15 is on the map').toBeTruthy()

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toBeVisible()
  await expect(notice).toHaveAttribute('data-id', WORLD15_ID)
  await expect(notice.locator('h2')).toHaveText(entry.title.en)
  await expect(page.getByTestId('live-announcer')).toContainText(entry.title.en)
  await expect(page.getByTestId('suggestion-notice')).toHaveCount(0) // never two notices
  const section = page.locator('section.world[data-scene="delta"]')
  await expect(section).toHaveClass(/theme-olive/)
  if (w15.is_new) await expect(section.getByTestId('new-world')).toHaveText('New')

  await expect(notice.getByTestId('content-update-more')).toBeVisible()
  await notice.getByTestId('content-update-go').click()
  await expect(notice).toHaveCount(0)
  const heading = page.locator(`#world-${w15.id}`)
  await expect(heading).toBeFocused()
  await expect(heading).toBeInViewport()
  // one notice covers every unseen update: all five are marked seen together
  await expect.poll(async () => ((await api.get('/content-updates/unseen')) as any[]).filter((u) => ALL.includes(u.id)).length).toBe(0)
  await page.reload()
  await expect(page.locator('#main h1').first()).toBeVisible()
  await expect(notice).toHaveCount(0)
})

// Cycle 30: world 16 is the newest entry. An account older than every release gets all six unseen
// updates newest first, and the notice shows world 16 first ("…and 5 more new things"); "Take me
// there" focuses the castle of logic and marks all six seen, so none is left after a reload.
test('content update (world 16): newest first, one notice for all, "Take me there" opens the castle @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newworld16')
  const api = await apiAs('newworld16')
  await useLearnView(api, 'map')
  // the newer triangle notice (cycle 37) would be shown first: this test is about world 16
  await api.post('/content-updates/seen', { ids: [LINPROG_ID, WORLD18_ID, WORLD17_ID, STORIES_ID, TRIANGLE_ID] })
  const ALL = [WORLD16_ID, WORLD15_ID, WORLD14_ID, WORLD13_ID, SKILLS_ID, UPDATE_ID]
  const unseen: any[] = await api.get('/content-updates/unseen')
  const ids = unseen.map((u) => u.id).filter((id) => ALL.includes(id))
  expect(ids).toEqual(ALL)
  const entry = unseen.find((u) => u.id === WORLD16_ID)
  expect(entry.kind).toBe('world')
  expect(entry.world_key).toBe('logic_matrices')
  expect(entry.skill_keys).toEqual(['sets_venn', 'logic_truth_tables', 'matrix_operations', 'matrix_multiplication', 'determinants_systems'])
  const cur = await api.get('/curriculum')
  const w16 = cur.worlds.find((w: any) => w.key === 'logic_matrices')
  expect(w16, 'world 16 is on the map').toBeTruthy()

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toBeVisible()
  await expect(notice).toHaveAttribute('data-id', WORLD16_ID)
  await expect(notice.locator('h2')).toHaveText(entry.title.en)
  await expect(page.getByTestId('live-announcer')).toContainText(entry.title.en)
  await expect(page.getByTestId('suggestion-notice')).toHaveCount(0) // never two notices
  const section = page.locator('section.world[data-scene="castle"]')
  await expect(section).toHaveClass(/theme-slate/)
  if (w16.is_new) await expect(section.getByTestId('new-world')).toHaveText('New')

  await expect(notice.getByTestId('content-update-more')).toBeVisible()
  await notice.getByTestId('content-update-go').click()
  await expect(notice).toHaveCount(0)
  const heading = page.locator(`#world-${w16.id}`)
  await expect(heading).toBeFocused()
  await expect(heading).toBeInViewport()
  // one notice covers every unseen update: all six are marked seen together
  await expect.poll(async () => ((await api.get('/content-updates/unseen')) as any[]).filter((u) => ALL.includes(u.id)).length).toBe(0)
  await page.reload()
  await expect(page.locator('#main h1').first()).toBeVisible()
  await expect(notice).toHaveCount(0)
})

// Cycle 37: the triangle_angle_sum skill (a `skills` update in world 8). An account that has already
// closed the word problems notice (cycle 45) gets seven unseen updates, newest first; the notice shows the triangle skill
// ("…and 6 more new things"), its node carries the "New" badge, and "Take me there" focuses it and marks
// all seven seen.
test('content update (triangle angles): newest first, "Take me there" focuses the new skill in world 8 @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newtriangle')
  const api = await apiAs('newtriangle')
  await useLearnView(api, 'map')
  await api.post('/content-updates/seen', { ids: [LINPROG_ID, WORLD18_ID, WORLD17_ID, STORIES_ID] })
  const ALL = [TRIANGLE_ID, WORLD16_ID, WORLD15_ID, WORLD14_ID, WORLD13_ID, SKILLS_ID, UPDATE_ID]
  const unseen: any[] = await api.get('/content-updates/unseen')
  expect(unseen.map((u) => u.id).filter((id) => ALL.includes(id))).toEqual(ALL)
  const entry = unseen.find((u) => u.id === TRIANGLE_ID)
  expect(entry.kind).toBe('skills')
  expect(entry.skill_keys).toEqual(['triangle_angle_sum'])
  expect(entry.skill_worlds).toEqual(['geometry'])
  const cur = await api.get('/curriculum')
  const geometry = cur.worlds.find((w: any) => w.key === 'geometry')
  const keys = geometry.skills.map((s: any) => s.key)
  // placed right after `angles`, before `pythagoras`
  expect(keys.indexOf('triangle_angle_sum')).toBe(keys.indexOf('angles') + 1)
  expect(keys.indexOf('pythagoras')).toBe(keys.indexOf('triangle_angle_sum') + 1)
  const skill = geometry.skills.find((s: any) => s.key === 'triangle_angle_sum')

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toBeVisible()
  await expect(notice).toHaveAttribute('data-id', TRIANGLE_ID)
  await expect(notice.locator('h2')).toHaveText(entry.title.en)
  await expect(page.getByTestId('live-announcer')).toContainText(entry.title.en)
  if (skill.is_new) await expect(page.locator(`.node-wrap:has(.node[data-skill-id="${skill.id}"]) [data-testid="new-skill"]`)).toBeVisible()

  await expect(notice.getByTestId('content-update-more')).toBeVisible()
  await notice.getByTestId('content-update-go').click()
  await expect(notice).toHaveCount(0)
  const node = page.locator(`.node[data-skill-id="${skill.id}"]`)
  await expect(node).toBeFocused()
  await expect(node).toBeInViewport()
  await expect.poll(async () => ((await api.get('/content-updates/unseen')) as any[]).filter((u) => ALL.includes(u.id)).length).toBe(0)
  await page.reload()
  await expect(page.locator('#main h1').first()).toBeVisible()
  await expect(notice).toHaveCount(0)
})

// Cycle 45: the everyday word problems (newest until cycle 46): one notice for six skills in six worlds.
// "Take me there" goes to the first one (world 2). World 3 stays open and world 2 stays completed for a
// player who had finished them: the new skills are open and lock nothing.
test('content update (word problems): six open skills, "Take me there" goes to the first, nothing is locked @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newstories')
  const api = await apiAs('newstories')
  await useLearnView(api, 'map')
  await api.post('/content-updates/seen', { ids: [LINPROG_ID, WORLD18_ID, WORLD17_ID] })
  const unseen: any[] = await api.get('/content-updates/unseen')
  expect(unseen[0].id).toBe(STORIES_ID)
  const entry = unseen[0]
  expect(entry.kind).toBe('skills')
  expect(entry.skill_worlds).toEqual(['addition_subtraction', 'multiplication_division', 'fractions_decimals', 'percent_ratio', 'algebra_1', 'geometry'])
  const cur = await api.get('/curriculum')
  for (const [i, key] of entry.skill_keys.entries()) {
    const world = cur.worlds.find((w: any) => w.key === entry.skill_worlds[i])
    expect(world.skills.at(-1).key).toBe(key)
    expect(world.skills.at(-1)).toMatchObject({ unlocked: true, stars: 0 })
    expect(world.exam.reason).toBe('already_unlocked')
  }
  // the role has worlds 1–8 done: world 9 is open
  expect(cur.worlds[8].unlocked).toBe(true)
  const skill = cur.worlds[1].skills.at(-1)

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toHaveAttribute('data-id', STORIES_ID)
  await expect(notice.locator('h2')).toHaveText(entry.title.en)
  if (skill.is_new) await expect(page.locator(`.node-wrap:has(.node[data-skill-id="${skill.id}"]) [data-testid="new-skill"]`)).toBeVisible()
  await notice.getByTestId('content-update-go').click()
  await expect(notice).toHaveCount(0)
  await expect(page.locator(`.node[data-skill-id="${skill.id}"]`)).toBeFocused()
})

// Cycle 46: world 17 (algebra III) (newest until cycle 48). A player who had finished the 16 worlds finds it
// open (its first skill), keeps every star, and "Take me there" focuses the mine of roots.
test('content update (world 17): open for who finished 16 worlds, "Take me there" opens the mine @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newworld17')
  const api = await apiAs('newworld17')
  await useLearnView(api, 'map')
  await api.post('/content-updates/seen', { ids: [LINPROG_ID, WORLD18_ID] })
  const unseen: any[] = await api.get('/content-updates/unseen')
  expect(unseen[0]).toMatchObject({ id: WORLD17_ID, kind: 'world', world_key: 'algebra_3' })
  const cur = await api.get('/curriculum')
  const w17 = cur.worlds[16]
  expect(w17.key).toBe('algebra_3')
  // (cycle 49 added three skills after its seven)
  expect(w17.skills.map((s: any) => s.key).slice(0, 7)).toEqual(unseen[0].skill_keys)
  expect(w17.skills.map((s: any) => s.unlocked)).toEqual([true, ...Array(9).fill(false)])
  for (const w of cur.worlds.slice(0, 16)) for (const s of w.skills) expect(s, s.key).toMatchObject({ unlocked: true, stars: 3 })
  expect(w17.exam).toMatchObject({ available: true })

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toHaveAttribute('data-id', WORLD17_ID)
  await expect(notice.locator('h2')).toHaveText(unseen[0].title.en)
  const section = page.locator('section.world[data-scene="mine"]')
  await expect(section).toHaveClass(/theme-umber/)
  if (w17.is_new) await expect(section.getByTestId('new-world')).toHaveText('New')
  await notice.getByTestId('content-update-go').click()
  await expect(notice).toHaveCount(0)
  await expect(page.locator(`#world-${w17.id}`)).toBeFocused()
})

// Cycle 48: world 18 (the study of functions) (newest until cycle 49). A player who had finished the 17 worlds finds it
// open (its first skill), keeps every star, and "Take me there" focuses the glider valley.
test('content update (world 18): open for who finished 17 worlds, "Take me there" opens the valley @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newworld18')
  const api = await apiAs('newworld18')
  await useLearnView(api, 'map')
  await api.post('/content-updates/seen', { ids: [LINPROG_ID] })
  const unseen: any[] = await api.get('/content-updates/unseen')
  expect(unseen[0]).toMatchObject({ id: WORLD18_ID, kind: 'world', world_key: 'function_study' })
  const cur = await api.get('/curriculum')
  const w18 = cur.worlds.at(-1)
  expect(w18.key).toBe('function_study')
  expect(w18.skills.map((s: any) => s.key)).toEqual(unseen[0].skill_keys)
  expect(w18.skills.map((s: any) => s.unlocked)).toEqual([true, ...Array(6).fill(false)])
  for (const w of cur.worlds.slice(0, 17)) for (const s of w.skills) expect(s, s.key).toMatchObject({ unlocked: true, stars: 3 })
  expect(w18.exam).toMatchObject({ available: true })

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toHaveAttribute('data-id', WORLD18_ID)
  await expect(notice.locator('h2')).toHaveText(unseen[0].title.en)
  const section = page.locator('section.world[data-scene="gliders"]')
  await expect(section).toHaveClass(/theme-petrol/)
  if (w18.is_new) await expect(section.getByTestId('new-world')).toHaveText('New')
  await notice.getByTestId('content-update-go').click()
  await expect(notice).toHaveCount(0)
  await expect(page.locator(`#world-${w18.id}`)).toBeFocused()
})

// Cycle 49: linear programming, three skills at the end of world 17 (the newest entry). A player who had
// finished the 17 worlds keeps every star, world 17 stays completed and world 18 open; the new skills are
// open at once and marked New, and "Take me there" focuses the first one.
test('content update (linear programming): three open skills at the end of world 17, nothing is lost @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newlinprog')
  const api = await apiAs('newlinprog')
  await useLearnView(api, 'map')
  const unseen: any[] = await api.get('/content-updates/unseen')
  expect(unseen[0]).toMatchObject({ id: LINPROG_ID, kind: 'skills', world_key: 'algebra_3' })
  const cur = await api.get('/curriculum')
  const w17 = cur.worlds[16]
  expect(w17.skills.map((s: any) => s.key).slice(7)).toEqual(unseen[0].skill_keys)
  for (const s of w17.skills.slice(7)) expect(s).toMatchObject({ unlocked: true, stars: 0 })
  for (const s of w17.skills.slice(0, 7)) expect(s).toMatchObject({ unlocked: true, stars: 3 })
  expect(w17.exam.reason).toBe('already_unlocked')
  expect(cur.worlds[17].skills[0].unlocked).toBe(true)

  await page.goto('/learn')
  const notice = page.getByTestId('content-update-notice')
  await expect(notice).toHaveAttribute('data-id', LINPROG_ID)
  await expect(notice.locator('h2')).toHaveText(unseen[0].title.en)
  const first = w17.skills[7]
  if (first.is_new) await expect(page.locator(`.node-wrap:has(.node[data-skill-id="${first.id}"]) [data-testid="new-skill"]`)).toBeVisible()
  await notice.getByTestId('content-update-go').click()
  await expect(notice).toHaveCount(0)
  await expect(page.locator(`.node[data-skill-id="${first.id}"]`)).toBeFocused()
})
