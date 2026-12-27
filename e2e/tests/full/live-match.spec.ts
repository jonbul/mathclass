// Cycle 51: a whole Live Match with three browsers (docs/cycles/cycle-51-contract.md).
import type { Page } from '@playwright/test'
import { test, expect } from '../../lib/fixtures'
import { skillId } from '../../lib/nav'
import { solve, wrongAnswer, type Question } from '../../lib/solver'
import { runUser } from '../../lib/users'

const SKILL = 'before_after'
const ROUNDS = 5
type State = Record<string, any> & { phase: string; round: number | null; question: Question | null }

/** Every `state` the server sends to a page, over all its connections. */
class LiveFeed {
  states: State[] = []
  sockets = 0
  constructor(page: Page) {
    page.on('websocket', (ws) => {
      if (!/\/api\/live\/[A-Z0-9]{6}\/ws$/.test(new URL(ws.url()).pathname)) return
      this.sockets++
      ws.on('framereceived', ({ payload }) => {
        const m = JSON.parse(payload.toString())
        if (m.type === 'state') this.states.push(m)
      })
    })
  }
  async question(round: number): Promise<Question> {
    const find = () => this.states.find((s) => s.phase === 'question' && s.round === round)?.question
    await expect.poll(() => !!find(), { timeout: 20_000, message: `question ${round}` }).toBe(true)
    return find()!
  }
}

/** Answer the question on screen; Live Match gives the verdict in `live-message`, not in a panel. */
async function answer(page: Page, q: Question, text: string) {
  if (q.choices) await page.locator('.choices .choice').nth(q.choices.indexOf(text)).click()
  else {
    await page.locator('#live-answer').fill(text)
    await page.locator('#live-answer').press('Enter')
  }
}

test('live match: three players, five questions, results and play again @full', async ({ page, loginAs, pageAs, apiAs }) => {
  test.setTimeout(240_000)
  const sid = await skillId(await apiAs('live_a'), SKILL)
  const [aName, bName] = [runUser('live_a').username, runUser('live_b').username]
  await loginAs('live_a')
  const pb = await pageAs('live_b')
  const pc = await pageAs('live_c')
  const pages = [page, pb, pc]
  const feeds = pages.map((p) => new LiveFeed(p))

  // the host makes the room
  await page.goto('/live')
  await page.getByTestId('live-create').click()
  const form = page.getByTestId('live-settings')
  await form.locator(`[data-skill="${sid}"]`).check()
  await form.locator('input[type=radio][value="5"]').check()
  await form.locator('input[type=radio][value="quick"]').check()
  await form.getByTestId('live-accounts').check()
  await page.getByTestId('live-settings-submit').click()
  await expect(page).toHaveURL(/\/live\/[A-Z0-9]{6}$/)
  const link = new URL(page.url()).pathname
  await expect(page.getByTestId('live-code')).toHaveAttribute('data-code', link.slice(-6))
  await expect(page.getByTestId('live-qr')).toBeVisible()
  await expect(page.getByTestId('live-open-to')).toBeVisible()
  await expect(page.getByTestId('live-start')).toBeDisabled()

  // the others open the link: nobody is in before tapping "Join"
  for (const p of [pb, pc]) {
    await p.goto(link)
    await expect(p.getByTestId('live-preview')).toContainText(aName)
  }
  expect(feeds[1].sockets + feeds[2].sockets).toBe(0)
  for (const p of [pb, pc]) await p.getByTestId('live-join').click()
  await expect(page.getByTestId('live-players').locator('[data-player]')).toHaveCount(3)
  await expect(pb.getByTestId('live-start')).toHaveCount(0)
  await page.getByTestId('live-start').click()

  const points = [0, 0, 0]
  for (let round = 1; round <= ROUNDS; round++) {
    const qs = await Promise.all(feeds.map((f) => f.question(round)))
    expect(new Set(qs.map((q) => q.id)).size, 'everybody has the same question').toBe(1)
    const q = qs[0]
    const right = solve(SKILL, q)
    for (const p of pages) await expect(p.getByTestId('live-question')).toHaveAttribute('data-round', String(round))

    if (round === 2) {
      // a reload in the middle: straight back to the same question
      await pb.reload()
      await expect(pb.getByTestId('live-question')).toHaveAttribute('data-round', '2')
    }
    // C fails once, A is the first to get it right, B the second; C uses another try if there is one
    const said = (p: Page) => p.getByTestId('live-message')
    await answer(pc, q, wrongAnswer(SKILL, q))
    await expect(said(pc)).toHaveAttribute('data-kind', 'bad')
    await answer(page, q, right)
    await expect(said(page)).toHaveAttribute('data-kind', 'ok')
    await expect(page.getByTestId('live-answer')).toHaveCount(0)
    if (!q.choices) {
      // the news of A's answer must not touch what C is typing
      await pc.locator('#live-answer').fill('1')
      await expect(pc.getByTestId('live-sub')).toContainText('1')
      await expect(pc.locator('#live-answer')).toHaveValue('1')
    }
    await answer(pb, q, right)
    points[0] += 5
    points[1] += 3
    if (!q.choices) {
      await expect(said(pb)).toHaveAttribute('data-kind', 'ok')
      await answer(pc, q, right)
      points[2] += 2
    }
    for (const [i, p] of pages.entries()) {
      await expect(p.getByTestId('live-reveal')).toHaveAttribute('data-round', String(round), { timeout: 15_000 })
      await expect(p.getByTestId('live-gained')).toHaveAttribute('data-points', String([5, 3, q.choices ? 0 : 2][i]))
    }
  }

  // the results: the winner for everybody, the own points only for oneself
  for (const p of pages) await expect(p.getByTestId('live-winner')).toBeVisible({ timeout: 15_000 })
  await expect(pb.getByTestId('live-winner')).toContainText(aName)
  await expect(pc.getByTestId('live-winner')).toContainText(aName)
  await expect(page.getByTestId('live-mine')).toContainText(String(points[0]))
  await expect(pb.getByTestId('live-mine')).toContainText(String(points[1]))
  await expect(pc.getByTestId('live-top').locator('[data-position="2"]')).toContainText(bName)
  const last = feeds.map((f) => f.states[f.states.length - 1])
  expect(last.map((s) => s.me.score)).toEqual(points)

  // nothing on the wire told the answer early
  for (const s of feeds.flatMap((f) => f.states)) {
    if (s.phase === 'question') expect([s.answer, s.explanation, s.round_first]).toEqual([null, null, null])
  }

  // the same group again
  await expect(pb.getByTestId('live-again')).toHaveCount(0)
  await page.getByTestId('live-again').click()
  for (const p of pages) await expect(p.getByTestId('live-lobby')).toBeVisible()
  await pc.getByTestId('live-leave').click()
  await expect(pc).toHaveURL(/\/live$/)
  await expect(page.getByTestId('live-players').locator('[data-player]')).toHaveCount(2)
})
