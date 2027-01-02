// Cycle 58: a finished world's exam, repeated to review it.
import { test, expect } from '../../lib/fixtures'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { playSession, QuestionFeed } from '../../lib/play'

test.use({ viewport: { width: 390, height: 844 } })

test('review exam: from the map of a finished world, again and again, nothing changes @full', async ({ page, loginAs, apiAs }, info) => {
  const axe = new AxeAudit(page, info)
  await loginAs('review_exam')
  const before = (await (await apiAs('review_exam')).get('/auth/me')).user
  await page.goto('/learn/world/numbers')
  await axe.scan('map: repeat the exam')
  await page.getByTestId('exam-repeat').click()
  await expect(page.getByTestId('exam-start')).toBeVisible()
  await axe.scan('review exam rules')
  expect(await horizontalOverflow(page)).toBeLessThanOrEqual(0)
  const feed = new QuestionFeed(page)
  await page.getByTestId('exam-start').click()
  await playSession(page, feed)
  await expect(page.locator('section[data-result]')).toBeVisible()
  await axe.scan('review exam result')
  await page.getByTestId('exam-again').click()
  await expect(page.getByTestId('exam-header')).toBeVisible()

  const api = await apiAs('review_exam')
  const world = (await api.get('/curriculum')).worlds.find((w: any) => w.key === 'numbers')
  expect(world).toMatchObject({ unlocked_by_exam: false, exam: { review: 'in_progress', retry_at: null } })
  expect((await api.get('/auth/me')).user.xp).toBe(before.xp)
  await axe.assertClean()
})
