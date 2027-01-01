import type { Browser, Page } from '@playwright/test'
import { test, expect, watchConsole } from '../../lib/fixtures'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { startFromLessonIfShown } from '../../lib/nav'
import { playSession, QuestionFeed } from '../../lib/play'
import { solve as solveSkill } from '../../lib/solver'
import { Api, BASE_URL, type World } from '../../lib/api'
import { freshUsername, runMeta, runPassword, runUser } from '../../lib/users'

// Cycle 33 — Classroom mode, end to end through the UI:
// a teacher creates a class → a pupil joins it by code (behind the "what your teacher sees"
// confirm) → the teacher assigns the first skill → the pupil opens it from the Learn "Assigned"
// strip and earns 2 stars with lib/solver.ts → the teacher sees "done".
// Both players are brand-new accounts registered by the test (fresh per attempt, so a retry never
// reuses an earlier class or membership). The teacher role is granted through the admin API
// (`PUT /api/admin/teachers/<username>`, an admin run role, E2E_ADMIN=1 as in CI).

/** An admin role of this run (CI seeds them with E2E_ADMIN=1), or null. */
function adminRole(): string | null {
  const meta = runMeta()
  if (!meta.admin) return null
  for (const r of ['claude_admin', 'suggest_admin', 'claude_a11y']) if (meta.users[r]?.admin) return r
  return null
}

/** Register a fresh account in its own browser context (the context keeps its session cookie). */
async function freshPlayer(browser: Browser, tag: string, viewport: { width: number; height: number }) {
  const ctx = await browser.newContext({ baseURL: BASE_URL, ignoreHTTPSErrors: true, viewport, locale: 'en-US', timezoneId: 'Europe/Madrid' })
  const page = await ctx.newPage()
  const username = freshUsername(tag)
  const reg = await page.request.post(`${BASE_URL}/api/auth/register`, {
    data: { email: `${username}@example.com`, username, password: runPassword(), age: { group: '14plus' }, locale: 'en' },
  })
  expect(reg.status(), await reg.text()).toBe(201)
  return { ctx, page, username }
}

/** The independent solver's answer (undefined → lib/answers.ts finds it). */
function solved(skill: string, q: unknown): string | undefined {
  try {
    return solveSkill(skill, q as never)
  } catch {
    return undefined
  }
}

async function noSideways(page: Page, width: number) {
  expect(await horizontalOverflow(page), `no sideways scroll at ${width}px`).toBeLessThanOrEqual(0)
}

