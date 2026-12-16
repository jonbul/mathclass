import { test, expect } from '../../lib/fixtures'
import { answerQuestion, nextQuestion, QuestionFeed } from '../../lib/play'
import { openPractice, skillId } from '../../lib/nav'
import type { Page } from '@playwright/test'
import { solve as solveSkill } from '../../lib/solver'

/** The independent solver's answer for a skill's question (undefined when it cannot say). */
function solved(skill: string, q: unknown): string | undefined {
  try {
    return solveSkill(skill, q as never)
  } catch {
    return undefined
  }
}

// Cycle 31: a time_clock session (match with "8:05 + 30 min" items, typed times with a clock, ...)
// played through to the end at 360x640 — the owner's phone size — must never get stuck on an
// answered question, never clip or overflow, and keep Check / Next reachable.

/** Nothing wider than the screen, nothing cut at the sides, the action button reachable. */
async function expectFits(page: Page, what: string) {
  const vw = page.viewportSize()!.width
  const over = await page.evaluate((w) => {
    const bad: string[] = []
    if (document.documentElement.scrollWidth > w + 1) bad.push(`page scrolls sideways (${document.documentElement.scrollWidth} > ${w})`)
    for (const el of Array.from(document.querySelectorAll('.qcard .mt-item, .qcard .choice, .qcard .key, .qcard .expression, .qcard .nl-area'))) {
      const r = el.getBoundingClientRect()
      if (r.width && (r.left < -1 || r.right > w + 1)) bad.push(`${el.className} ${Math.round(r.left)}..${Math.round(r.right)}`)
    }
    // an expression never hides part of itself under the sideways-scroll fade (QA findings: 12-square bar, "19, 25, …, ?")
    for (const el of Array.from(document.querySelectorAll('.qcard .m-expr-box'))) {
      if (el.scrollWidth > el.clientWidth + 1) bad.push(`expression scrolls sideways: ${el.textContent}`)
    }
    // a match item's number and unit stay together: no line of text may end right before "min"
    for (const el of Array.from(document.querySelectorAll('.mt-val'))) {
      if (/\s$/.test(el.textContent ?? '')) bad.push('item ends with a space')
    }
    return bad
  }, vw)
  expect(over, `${what}: layout at ${vw}px`).toEqual([])
}

async function actionButtonReachable(page: Page, what: string) {
  const btn = page.locator('[data-testid="ia-check"], button.check, .feedback button.btn-lg').first()
  // choice questions are answered by tapping a choice: no action button before the feedback
  if ((await btn.count()) === 0) return
  // bring the whole button into view (Playwright's own scrollIntoViewIfNeeded accepts a half-visible one)
  await btn.evaluate((el) => el.scrollIntoView({ block: 'nearest' }))
  await page.waitForTimeout(150)
  const box = await btn.boundingBox()
  const vh = page.viewportSize()!.height
  expect(box, `${what}: action button has a box`).not.toBeNull()
  const info = await page.evaluate(() => ({ y: window.scrollY, max: document.documentElement.scrollHeight - innerHeight, fixed: Array.from(document.querySelectorAll('*')).filter((e) => getComputedStyle(e).position === 'fixed' && e.getBoundingClientRect().height > 0).map((e) => `${e.tagName}.${e.className}:${Math.round(e.getBoundingClientRect().top)}`) }))
  expect(box!.y >= -2 && box!.y + box!.height <= vh + 2, `${what}: action button inside the ${vh}px screen after scrolling: box ${JSON.stringify(box)} ${JSON.stringify(info)}`).toBe(true)
}

test('time_clock session through a match question to the next question at 360px @full', async ({ page, loginAs, apiAs }) => {
  await page.setViewportSize({ width: 360, height: 640 })
  await loginAs('layout')
  const api = await apiAs('layout')
  const feed = new QuestionFeed(page)
  await openPractice(page, await skillId(api, 'time_clock'))
  const first = await feed.next()
  const total = feed.total
  let sawMatch = false
  for (let i = 0; i < total; i++) {
    const q = i === 0 ? first : await feed.next()
    await expectFits(page, `question ${i + 1} (${q.kind})`)
    await actionButtonReachable(page, `question ${i + 1} (${q.kind})`)
    await answerQuestion(page, q, { answer: q.kind === 'match' || q.kind === 'order' || q.kind === 'number_line' ? undefined : solved('time_clock', q) })
    // the answered question shows its feedback (never the same question again)
    await expect(page.locator('.feedback')).toBeVisible()
    if (q.kind === 'match') {
      sawMatch = true
      await expect(page.getByTestId('ia-check')).toHaveCount(0)
    }
    await expectFits(page, `feedback ${i + 1}`)
    await nextQuestion(page)
    if (i < total - 1) {
      await expect(page.locator('.feedback')).toHaveCount(0)
    }
  }
  await expect(page.locator('.results')).toBeVisible()
  test.info().annotations.push({ type: 'note', description: sawMatch ? 'a match question was played' : 'this session had no match question' })
})

for (const [w, h] of [[320, 568], [375, 640]] as const) {
  test(`question kinds fit at ${w}x${h} @full`, async ({ page, loginAs, apiAs }) => {
    await page.setViewportSize({ width: w, height: h })
    await loginAs('layout')
    const api = await apiAs('layout')
    for (const key of ['time_clock', 'count_to_20', 'compare_numbers', 'times_tables_2_5_10', 'sequences', 'fraction_of_shape', 'money_change']) {
      const feed = new QuestionFeed(page)
      await openPractice(page, await skillId(api, key))
      const first = await feed.next()
      for (let i = 0; i < (['sequences', 'fraction_of_shape', 'money_change', 'time_clock'].includes(key) ? feed.total : Math.min(feed.total, 4)); i++) {
        const q = i === 0 ? first : await feed.next()
        await expectFits(page, `${key} ${q.kind}`)
        await answerQuestion(page, q, { answer: q.kind === 'match' || q.kind === 'order' || q.kind === 'number_line' ? undefined : solved(key, q) })
        await nextQuestion(page)
      }
    }
  })
}

test('number line: the value shows above the thumb while it is placed @full', async ({ page, loginAs, apiAs }) => {
  await page.setViewportSize({ width: 360, height: 640 })
  await loginAs('layout')
  const api = await apiAs('layout')
  const feed = new QuestionFeed(page)
  await openPractice(page, await skillId(api, 'count_to_20'))
  let q = await feed.next()
  let i = 0
  // play until the session shows a number line
  while (q.kind !== 'number_line' && i < feed.total - 1) {
    await answerQuestion(page, q)
    await nextQuestion(page)
    q = await feed.next()
    i++
  }
  test.skip(q.kind !== 'number_line', 'this session had no number line question')
  const thumb = page.getByTestId('nl-thumb')
  await thumb.focus()
  await page.keyboard.press('End')
  const bubble = page.getByTestId('nl-bubble')
  await expect(bubble).toBeVisible()
  const t = (await thumb.boundingBox())!
  const b = (await bubble.boundingBox())!
  // above the thumb (a finger on it cannot cover it), fully on screen
  expect(b.y + b.height).toBeLessThanOrEqual(t.y + 1)
  expect(b.x).toBeGreaterThanOrEqual(0)
  expect(b.x + b.width).toBeLessThanOrEqual(360)
  // still announced: the slider carries the value text
  await expect(thumb).toHaveAttribute('aria-valuetext', /.+/)
  await expect(bubble).toHaveAttribute('aria-hidden', 'true')
})
