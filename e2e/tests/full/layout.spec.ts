import { test, expect } from '../../lib/fixtures'
import { answerQuestion, nextQuestion, QuestionFeed } from '../../lib/play'
import { openPractice, settled, skillId } from '../../lib/nav'
import { horizontalOverflow } from '../../lib/a11y'
import { BASE_URL, type World } from '../../lib/api'
import { freshUsername, runPassword } from '../../lib/users'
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
  // The question card plays a 0.3s bounce-in (a transform: the layout never moves, but the button's box
  // does for a moment). Let every animation and the fit-to-width pass settle, then scroll the whole button
  // into view and measure; scroll again on each poll so one late frame cannot fail the check.
  await page.evaluate(async () => {
    await Promise.all(document.getAnimations().filter((a) => a.effect?.getComputedTiming().iterations !== Infinity).map((a) => a.finished.catch(() => undefined)))
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))
  })
  const vh = page.viewportSize()!.height
  let last = 'never measured'
  const fits = async () => {
    // short timeout: a button that left the page counts as "not measured", not as a 15s hang
    const info = await btn
      .evaluate((el) => {
        el.scrollIntoView({ block: 'nearest' })
        const r = el.getBoundingClientRect()
        return { y: r.y, h: r.height, scrollY: window.scrollY, max: document.documentElement.scrollHeight - innerHeight }
      }, undefined, { timeout: 1000 })
      .catch((e: Error) => ({ error: e.message.split('\n')[0] }))
    last = JSON.stringify(info)
    return 'y' in info && info.y >= -2 && info.y + info.h <= vh + 2
  }
  let ok = false
  try {
    await expect.poll(fits, { timeout: 5000, intervals: [100, 200, 400] }).toBe(true)
    ok = true
  } catch {
    /* reported below, with the last measured box (expect.poll's message is built before polling) */
  }
  expect(ok, `${what}: action button inside the ${vh}px screen after scrolling (last box ${last})`).toBe(true)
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

// Cycle 32 (QA of world 16): set-valued match items wrap inside their column, long set definitions
// never scroll their box, matrix entries stay whole, the header fits and the castle's scenery is
// never cut in half or sitting on a label — down to the 320px phone.
for (const [w, h] of [[320, 568], [360, 640], [390, 844]] as const) {
  test(`sets_venn session fits at ${w}x${h}: match items wrap, set lines never scroll @full`, async ({ page, loginAs, apiAs }) => {
    await page.setViewportSize({ width: w, height: h })
    await loginAs('layout')
    const api = await apiAs('layout')
    const feed = new QuestionFeed(page)
    await openPractice(page, await skillId(api, 'sets_venn'))
    const first = await feed.next()
    for (let i = 0; i < feed.total; i++) {
      const q = i === 0 ? first : await feed.next()
      await expectFits(page, `sets_venn ${q.kind} ${i + 1}`)
      // nothing inside a match item or a set line is cut at the right edge of its box
      const cut = await page.evaluate(() =>
        Array.from(document.querySelectorAll('.qcard .mt-item, .qcard .choice, .qcard .m-expr-box')).flatMap((el) => {
          const box = el.getBoundingClientRect()
          return Array.from(el.querySelectorAll('.mt-val *, .m-line, .m-piece, .m-unit')).filter((c) => c.getBoundingClientRect().right > box.right + 1).map((c) => `${el.className}: ${c.className} ${Math.round(c.getBoundingClientRect().right)} > ${Math.round(box.right)}`)
        }),
      )
      expect(cut, `question ${i + 1} (${q.kind}) at ${w}px`).toEqual([])
      await actionButtonReachable(page, `sets_venn ${i + 1}`)
      await answerQuestion(page, q, { answer: q.kind === 'match' || q.kind === 'order' || q.kind === 'number_line' ? undefined : solved('sets_venn', q) })
      await expectFits(page, `sets_venn feedback ${i + 1}`)
      await nextQuestion(page)
      // the feed already holds the next question: wait until the page shows it, or the checks above
      // measure the old feedback (whose Next button then vanishes mid-measure on a choice question)
      if (i < feed.total - 1) await expect(page.locator('.feedback')).toHaveCount(0)
    }
  })
}

