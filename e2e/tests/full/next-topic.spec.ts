import { test, expect } from '../../lib/fixtures'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { openPractice } from '../../lib/nav'
import { playSession, QuestionFeed } from '../../lib/play'
import { solve as solveSkill } from '../../lib/solver'
import type { Skill, World } from '../../lib/api'

// Cycle 32 (player suggestion #14): a practice session that earns ≥2 stars on the first skill
// unlocks the next one, and the results screen offers "Next: <skill>" right away. Tapping it goes
// where tapping the skill on the map goes: its lesson first when never seen, else the practice.

/** The independent solver's answer (undefined → lib/answers.ts finds it). */
function solved(skill: string, q: unknown): string | undefined {
  try {
    return solveSkill(skill, q as never)
  } catch {
    return undefined
  }
}

const CASES = [
  { role: 'next_360', width: 360, height: 640, lands: 'lesson' },
  { role: 'next_1280', width: 1280, height: 800, lands: 'practice' },
] as const

for (const c of CASES) {
  test(`results "Next: <skill>" after earning the unlock → next skill's ${c.lands} at ${c.width}px @full`, async ({ page, loginAs, apiAs }, info) => {
    await loginAs(c.role)
    const api = await apiAs(c.role)
    await page.setViewportSize({ width: c.width, height: c.height })
    const cur = await api.get<{ worlds: World[] }>('/curriculum')
    const flat: Skill[] = [...cur.worlds]
      .sort((a, b) => a.order - b.order)
      .flatMap((w) => [...w.skills].sort((a: any, b: any) => a.order - b.order))
    const first = flat.find((s) => s.key === 'count_to_20')!
    const next = flat[flat.indexOf(first) + 1]
    expect(next.unlocked, 'the next skill starts locked').toBe(false)

    const feed = new QuestionFeed(page)
    await openPractice(page, first.id)
    const results = await playSession(page, feed, (q) => ({ answer: solved(first.key, q) }))
    const right = results.filter((r) => r.correct).length
    expect(right / results.length, 'session scored ≥80% (2 stars)').toBeGreaterThanOrEqual(0.8)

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
    if (c.lands === 'lesson') {
      await expect(page).toHaveURL(new RegExp(`/lesson/${next.id}(\\?|$)`))
      await expect(page.locator('.practise-now').first()).toBeVisible({ timeout: 20_000 })
    } else {
      await expect(page).toHaveURL(new RegExp(`/practice/${next.id}$`))
      await expect(page.locator('.qcard')).toBeVisible({ timeout: 20_000 })
    }
  })
}
