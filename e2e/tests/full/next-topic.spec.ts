import { test, expect } from '../../lib/fixtures'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { openPractice } from '../../lib/nav'
import { playSession, QuestionFeed } from '../../lib/play'
import { solve as solveSkill } from '../../lib/solver'
import { BASE_URL, type Skill, type World } from '../../lib/api'
import { freshUsername, runPassword } from '../../lib/users'

// Cycle 32 (player suggestion #14): a practice session that earns ≥2 stars on the first skill
// unlocks the next one, and the results screen offers "Next: <skill>" right away. Tapping it goes
// where tapping the skill on the map goes: its lesson first when never seen, else the practice.
// Each attempt registers its own new user (only the first skill open, no lesson seen), so a retry
// never starts from an earlier attempt's unlock.

/** The independent solver's answer (undefined → lib/answers.ts finds it). */
function solved(skill: string, q: unknown): string | undefined {
  try {
    return solveSkill(skill, q as never)
  } catch {
    return undefined
  }
}

const CASES = [
  { width: 360, height: 640 },
  { width: 1280, height: 800 },
] as const

for (const c of CASES) {
  test(`results "Next: <skill>" after earning the unlock → next skill's lesson, then its practice, at ${c.width}px @full`, async ({ page }, info) => {
    await page.setViewportSize({ width: c.width, height: c.height })
    // a brand-new account: the browser context gets its session cookie
    const username = freshUsername(`nx${c.width}`)
    const reg = await page.request.post(`${BASE_URL}/api/auth/register`, {
      data: { email: `${username}@example.com`, username, password: runPassword(), age: { group: '14plus' }, locale: 'en' },
    })
    expect(reg.status(), await reg.text()).toBe(201)
    const cur = (await (await page.request.get(`${BASE_URL}/api/curriculum`)).json()) as { worlds: World[] }
    const flat: Skill[] = [...cur.worlds]
      .sort((a, b) => a.order - b.order)
      .flatMap((w) => [...w.skills].sort((a: any, b: any) => a.order - b.order))
    const first = flat.find((s) => s.key === 'count_to_20')!
    const next = flat[flat.indexOf(first) + 1]
    expect(first.unlocked, 'a new account starts on the first skill').toBe(true)
    expect(next.unlocked, 'the next skill starts locked').toBe(false)

    const feed = new QuestionFeed(page)
    await openPractice(page, first.id)
    const results = await playSession(page, feed, (q) => ({ answer: solved(first.key, q) }))
    const right = results.filter((r) => r.correct).length
    expect(right / results.length, 'session scored ≥80% (2 stars)').toBeGreaterThanOrEqual(0.8)

    // a new account's first session earns badges: their dialog takes focus first (cycle 6), and
    // closing it hands focus back to the results heading
    const badges = page.locator('dialog.nb-dialog[open]')
    await expect(page.locator('#res-title:focus').or(badges).first()).toBeVisible()
    if (await badges.isVisible()) {
      await expect(badges.locator('.btn-yellow')).toBeFocused()
      await badges.locator('.btn-yellow').click()
      await expect(badges).toHaveCount(0)
    }
    await expect(page.locator('#res-title')).toBeFocused()
    const btn = page.getByTestId('next-topic')
    await expect(btn).toHaveText(`Next: ${next.title.en}`)
    // order: Next · Play again · Back to map; all inside the screen, nothing sideways
    const actions = page.locator('.res-actions .btn')
    await expect(actions).toHaveCount(3)
    await expect(actions.nth(0)).toHaveAttribute('data-testid', 'next-topic')
    expect(await horizontalOverflow(page)).toBeLessThanOrEqual(0)
    const boxes = await actions.evaluateAll((els) => els.map((e) => e.getBoundingClientRect().toJSON()))
    for (const b of boxes) {
      expect(b.left).toBeGreaterThanOrEqual(0)
      expect(b.right).toBeLessThanOrEqual(c.width)
    }
    if (c.width <= 380) {
      // stacked, Next on top, full width
      expect(boxes[0].bottom).toBeLessThanOrEqual(boxes[1].top + 1)
      expect(boxes[1].bottom).toBeLessThanOrEqual(boxes[2].top + 1)
    }
    const axe = new AxeAudit(page, info)
    await axe.scan(`results ${c.width}`)
    await axe.assertClean()

    await btn.click()
    // never seen → the lesson opens first, like tapping the skill on the map; then its practice
    await expect(page).toHaveURL(new RegExp(`/lesson/${next.id}(\\?|$)`))
    const go = page.locator('.practise-now').first()
    await expect(go).toBeVisible({ timeout: 20_000 })
    await go.click()
    await expect(page).toHaveURL(new RegExp(`/practice/${next.id}$`))
    await expect(page.locator('.qcard')).toBeVisible({ timeout: 20_000 })
  })
}
