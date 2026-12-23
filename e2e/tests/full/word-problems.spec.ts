import { test, expect } from '../../lib/fixtures'
import { answerQuestion, nextQuestion, QuestionFeed } from '../../lib/play'
import { openPractice, settled, skillId } from '../../lib/nav'
import { horizontalOverflow } from '../../lib/a11y'
import { solve } from '../../lib/solver'

// Cycle 45: everyday word problems. The question is a story (no expression): it must be readable on a
// phone with the answer box (or the calculations to choose from) on the first screen, every question is
// solved by lib/solver from the English story alone, and a session never tells the same story twice.

for (const [skill, role, width, height] of [
  ['problems_add_sub', 'stories', 1280, 800],
  ['problems_equations', 'stories', 412, 915],
  ['problems_fractions', 'layout', 320, 568],
  ['problems_geometry', 'layout', 320, 640],
] as const) {
  test(`${skill}: a session at ${width}px, solved from the stories @full`, async ({ page, loginAs, apiAs }) => {
    await page.setViewportSize({ width, height })
    await loginAs(role)
    const api = await apiAs(role)
    const feed = new QuestionFeed(page)
    await openPractice(page, await skillId(api, skill))
    const first = await feed.next()
    const shapes = new Set<string>()
    for (let i = 0; i < feed.total; i++) {
      const q: any = i === 0 ? first : await feed.next()
      expect(q.expression).toBe('')
      shapes.add(q.prompt.en.replace(/\d+/g, '#'))
      await settled(page)
      const story = page.locator('.qcard h1.prompt.story')
      await expect(story).toBeVisible()
      await expect(page.locator('.qcard .expression')).toHaveCount(0)
      expect(await horizontalOverflow(page), `question ${i + 1}`).toBeLessThanOrEqual(1)
      // the first thing to touch starts on the same screen as the story
      const box = (await page.locator('.qcard .choice, .qcard .answer-input').first().boundingBox())!
      const top = (await story.boundingBox())!.y
      const header = await page.evaluate(() => Math.max(0, document.querySelector('.header')?.getBoundingClientRect().bottom ?? 0))
      expect(top, `start of the story ${i + 1}`).toBeGreaterThanOrEqual(header)
      expect(box.y + 40, `answer of question ${i + 1}: ${q.prompt.en}`).toBeLessThanOrEqual(height)
      await answerQuestion(page, q, { answer: solve(skill, q) })
      await expect(page.locator('.feedback')).toHaveClass(/fb-ok/)
      await nextQuestion(page)
      if (i < feed.total - 1) await expect(page.locator('.feedback')).toHaveCount(0)
    }
    expect(shapes.size, 'every story is different').toBe(feed.total)
    await expect(page.locator('.results')).toBeVisible()
  })
}