test('teacher creates a class → pupil joins by code → assignment → pupil completes it → teacher sees done @full', async ({ browser, consoleProblems }, info) => {
  const admin = adminRole()
  test.skip(!admin, 'needs an admin run role to grant the teacher role (E2E_ADMIN=1, as in CI)')
  test.setTimeout(240_000)

  const teacher = await freshPlayer(browser, 'tch', { width: 1280, height: 800 })
  const pupil = await freshPlayer(browser, 'pup', { width: 360, height: 740 })
  watchConsole(teacher.page, consoleProblems)
  watchConsole(pupil.page, consoleProblems)
  const adminApi = await Api.as(runUser(admin!))
  try {
    await adminApi.json('PUT', `/admin/teachers/${teacher.username}`)
    const tp = teacher.page
    const pp = pupil.page
    const axe = new AxeAudit(tp, info)
    const axeP = new AxeAudit(pp, info)

    // ---- teacher: "Classes" in the nav (teachers only), create a class ----
    await tp.goto('/learn')
    await expect(tp.locator('[data-nav="classes"]')).toBeVisible()
    await pp.goto('/learn')
    await expect(pp.locator('[data-nav="learn"]')).toBeVisible()
    await expect(pp.locator('[data-nav="classes"]')).toHaveCount(0)
    await tp.locator('[data-nav="classes"]').click()
    await expect(tp).toHaveURL(/\/classes$/)
    const name = `e2e ${teacher.username.slice(-6)}`
    await tp.getByTestId('class-name').fill(name)
    await tp.getByTestId('class-create').click()
    const card = tp.locator('.class-card', { hasText: name })
    await expect(card).toBeVisible()
    const code = (await card.getByTestId('class-code-value').innerText()).trim()
    expect(code).toMatch(/^[A-Z2-9]{4}-[A-Z2-9]{4}$/)
    await axe.scan('my classes 1280')

    // ---- pupil (360px): Profile → Classes, join by code behind the privacy confirm ----
    await pp.goto('/profile')
    const classesCard = pp.getByTestId('classes-card')
    await classesCard.scrollIntoViewIfNeeded()
    await pp.getByTestId('class-code').fill(code.toLowerCase())
    await pp.getByTestId('class-join').click()
    const dlg = pp.locator('dialog[open]')
    await expect(dlg).toBeVisible()
    await expect(dlg).toContainText(`Join ${name}?`)
    await expect(dlg).toContainText(`Teacher: ${teacher.username}`)
    await expect(dlg.getByTestId('join-privacy').locator('li')).toHaveCount(10)
    await expect(dlg).toContainText('will not see your email, friends, duels or suggestions')
    const box = await dlg.boundingBox()
    expect(box!.x).toBeGreaterThanOrEqual(0)
    expect(box!.x + box!.width).toBeLessThanOrEqual(360)
    await axeP.scan('join confirm 360')
    await dlg.getByTestId('dialog-confirm').click()
    await expect(dlg).toHaveCount(0)
    await expect(pp.getByTestId('joined-classes')).toContainText(name)
    await expect(pp.getByTestId('joined-classes')).toContainText(`Teacher: ${teacher.username}`)
    await noSideways(pp, 360)
    await axeP.scan('profile classes 360')

    // ---- teacher: the pupil is listed; assign the first skill ----
    const cur = (await (await pp.request.get(`${BASE_URL}/api/curriculum`)).json()) as { worlds: World[] }
    const first = cur.worlds.flatMap((w) => w.skills).find((s) => s.key === 'count_to_20')!
    await card.locator('[data-action="open-class"]').click()
    await expect(tp.getByTestId('class-title')).toHaveText(name)
    await expect(tp.locator(`[data-testid="pupils"] [data-username="${pupil.username}"]`)).toBeVisible()
    await axe.scan('class pupils 1280')
    await tp.locator('[role="tab"][data-tab="skills"]').click()
    await expect(tp.getByTestId('overview').locator('> li').first()).toBeVisible()
    await axe.scan('class skills 1280')
    await tp.locator('[role="tab"][data-tab="assignments"]').click()
    await tp.getByTestId('assign-pick').selectOption(`skill:${first.key}`)
    await tp.getByTestId('assign-submit').click()
    const assignment = tp.getByTestId('assignments').locator('> li').first()
    await expect(assignment).toContainText(first.title.en)
    await expect(assignment.getByTestId('assignment-done-count')).toHaveText('0 of 1 done')
    await axe.scan('class assignments 1280')

    // ---- pupil: the Learn strip shows it; tapping it opens the skill; 2+ stars ----
    await pp.goto('/learn')
    // the feed listens from before the sessions start response (tapping the item starts the session)
    const feed = new QuestionFeed(pp)
    const item = pp.getByTestId('assigned-item').filter({ hasText: first.title.en })
    await expect(item).toBeVisible()
    await expect(item).toHaveAttribute('data-status', 'not_started')
    await noSideways(pp, 360)
    await axeP.scan('learn strip 360')
    await item.click()
    await expect(pp).toHaveURL(new RegExp(`/practice/${first.id}$`))
    await startFromLessonIfShown(pp)
    const results = await playSession(pp, feed, (q) => ({ answer: solved(first.key, q) }))
    const right = results.filter((r) => r.correct).length
    expect(right / results.length, 'session scored ≥80% (2 stars)').toBeGreaterThanOrEqual(0.8)
    // a new account's first session earns badges: close their dialog
    const badges = pp.locator('dialog.nb-dialog[open]')
    await expect(pp.locator('#res-title').or(badges).first()).toBeVisible()
    if (await badges.isVisible()) await badges.locator('.btn-yellow').click()
    await pp.goto('/learn')
    await expect(pp.getByTestId('assigned-item').filter({ hasText: first.title.en })).toHaveAttribute('data-status', 'done')
    await expect(pp.getByTestId('assigned-strip').locator('h2')).toHaveText('All done. Well done!')

    // ---- teacher: done ----
    await tp.reload()
    await tp.locator('[role="tab"][data-tab="assignments"]').click()
    const row = tp.getByTestId('assignments').locator('> li').first()
    await expect(row.getByTestId('assignment-done-count')).toHaveText('1 of 1 done')
    await row.locator('summary').click()
    await expect(row.locator(`[data-username="${pupil.username}"]`)).toHaveAttribute('data-status', 'done')

    await axe.assertClean()
    await axeP.assertClean()
  } finally {
    await adminApi.dispose()
    await teacher.ctx.close()
    await pupil.ctx.close()
  }
})