// Cycle 37: triangle_angle_sum draws a triangle with vertex letters, equal-side ticks, an exterior ray and
// "?" marks; the expressions are long (`∠A = x, ∠B = 2x, ∠C = x + 20, x = ?`). A whole session fits at 320.
test('triangle_angle_sum session fits at 320x568: figure inside the card, expressions never cut @full', async ({ page, loginAs, apiAs }) => {
  await page.setViewportSize({ width: 320, height: 568 })
  await loginAs('layout')
  const api = await apiAs('layout')
  const feed = new QuestionFeed(page)
  await openPractice(page, await skillId(api, 'triangle_angle_sum'))
  const first = await feed.next()
  for (let i = 0; i < feed.total; i++) {
    const q = i === 0 ? first : await feed.next()
    await expectFits(page, `triangle_angle_sum ${q.kind} ${i + 1}`)
    const fig = page.locator('.qcard [data-testid="figure"] svg').first()
    if (await fig.count()) {
      const box = (await fig.boundingBox())!
      expect(box.x, `figure ${i + 1} left edge`).toBeGreaterThanOrEqual(0)
      expect(box.x + box.width, `figure ${i + 1} right edge`).toBeLessThanOrEqual(320)
    }
    await actionButtonReachable(page, `triangle_angle_sum ${i + 1}`)
    await answerQuestion(page, q, { answer: solved('triangle_angle_sum', q) })
    await expectFits(page, `triangle_angle_sum feedback ${i + 1}`)
    await nextQuestion(page)
    if (i < feed.total - 1) await expect(page.locator('.feedback')).toHaveCount(0)
  }
})

test('matrix entries stay whole at 320px (-7/32, -31/52) and 1/0 is refused with its own message @full', async ({ page, loginAs, apiAs }) => {
  await page.setViewportSize({ width: 320, height: 568 })
  await loginAs('layout')
  const api = await apiAs('layout')
  const feed = new QuestionFeed(page)
  await openPractice(page, await skillId(api, 'matrix_operations'))
  const first = await feed.next()
  let found = false
  for (let i = 0; i < feed.total && !found; i++) {
    const q: any = i === 0 ? first : await feed.next()
    if (q.input !== 'matrix') {
      await answerQuestion(page, q, { correct: false })
      await nextQuestion(page)
      continue
    }
    found = true
    const cells = page.locator('input.mx-cell')
    const n = await cells.count()
    for (let k = 0; k < n; k++) await cells.nth(k).fill(['-31/52', '-7/32', '12/5', '-9'][k % 4])
    const clipped = await page.evaluate(() => Array.from(document.querySelectorAll('input.mx-cell')).filter((c) => c.scrollWidth > c.clientWidth + 1).map((c) => `${(c as HTMLInputElement).value} ${c.scrollWidth}>${c.clientWidth}`))
    expect(clipped, 'every typed entry is fully visible').toEqual([])
    await expectFits(page, 'matrix grid')
    // a zero denominator is refused in the box, before anything is sent
    await cells.nth(0).fill('1/0')
    await cells.nth(0).press('Enter')
    await expect(page.locator('.hint.warn')).toContainText('divides by zero')
    await expect(page.locator('.feedback')).toHaveCount(0)
  }
  expect(found, 'a matrix_operations session has a matrix-input question').toBe(true)
})

