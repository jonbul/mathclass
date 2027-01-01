import { test, expect } from '../../lib/fixtures'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { openPractice, settled } from '../../lib/nav'
import { playSession, QuestionFeed } from '../../lib/play'
import { solve as solveSkill } from '../../lib/solver'
import { BASE_URL, type World } from '../../lib/api'
import { freshUsername, runPassword } from '../../lib/users'
import type { Page } from '@playwright/test'

// Cycle 36: weekly goals & streak shields. A new player sees the "Set a weekly goal" prompt on
// Learn, picks "3 sessions" in the goal sheet, and plays practice sessions: the third one reaches
// the goal — the results celebrate it with +30 XP and "Shield earned" — and the fourth does not
// celebrate again or give the bonus twice. Learn then shows the goal reached and 🛡 x 1, and the
// Profile the shield and this week's bar as reached.
// Each attempt registers its own new user (no sessions this week yet), so a retry never starts
// from an earlier attempt's progress. Weeks are UTC: a run across Sunday→Monday midnight UTC would
// start a new week half-way (not guarded; the suite takes minutes).

const BONUS_XP = 30

function solved(skill: string, q: unknown): string | undefined {
  try {
    return solveSkill(skill, q as never)
  } catch {
    return undefined
  }
}

/** A new account's sessions may earn badges: their dialog takes focus first; close it. */
async function closeBadgesIfShown(page: Page) {
  const badges = page.locator('dialog.nb-dialog[open]')
  await expect(page.locator('#res-title:focus').or(badges).first()).toBeVisible()
  if (await badges.isVisible()) {
    await badges.locator('.btn-yellow').click()
    await expect(badges).toHaveCount(0)
  }
}

type Finish = {
  xp_gained: number
  total_xp: number
  weekly_goal_reached_now: boolean
  weekly_bonus_xp: number
  shield_earned: boolean
  streak_shields: number
  weekly_progress: { week_start: string; value: number; reached: boolean }
}

/** Play one whole practice session of `skill` and return the finish response. */
async function playOne(page: Page, feed: QuestionFeed, skill: { id: number; key: string }): Promise<Finish> {
  await openPractice(page, skill.id)
  const finished = page.waitForResponse((r) => /\/api\/sessions\/[^/]+\/finish$/.test(new URL(r.url()).pathname) && r.request().method() === 'POST')
  await playSession(page, feed, (q) => ({ answer: solved(skill.key, q) }))
  const res = await finished
  expect(res.status()).toBe(200)
  await expect(page.locator('.results')).toBeVisible()
  await closeBadgesIfShown(page)
  return (await res.json()) as Finish
}

