import { test, expect } from '../../lib/fixtures'
import { skillId } from '../../lib/nav'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'

// Cycle 39: every lesson has an "In real life" card (docs/API.md "Lessons", cycle-39-contract.md).
// The optional "try it" keeps its answer hidden until "Show answer" (aria-expanded); axe finds
// nothing, and the page does not scroll sideways at 320 px.

test('lesson shows the "In real life" card, the disclosure reveals the answer, axe @full', async ({ page, loginAs, apiAs }, info) => {
  await loginAs('reallife')
  const id = await skillId(await apiAs('reallife'), 'add_within_100')
  await page.goto(`/lesson/${id}`)

  const card = page.getByTestId('real-life')
  await expect(card).toBeVisible()
  await expect(card.getByRole('heading', { name: 'In real life' })).toBeVisible()
  const items = card.getByTestId('real-life-item')
  expect(await items.count()).toBeGreaterThanOrEqual(1)
  expect(await items.count()).toBeLessThanOrEqual(2)
  await expect(items.first().locator('.rl-text')).not.toBeEmpty()

  // the answer stays hidden until "Show answer"
  const toggle = card.getByTestId('real-life-toggle').first()
  const answer = card.getByTestId('real-life-answer').first()
  await expect(toggle).toHaveAttribute('aria-expanded', 'false')
  await expect(answer).toBeHidden()
  const axe = new AxeAudit(page, info)
  await axe.scan('lesson, answer hidden')
  await toggle.click()
  await expect(toggle).toHaveAttribute('aria-expanded', 'true')
  await expect(answer).toBeVisible()
  await expect(answer).not.toBeEmpty()
  await axe.scan('lesson, answer shown')
  await toggle.click()
  await expect(answer).toBeHidden()

  // no sideways scroll at 320 px
  await page.setViewportSize({ width: 320, height: 700 })
  expect(await horizontalOverflow(page), 'sideways scroll at 320 px').toBeLessThanOrEqual(0)
  await axe.assertClean()
})
