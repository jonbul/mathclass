import { test, expect } from '../../lib/fixtures'
import { answerQuestion, nextQuestion, QuestionFeed } from '../../lib/play'
import { openPractice, skillId } from '../../lib/nav'
import { solve } from '../../lib/solver'

// Cycle 37: one practice session of World 8 `triangle_angle_sum` (docs/cycles/cycle-37-contract.md).
// Every question is solved by lib/solver from the expression alone (never from the stored answer) and
// must be judged right. Every question that is not "true or false?" draws a triangle with the vertex
// letters A, B, C and the asked "?" (or the exterior angle's "?"); the isosceles ones show two ticks,
// the exterior ones the ray to D.

test('triangle_angle_sum: a session solved by the independent solver, with its triangle figure @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('triangle')
  const api = await apiAs('triangle')
  const feed = new QuestionFeed(page)
  await openPractice(page, await skillId(api, 'triangle_angle_sum'))
  const first = await feed.next()
  for (let i = 0; i < feed.total; i++) {
    const q: any = i === 0 ? first : await feed.next()
    const tf = Array.isArray(q.choices) && q.choices.join() === 'T,F'
    const fig = page.locator('.qcard [data-testid="figure"]').first()
    if (tf) {
      await expect(fig, `question ${i + 1}: true/false has no figure`).toHaveCount(0)
    } else {
      await expect(fig, `question ${i + 1} (${q.expression}) draws a triangle`).toBeVisible()
      await expect(fig).toHaveAttribute('data-type', 'triangle')
      const names = await fig.locator('svg text.lbl-name').allTextContents()
      expect(names.slice(0, 3).sort(), 'vertex letters').toEqual(['A', 'B', 'C'])
      // the unknown is drawn: a "?" (angles, exterior) or the letter x is in the expression
      if (!/x = \?/.test(q.expression)) await expect(fig.locator('svg text.lbl-x', { hasText: '?' }).first()).toBeVisible()
      // two equal-side ticks, plus the right-angle square when a 90° angle is given
      if (q.expression.startsWith('BC = CA')) await expect(fig.locator('svg path.mark')).toHaveCount(/= 90°/.test(q.expression) ? 3 : 2)
      if (/∠CBD/.test(q.expression)) expect(names).toContain('D')
      // the screen-reader text describes the drawing without giving the answer away
      await expect(fig.locator('svg')).toHaveAttribute('aria-label', /.+/)
    }
    await answerQuestion(page, q, { answer: solve('triangle_angle_sum', q) })
    await expect(page.locator('.feedback')).toHaveClass(/fb-ok/)
    await nextQuestion(page)
    if (i < feed.total - 1) await expect(page.locator('.feedback')).toHaveCount(0)
  }
  await expect(page.locator('.results')).toBeVisible()
})
