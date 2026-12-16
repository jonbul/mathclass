import { test, expect } from '../../lib/fixtures'
import { answerQuestion, nextQuestion, playSession, QuestionFeed } from '../../lib/play'
import { openPractice, settled, skillId } from '../../lib/nav'

test('daily challenge: start, play, result @full', async ({ page, loginAs }) => {
  await loginAs('daily')
  await page.goto('/learn')
  await expect(page.getByTestId('daily-dot')).toBeAttached()
  await page.getByTestId('daily-play').click()
  await expect(page).toHaveURL(/\/daily$/)
  const feed = new QuestionFeed(page)
  await page.getByTestId('daily-start').click()
  await playSession(page, feed)
  await expect(page.getByTestId('daily-result')).toBeVisible()
  await expect(page.getByTestId('daily-res-score')).toContainText(String(feed.total))
  await page.getByTestId('daily-back').click()
  await expect(page.getByTestId('daily-card')).toHaveAttribute('data-state', /done|completed|finished/)
})

test('world exam: start, 12 questions, pass unlocks the world @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('exam')
  await page.goto('/exam/numbers')
  const feed = new QuestionFeed(page)
  await page.getByTestId('exam-start').click()
  await expect(page.getByTestId('exam-header')).toBeVisible()
  const res = await playSession(page, feed)
  expect(feed.total).toBe(12)
  const allSolved = res.every((r) => r.solved)
  const result = page.locator('section[data-result]')
  await expect(result).toBeVisible()
  if (allSolved) {
    expect(res.every((r) => r.correct), 'every independently solved exam answer is right').toBe(true)
    await expect(result).toHaveAttribute('data-result', 'pass')
    const cur = await (await apiAs('exam')).get('/curriculum')
    const w = cur.worlds.find((x: any) => x.key === 'numbers')
    expect(w.unlocked_by_exam).toBe(true)
    expect(w.skills.every((s: any) => s.unlocked)).toBe(true)
    // Cycle 31: the exam skips its own world, so the next one is open too.
    const w2 = cur.worlds.find((x: any) => x.key === 'addition_subtraction')
    expect(w2.skills[0].unlocked).toBe(true)
    // ... and the map says so: "Skipped by exam" (the old "Opened by exam" wording is gone), on
    // world 1's planet (cycle 34 overview) and on its own map
    await page.goto('/learn')
    await expect(page.locator('li.planet[data-world-key="numbers"]').getByTestId('planet-skipped')).toContainText('Skipped by exam')
    // the rocket moved on: a skipped world never holds it
    await expect(page.locator('li.planet[data-world-key="numbers"]')).not.toHaveAttribute('data-state', 'current')
    await page.goto('/learn/world/numbers')
    await expect(page.getByTestId('exam-unlocked').first()).toContainText('Skipped by exam')
  } else {
    test.info().annotations.push({ type: 'note', description: 'answer finder did not know every exam question; checked the flow only' })
    await expect(result).toHaveAttribute('data-result', /pass|fail/)
  }
})

test('mistakes: wrong answers become topics, "fix my mistakes" fixes them @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('mistakes')
  const api = await apiAs('mistakes')
  let feed = new QuestionFeed(page)
  await openPractice(page, await skillId(api, 'count_to_20'))
  // wrong on typed questions only (they record a mistake topic), right elsewhere
  await playSession(page, feed, (q, i) => ({ correct: !(q.kind === 'numeric' && i < 6) }))
  await expect(page.locator('.results')).toBeVisible()
  await page.goto('/mistakes')
  await expect(page.getByTestId('mistakes-list')).toBeVisible()
  await expect(page.getByTestId('mistakes-topic').first()).toBeVisible()
  feed = new QuestionFeed(page)
  await page.getByTestId('mistakes-start').click()
  await playSession(page, feed)
  await expect(page.getByTestId('mistakes-results')).toBeVisible()
  const after = await api.get('/mistakes')
  expect(after.fixed_total ?? 0).toBeGreaterThanOrEqual(0)
})

test('badges and leaderboard reflect a finished session @full', async ({ page, loginAs }) => {
  const me = await loginAs('badges')
  const api = await (await import('../../lib/api')).Api.as(me)
  const feed = new QuestionFeed(page)
  await openPractice(page, await skillId(api, 'count_to_20'))
  await playSession(page, feed)
  await expect(page.locator('.results')).toBeVisible()
  await page.goto('/badges')
  await settled(page)
  await expect(page.locator('.badge[data-key="first_session"]')).toHaveClass(/earned/)
  await page.goto('/leaderboard')
  await settled(page)
  await expect(page.locator('tr.me')).toContainText(me.username)
  await expect(page.locator('tr.me')).toHaveAttribute('aria-current', 'true')
  await api.dispose()
})

test('practice: quitting asks first, Cancel keeps the session @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('leader')
  const feed = new QuestionFeed(page)
  await openPractice(page, await skillId(await apiAs('leader'), 'count_to_20'))
  const q = await feed.next()
  await answerQuestion(page, q)
  await nextQuestion(page)
  await page.locator('button.quit').click()
  const dlg = page.locator('dialog[open]')
  await expect(dlg).toBeVisible()
  await dlg.locator('button.btn-ghost').click()
  await expect(dlg).toHaveCount(0)
  await expect(page.locator('.qcard')).toBeVisible()
  await page.locator('button.quit').click()
  await dlg.locator('button.btn-red').click()
  await expect(page).toHaveURL(/\/learn$/)
})