test('the app header fits at 320px, log out stays reachable by name @full', async ({ page, loginAs }) => {
  await page.setViewportSize({ width: 320, height: 568 })
  await loginAs('layout')
  await page.goto('/learn')
  const info = await page.evaluate(() => {
    const b = document.querySelector('[data-testid="logout"]')!.getBoundingClientRect()
    return { doc: document.documentElement.scrollWidth, inner: document.querySelector('.header-inner')!.scrollWidth, right: b.right, width: b.width }
  })
  expect(info.doc).toBeLessThanOrEqual(320)
  expect(info.inner).toBeLessThanOrEqual(320)
  expect(info.right).toBeLessThanOrEqual(320)
  expect(info.width).toBeGreaterThanOrEqual(44)
  await expect(page.getByRole('button', { name: 'Log out' })).toBeVisible()
})

// Cycle 34: the same scenery rules on the long map (picked on the account) and on one world's own
// map (`/learn/world/<key>`, opened from its planet; from 900px as wide as a long-map column).
async function registerFresh(page: Page, tag: string) {
  const username = freshUsername(tag)
  const reg = await page.request.post(`${BASE_URL}/api/auth/register`, { data: { email: `${username}@example.com`, username, password: runPassword(), age: { group: '14plus' }, locale: 'en' } })
  expect(reg.status(), await reg.text()).toBe(201)
}
for (const w of [360, 1024, 1280]) for (const where of ['long map', 'world map'] as const) {
  test(`castle ${where} at ${w}px: no sprite cut by the map's edge or lying on a label or button @full`, async ({ page, loginAs }) => {
    await page.setViewportSize({ width: w, height: 800 })
    if (where === 'long map') {
      await registerFresh(page, `cst${w}`)
      // cycle 34: planets are the default for everyone; pick the long map like the "Map" switch
      expect((await page.request.patch(`${BASE_URL}/api/me`, { data: { learn_view: 'map' } })).status()).toBe(200)
      await page.goto('/learn')
      await expect(page.locator('section.world').first()).toBeVisible()
      await expect(page.getByTestId('planets')).toHaveCount(0)
    } else {
      await loginAs('layout')
      await page.goto('/learn/world/logic_matrices')
      await expect(page.locator('section.world')).toHaveCount(1)
    }
    const world = page.locator('.world').filter({ has: page.locator('.sc-castle') }).first()
    await world.scrollIntoViewIfNeeded()
    const bad = await world.evaluate((el) => {
      const map = el.querySelector('.map')!.getBoundingClientRect()
      const blockers = Array.from(el.querySelectorAll('.node-label, .node')).map((n) => n.getBoundingClientRect()).filter((r) => r.width)
      const out: string[] = []
      for (const g of Array.from(el.querySelectorAll('svg.scenery g[class^="m-"]'))) {
        if (!g.getAttribute('transform')?.startsWith('translate')) continue
        const r = g.getBoundingClientRect()
        if (!r.width || r.width > 150) continue
        const inside = r.left >= map.left - 0.5 && r.right <= map.right + 0.5
        const outside = r.right <= map.left + 0.5 || r.left >= map.right - 0.5
        if (!inside && !outside) out.push(`${g.getAttribute('class')} cut by the map edge (${Math.round(r.left - map.left)}..${Math.round(r.right - map.left)} of ${Math.round(map.width)})`)
        if (inside) for (const b of blockers) if (r.left < b.right && r.right > b.left && r.top < b.bottom && r.bottom > b.top) out.push(`${g.getAttribute('class')} lies on a node, label or button`)
      }
      return out
    })
    expect(bad).toEqual([])
  })
}