test('weekly goal: set 3 sessions, the 3rd session reaches it once with +30 XP and a shield @full', async ({ page }, info) => {
  test.setTimeout(240_000)
  await page.setViewportSize({ width: 390, height: 844 })
  const username = freshUsername('wg')
  const reg = await page.request.post(`${BASE_URL}/api/auth/register`, {
    data: { email: `${username}@example.com`, username, password: runPassword(), age: { group: '14plus' }, locale: 'en' },
  })
  expect(reg.status(), await reg.text()).toBe(201)
  const me0 = (await reg.json()).user
  expect(me0.weekly_goal, 'a new player has no goal').toBeNull()
  expect(me0.streak_shields).toBe(0)
  const cur = (await (await page.request.get(`${BASE_URL}/api/curriculum`)).json()) as { worlds: World[] }
  const skill = cur.worlds.flatMap((w) => w.skills).find((s) => s.key === 'count_to_20')!

  // ---- Learn: the prompt, then the sheet
  await page.goto('/learn')
  await settled(page)
  const prompt = page.getByTestId('goal-prompt')
  await expect(prompt).toBeVisible()
  await expect(prompt.getByRole('heading', { name: 'Set a weekly goal' })).toBeVisible()
  await page.getByTestId('goal-prompt-more').click()
  const sheet = page.getByTestId('goal-sheet')
  await expect(sheet).toBeVisible()
  await expect(sheet.locator('input:checked')).toHaveValue('none')
  await expect(sheet.locator('input:checked')).toBeFocused()
  expect(await horizontalOverflow(page)).toBeLessThanOrEqual(0)
  const axe = new AxeAudit(page, info)
  await axe.scan('goal sheet 390')
  // tap the option's label (the visible chip); the hidden radio underneath gets checked
  await sheet.locator('label', { hasText: '3 sessions' }).click()
  await expect(sheet.getByTestId('goal-opt-sessions-3')).toBeChecked()
  const saved = page.waitForResponse((r) => new URL(r.url()).pathname === '/api/me' && r.request().method() === 'PATCH')
  await page.getByTestId('goal-save').click()
  const patch = await (await saved).json()
  expect(patch.user.weekly_goal).toEqual({ kind: 'sessions', target: 3 })
  expect(patch.weekly_goal_reached_now).toBe(false)
  await expect(sheet).toBeHidden()
  const widget = page.getByTestId('goal-widget')
  await expect(widget).toBeFocused() // the prompt is gone: focus lands on the widget
  await expect(page.getByTestId('goal-progress')).toHaveText('0/3 sessions this week')
  await axe.scan('learn with goal 390')

  // ---- sessions 1 and 2: progress, no celebration
  const feed = new QuestionFeed(page)
  const finishes: Finish[] = []
  for (let i = 1; i <= 2; i++) {
    const f = await playOne(page, feed, skill)
    finishes.push(f)
    expect(f.weekly_progress.value, `session ${i} counts`).toBe(i)
    expect(f.weekly_goal_reached_now).toBe(false)
    expect(f.weekly_bonus_xp).toBe(0)
    await expect(page.getByTestId('goal-celebration')).toHaveCount(0)
  }

  // ---- session 3 reaches the goal: celebration, bonus, shield
  const third = await playOne(page, feed, skill)
  finishes.push(third)
  expect(third.weekly_goal_reached_now).toBe(true)
  expect(third.weekly_bonus_xp).toBe(BONUS_XP)
  expect(third.shield_earned).toBe(true)
  expect(third.streak_shields).toBe(1)
  expect(third.weekly_progress).toMatchObject({ value: 3, reached: true })
  const cele = page.getByTestId('goal-celebration')
  await expect(cele).toBeVisible()
  await expect(cele.getByRole('heading', { name: 'Weekly goal reached!' })).toBeVisible()
  await expect(page.getByTestId('goal-bonus')).toHaveText(`+${BONUS_XP} XP bonus`)
  await expect(page.getByTestId('goal-shield-earned')).toContainText('Shield earned')
  await expect(page.locator('.res-tile.streak [data-testid="shield-count"]')).toContainText('🛡 x 1')
  expect(await horizontalOverflow(page)).toBeLessThanOrEqual(0)
  await axe.scan('results goal reached 390')

  // ---- session 4: no second celebration, no second bonus
  const fourth = await playOne(page, feed, skill)
  finishes.push(fourth)
  expect(fourth.weekly_goal_reached_now).toBe(false)
  expect(fourth.weekly_bonus_xp).toBe(0)
  expect(fourth.shield_earned).toBe(false)
  expect(fourth.streak_shields).toBe(1)
  await expect(page.getByTestId('goal-celebration')).toHaveCount(0)

  // the bonus counted exactly once: total XP = the sessions' XP + 30
  const me = (await (await page.request.get(`${BASE_URL}/api/auth/me`)).json()).user
  const sessionsXp = finishes.reduce((a, f) => a + f.xp_gained, 0)
  expect(me.xp).toBe(me0.xp + sessionsXp + BONUS_XP)
  expect(fourth.total_xp).toBe(me.xp)
  expect(me.streak_shields).toBe(1)
  expect(me.weekly_progress).toMatchObject({ value: 4, reached: true })

  // ---- Learn: reached, with the shield
  await page.goto('/learn')
  await settled(page)
  await expect(page.getByTestId('goal-widget')).toHaveAttribute('data-reached', 'true')
  await expect(page.getByTestId('goal-progress')).toHaveText('3/3 sessions this week') // capped at the target
  await expect(page.getByTestId('goal-widget')).toHaveAttribute('data-value', '4')
  await expect(page.getByTestId('goal-row').getByTestId('shield-count')).toHaveAttribute('data-n', '1')
  await expect(page.getByTestId('goal-prompt')).toHaveCount(0)

  // ---- Profile: the shield next to the streak, this week's bar reached
  await page.goto('/profile')
  await settled(page)
  await expect(page.locator('.tile-streak [data-testid="shield-count"]')).toContainText('🛡 x 1')
  const bars = page.getByTestId('wh-row').locator('li')
  await expect(bars).toHaveCount(8)
  await expect(bars.last()).toHaveAttribute('data-reached', 'true')
  await expect(bars.last().locator('.sr-only')).toHaveText('this week: 3 of 3 sessions, goal reached')
  await axe.scan('profile 390')
  await axe.assertClean()
})
