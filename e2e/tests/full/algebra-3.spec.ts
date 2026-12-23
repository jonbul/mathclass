import { test, expect } from '../../lib/fixtures'
import { answerQuestion, nextQuestion, QuestionFeed } from '../../lib/play'
import { openPractice, settled, skillId } from '../../lib/nav'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { solve } from '../../lib/solver'

// Cycle 46: world 17 (algebra III) on small phones. Every question of a session is solved by lib/solver
// from what the client receives; its equation (or Ruffini's table) is shown whole, nothing to scroll.

const SKILLS = [
  'linear_systems_three',
  'ruffini_division',
  'higher_degree_equations',
  'biquadratic_equations',
  'rational_equations',
  'irrational_equations',
  'nonlinear_systems',
]

for (const [i, skill] of SKILLS.entries()) {
  test(`${skill}: a session at ${i % 2 ? 412 : 320}px @full`, async ({ page, loginAs, apiAs }) => {
    await page.setViewportSize(i % 2 ? { width: 412, height: 915 } : { width: 320, height: 640 })
    await loginAs('algebra3')
    const api = await apiAs('algebra3')
    const feed = new QuestionFeed(page)
    await openPractice(page, await skillId(api, skill))
    for (let k = 0; k < feed.total; k++) {
      const q: any = await feed.next()
      await settled(page)
      expect(await horizontalOverflow(page), `question ${k + 1}`).toBeLessThanOrEqual(1)
      // no part of the expression, the choices or the table is cut or needs scrolling
      const cut = await page.evaluate(() =>
        [...document.querySelectorAll<HTMLElement>('.qcard .m-expr-box, .qcard .fig')]
          .filter((e) => e.scrollWidth > e.clientWidth + 1)
          .map((e) => e.textContent),
      )
      expect(cut, q.expression).toEqual([])
      // a system or a table starts below the header, also after "Next"
      const tall = q.figure || q.expression.split(', ').length > 2
      const top = (await page.locator('.qcard h1.prompt').boundingBox())!.y
      const header = await page.evaluate(() => Math.max(0, document.querySelector('.header')?.getBoundingClientRect().bottom ?? 0))
      if (tall) expect(top, `start of question ${k + 1}: ${q.expression}`).toBeGreaterThanOrEqual(header - 1)
      if (q.figure) {
        await expect(page.locator('.fig-ruffini tr')).toHaveCount(3)
        await expect(page.locator('.fig-ruffini td.asked')).toHaveText('?')
      }
      await answerQuestion(page, q, { answer: solve(skill, q) })
      await expect(page.locator('.feedback')).toHaveClass(/fb-ok/)
      await nextQuestion(page)
      if (k < feed.total - 1) await expect(page.locator('.feedback')).toHaveCount(0)
    }
    await expect(page.locator('.results')).toBeVisible()
  })
}

test('Ruffini’s lesson at 320px: the table is whole, read row by row, and links to the lesson before @full', async ({ page, loginAs, apiAs }, info) => {
  await page.setViewportSize({ width: 320, height: 640 })
  await loginAs('algebra3')
  const id = await skillId(await apiAs('algebra3'), 'ruffini_division')
  await page.goto(`/lesson/${id}`)
  const table = page.locator('.lc-example table.fig-ruffini')
  await expect(table).toBeVisible()
  await expect(table.getByRole('rowheader')).toHaveCount(3)
  await expect(table.getByRole('row', { name: /^Coefficients 1 −2 −5 8/ })).toBeVisible()
  const box = (await table.boundingBox())!
  expect(box.x).toBeGreaterThanOrEqual(0)
  expect(box.x + box.width).toBeLessThanOrEqual(320)
  expect(await horizontalOverflow(page)).toBeLessThanOrEqual(1)
  await expect(page.locator('#main')).toContainText('Expand')
  const axe = new AxeAudit(page, info)
  await axe.scan('Ruffini lesson')
  axe.assertClean()
})