// Cycle 32: /profile scrolled sideways at 320px for the longer languages (eu, gl: 333 / 330px). Every
// main page, in the languages with the longest words, must fit the 320px screen.
for (const role of ['layout', 'i18n_eu', 'i18n_gl', 'i18n_ca']) {
  test(`main pages never scroll sideways at 320px (${role}) @full`, async ({ page, loginAs }) => {
    await page.setViewportSize({ width: 320, height: 568 })
    await loginAs(role)
    const wide: string[] = []
    for (const path of ['/learn', '/learn/world/numbers', '/learn/world/logic_matrices', '/profile', '/badges', '/leaderboard', '/friends', '/duels', '/mistakes', '/daily', '/suggestions', '/change-password', '/privacy', '/exam/numbers']) {
      await page.goto(path)
      await page.waitForLoadState('networkidle')
      const w = await page.evaluate(() => document.documentElement.scrollWidth)
      if (w > 320) {
        const culprits = await page.evaluate(() =>
          Array.from(document.querySelectorAll('body *'))
            .filter((e) => !(e instanceof SVGElement) && e.getBoundingClientRect().right > 321 && getComputedStyle(e).position !== 'fixed')
            .slice(0, 4)
            .map((e) => `${e.tagName}.${e.className}`),
        )
        wide.push(`${path} ${w}px: ${culprits.join(', ')}`)
      }
    }
    expect(wide).toEqual([])
  })
}

test('a long equation in review prose breaks instead of being cut at 360px @full', async ({ page, loginAs, apiAs }) => {
  await page.setViewportSize({ width: 360, height: 640 })
  await loginAs('layout')
  const api = await apiAs('layout')
  const feed = new QuestionFeed(page)
  await openPractice(page, await skillId(api, 'sets_venn'))
  await feed.next()
  for (let i = 0; i < feed.total; i++) {
    if (i > 0) await feed.next()
    await answerQuestion(page, feed.questions[i], { correct: false })
    await nextQuestion(page)
  }
  await expect(page.locator('.results')).toBeVisible()
  const cut = await page.evaluate(() =>
    Array.from(document.querySelectorAll('.m-unit, .m-unit-wrap, .m-text'))
      .filter((e) => e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline')
      .map((e) => `${e.className}: ${e.textContent?.slice(0, 40)}`),
  )
  expect(cut, 'no prose unit hides text at its right edge').toEqual([])
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360)
})

// Cycle 33 QA: /learn for a pupil with a few skills played scrolled sideways at 320 (+69px) and 360
// (+29px): the map scenery SVGs are 600px wide and must stay clipped inside their map.
for (const w of [320, 360]) {
  test(`/learn with progress never scrolls sideways at ${w}px @full`, async ({ page }) => {
    await page.setViewportSize({ width: w, height: 740 })
    const username = freshUsername('lrn')
    const reg = await page.request.post(`${BASE_URL}/api/auth/register`, { data: { email: `${username}@example.com`, username, password: runPassword(), age: { group: '14plus' }, locale: 'en' } })
    expect(reg.status(), await reg.text()).toBe(201)
    const cur = (await (await page.request.get(`${BASE_URL}/api/curriculum`)).json()) as { worlds: World[] }
    const skills = cur.worlds.flatMap((s) => s.skills).filter((s) => s.unlocked).slice(0, 3)
    for (const s of skills) {
      const st = await (await page.request.post(`${BASE_URL}/api/skills/${s.id}/sessions`, { data: {} })).json()
      for (let i = 0; i < st.questions.length; i++) {
        const q = st.questions[i]
        let ans: string | undefined
        try { ans = solveSkill(s.key, q) } catch { /* the answer helper below */ }
        await page.request.post(`${BASE_URL}/api/sessions/${st.session_id}/answer`, { data: { question_id: q.id, answer: ans ?? '0', question_index: i } })
      }
      await page.request.post(`${BASE_URL}/api/sessions/${st.session_id}/finish`, { data: {} })
    }
    // the long map (cycle 34: planets are the default; this test is about the map's scenery)
    expect((await page.request.patch(`${BASE_URL}/api/me`, { data: { learn_view: 'map' } })).status()).toBe(200)
    await page.goto('/learn')
    await expect(page.getByTestId('scenery').first()).toBeAttached()
    await settled(page)
    expect(await horizontalOverflow(page), `no sideways scroll at ${w}px`).toBeLessThanOrEqual(0)
  })
}
