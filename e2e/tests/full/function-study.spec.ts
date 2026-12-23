import { test, expect } from '../../lib/fixtures'
import { answerQuestion, nextQuestion, QuestionFeed } from '../../lib/play'
import { openPractice, settled, skillId } from '../../lib/nav'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { solve } from '../../lib/solver'

// Cycle 48: world 18 (the study of functions) on small phones. Every question of a session is solved by
// lib/solver from what the client receives; formulas, choices and graphs are shown whole.

const SKILLS = [
  'function_domain',
  'limits_infinity',
  'asymptotes',
  'growth_intervals',
  'curvature_inflection',
  'complete_graph',
  'area_between_curves',
]

for (const [i, skill] of SKILLS.entries()) {
  test(`${skill}: a session at ${i % 2 ? 412 : 320}px @full`, async ({ page, loginAs, apiAs }) => {
    await page.setViewportSize(i % 2 ? { width: 412, height: 915 } : { width: 320, height: 640 })
    await loginAs('functions')
    const api = await apiAs('functions')
    const feed = new QuestionFeed(page)
    await openPractice(page, await skillId(api, skill))
    for (let k = 0; k < feed.total; k++) {
      const q: any = await feed.next()
      await settled(page)
      expect(await horizontalOverflow(page), `question ${k + 1}`).toBeLessThanOrEqual(1)
      const cut = await page.evaluate(() =>
        [...document.querySelectorAll<HTMLElement>('.qcard .m-expr-box, .qcard .fig, .qcard .choice-word')]
          .filter((e) => e.scrollWidth > e.clientWidth + 1)
          .map((e) => e.textContent),
      )
      expect(cut, q.expression).toEqual([])
      if (q.figure?.type === 'graphs') {
        // four drawings of the same size, two by two, each with its own description
        const svgs = page.locator('.fig-graph-set svg[role="img"]')
        await expect(svgs).toHaveCount(4)
        const names = await svgs.evaluateAll((v) => v.map((e) => e.getAttribute('aria-label')))
        expect(new Set(names).size).toBe(4)
        const boxes = await svgs.evaluateAll((v) => v.map((e) => e.getBoundingClientRect().toJSON()))
        for (const b of boxes) expect(b.width, 'readable at phone size').toBeGreaterThan(110)
        expect(Math.abs(boxes[0].y - boxes[1].y)).toBeLessThan(2)
      } else if (q.figure) {
        await expect(page.locator('.qcard svg[role="img"]')).toHaveCount(1)
      }
      await answerQuestion(page, q, { answer: solve(skill, q) })
      await expect(page.locator('.feedback')).toHaveClass(/fb-ok/)
      await nextQuestion(page)
      if (k < feed.total - 1) await expect(page.locator('.feedback')).toHaveCount(0)
    }
    await expect(page.locator('.results')).toBeVisible()
  })
}

test('the asymptotes and complete graph lessons at 320px: the drawing is whole, dashed and named @full', async ({ page, loginAs, apiAs }, info) => {
  await page.setViewportSize({ width: 320, height: 640 })
  await loginAs('functions')
  const api = await apiAs('functions')
  const axe = new AxeAudit(page, info)
  for (const skill of ['asymptotes', 'complete_graph']) {
    await page.goto(`/lesson/${await skillId(api, skill)}`)
    const svg = page.locator('.lc-example svg[role="img"]')
    await expect(svg).toBeVisible()
    const box = (await svg.boundingBox())!
    expect(box.x).toBeGreaterThanOrEqual(0)
    expect(box.x + box.width).toBeLessThanOrEqual(320)
    expect(await horizontalOverflow(page)).toBeLessThanOrEqual(1)
    if (skill === 'asymptotes') {
      await expect(svg.locator('path.mirror')).toHaveCount(2)
      await expect(svg).toHaveAttribute('aria-label', /a dashed line x equals 1.*a dashed line y equals 2/i)
    }
    await axe.scan(`${skill} lesson`)
  }
  axe.assertClean()
})
