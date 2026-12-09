import { test, expect } from '../../lib/fixtures'

// Cycle 24: "New in MathClass". An account older than the world 12 release (role `newcontent`,
// backdated by the seed) gets a one-time notice on /learn, announced politely, with "Take me there"
// (scrolls to and focuses the new world), and "New" badges on the world header and its new skill
// nodes until they are opened.
const UPDATE_ID = '2026-12-world-12'

test('content update: one-time notice, "Take me there", New badges until opened @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('newcontent')
  const api = await apiAs('newcontent')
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
