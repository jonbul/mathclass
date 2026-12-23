import { test, expect } from '../../lib/fixtures'
import { answerQuestion, nextQuestion, QuestionFeed } from '../../lib/play'
import { openPractice, settled, skillId } from '../../lib/nav'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { solve } from '../../lib/solver'

// Cycle 49: linear programming (three extra skills of world 17) on phones. Every question of a session is
// solved by lib/solver from what the client receives; systems, choices and regions are shown whole.

const CASES = [
  { skill: 'linear_inequalities_plane', width: 320 },
  { skill: 'feasible_region', width: 320 },
  { skill: 'linear_programming', width: 320 },
  { skill: 'feasible_region', width: 390 },
  { skill: 'linear_programming', width: 412 },
]

for (const { skill, width } of CASES) {
  test(`${skill}: a session at ${width}px @full`, async ({ page, loginAs, apiAs }) => {
    await page.setViewportSize({ width, height: width === 320 ? 640 : 860 })
    await loginAs('linprog')
    const api = await apiAs('linprog')
    const feed = new QuestionFeed(page)
    await openPractice(page, await skillId(api, skill))
    for (let k = 0; k < feed.total; k++) {
      const q: any = await feed.next()
      await settled(page)
      expect(await horizontalOverflow(page), `question ${k + 1}`).toBeLessThanOrEqual(1)
      const cut = await page.evaluate(() =>
        [...document.querySelectorAll<HTMLElement>('.qcard .m-expr-box, .qcard .fig, .qcard .choice, .qcard .choice-word')]
          .filter((e) => e.scrollWidth > e.clientWidth + 1)
          .map((e) => e.textContent),
      )
      expect(cut, q.expression).toEqual([])
      if (q.figure) {
        const graphs = q.figure.type === 'graphs' ? q.figure.graphs : [q.figure]
        const svgs = page.locator('.qcard svg[role="img"]')
        await expect(svgs).toHaveCount(graphs.length)
        // hatched, with a line for every border, solid or dashed
        await expect(page.locator('.qcard svg path.ghatch')).toHaveCount(graphs.length)
        const borders = graphs.flatMap((g: any) => g.borders)
        await expect(page.locator('.qcard svg path.gborder')).toHaveCount(borders.length)
        await expect(page.locator('.qcard svg path.gdash')).toHaveCount(borders.filter((b: any) => b.dashed).length)
        // the description never says an inequality
        for (const t of await svgs.evaluateAll((v) => v.map((e) => e.getAttribute('aria-label') ?? ''))) {
          expect(t).toMatch(/border through .* and /)
          expect(t).not.toMatch(/[≤≥<>]|less than|greater than/)
        }
      }
      await answerQuestion(page, q, { answer: solve(skill, q) })
      await expect(page.locator('.feedback')).toHaveClass(/fb-ok/)
      await nextQuestion(page)
      if (k < feed.total - 1) await expect(page.locator('.feedback')).toHaveCount(0)
    }
    await expect(page.locator('.results')).toBeVisible()
  })
}

test('the linear programming lessons at 320px: the drawing is whole @full', async ({ page, loginAs, apiAs }, info) => {
  await page.setViewportSize({ width: 320, height: 640 })
  await loginAs('linprog')
  const api = await apiAs('linprog')
  const axe = new AxeAudit(page, info)
  for (const skill of ['linear_inequalities_plane', 'feasible_region', 'linear_programming']) {
    await page.goto(`/lesson/${await skillId(api, skill)}`)
    const svg = page.locator('.lc-example svg[role="img"]')
    await expect(svg).toBeVisible()
    const box = (await svg.boundingBox())!
    expect(box.x).toBeGreaterThanOrEqual(0)
    expect(box.x + box.width).toBeLessThanOrEqual(320)
    expect(await horizontalOverflow(page)).toBeLessThanOrEqual(1)
    await axe.scan(`${skill} lesson`)
  }
  axe.assertClean()
})
