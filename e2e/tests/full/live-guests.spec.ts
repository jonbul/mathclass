// Cycle 52: a Live Match with a host with an account and two people without one, in clean browsers
// (docs/cycles/cycle-52-contract.md). Nothing that says who anybody is may reach a guest.
import type { Page } from '@playwright/test'
import { test, expect } from '../../lib/fixtures'
import { skillId } from '../../lib/nav'
import { solve, type Question } from '../../lib/solver'
import { runUser } from '../../lib/users'

const SKILL = 'before_after'
const ROUNDS = 5
type State = Record<string, any> & { phase: string; round: number | null; question: Question | null }

/** Every frame a page gets from the room, as text and as `state`. */
class LiveFeed {
  frames: string[] = []
  states: State[] = []
  sockets = 0
  constructor(page: Page) {
    page.on('websocket', (ws) => {
      if (!/\/api\/live\/[A-Z0-9]{6}\/ws$/.test(new URL(ws.url()).pathname)) return
      this.sockets++
      ws.on('framereceived', ({ payload }) => {
        const text = payload.toString()
        this.frames.push(text)
        const m = JSON.parse(text)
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
async function answer(page: Page, q: Question, text: string) {
  if (q.choices) await page.locator('.choices .choice').nth(q.choices.indexOf(text)).click()
  else {
    await page.locator('#live-answer').fill(text)
    await page.locator('#live-answer').press('Enter')
  }
}
/** Bodies of the API answers a page gets. */
function apiTexts(page: Page): { path: string; text: string }[] {
  const seen: { path: string; text: string }[] = []
  page.on('response', async (r) => {
    const path = new URL(r.url()).pathname
    if (path.startsWith('/api/')) seen.push({ path, text: await r.text().catch(() => '') })
  })
  return seen
}

test('live match without an account: two guests, a whole match, no names @full', async ({ page, loginAs, pageAs, apiAs }) => {
  test.setTimeout(240_000)
  const sid = await skillId(await apiAs('live_host'), SKILL)
  const host = runUser('live_host')
  await loginAs('live_host')
  const [g2, g3] = [await pageAs(null), await pageAs(null)]
  const guests = [g2, g3]
  const pages = [page, ...guests]
  const feeds = pages.map((p) => new LiveFeed(p))
  const rest = guests.map(apiTexts)

  // the host makes a room open to everybody
  await page.goto('/live')
  await page.getByTestId('live-create').click()
  const form = page.getByTestId('live-settings')
  await form.locator(`[data-skill="${sid}"]`).check()
  await form.locator('input[type=radio][value="5"]').check()
  await form.locator('input[type=radio][value="quick"]').check()
  await expect(form.getByTestId('live-guests')).toBeChecked()
  await page.getByTestId('live-settings-submit').click()
  await expect(page).toHaveURL(/\/live\/[A-Z0-9]{6}$/)
  const link = new URL(page.url()).pathname
  await expect(page.getByTestId('live-you-are')).toContainText('P1')
  await expect(page.getByTestId('live-lock-reminder')).toBeVisible()

  // the link shows the room without a session, and joins only after tapping
  for (const [i, p] of guests.entries()) {
    await p.goto(link)
    await expect(p.getByTestId('live-preview')).toBeVisible()
    await expect(p.getByTestId('live-login')).toHaveAttribute('href', `/login?redirect=${link}`)
    expect(feeds[i + 1].sockets).toBe(0)
    await p.getByTestId('live-play-guest').click()
    await expect(p.getByTestId('live-you-are')).toContainText(`P${i + 2}`)
  }
  await expect(page.getByTestId('live-players').locator('[data-player]')).toHaveCount(3)
  await expect(page.getByTestId('live-guest-tag')).toHaveCount(2)
  await expect(g2.getByTestId('live-start')).toHaveCount(0)

  // everybody is in: nobody else
  await page.getByTestId('live-lock').click()
  await expect(page.getByTestId('live-lock-reminder')).toHaveCount(0)
  const late = await pageAs(null)
  await late.goto(link)
  await expect(late.getByTestId('live-closed')).toHaveAttribute('data-close', '4007')
  await page.getByTestId('live-start').click()

  for (let round = 1; round <= ROUNDS; round++) {
    const qs = await Promise.all(feeds.map((f) => f.question(round)))
    expect(new Set(qs.map((q) => q.id)).size, 'everybody has the same question').toBe(1)
    const right = solve(SKILL, qs[0])
    for (const p of pages) await expect(p.getByTestId('live-question')).toHaveAttribute('data-round', String(round))
    if (round === 2) {
      // a reload in the middle: straight back, still the same number
      await g3.reload()
      await expect(g3.getByTestId('live-question')).toHaveAttribute('data-round', '2')
      await expect(g3.getByTestId('live-you-are')).toContainText('P3')
    }
    // P2 first, then P3, then the host
    for (const p of [g2, g3, page]) {
      await answer(p, qs[0], right)
      // (the last answer ends the round at once)
      if (p !== page) await expect(p.getByTestId('live-message')).toHaveAttribute('data-kind', 'ok')
    }
    for (const [i, p] of [g2, g3, page].entries()) {
      await expect(p.getByTestId('live-reveal')).toHaveAttribute('data-round', String(round), { timeout: 15_000 })
      await expect(p.getByTestId('live-gained')).toHaveAttribute('data-points', String([5, 3, 2][i]))
    }
  }

  // the end: a number wins, and only the guests are offered an account
  for (const p of pages) await expect(p.getByTestId('live-winner')).toBeVisible({ timeout: 15_000 })
  await expect(page.getByTestId('live-winner')).toContainText('P2')
  await expect(g3.getByTestId('live-winner')).toContainText('P2')
  for (const p of guests) await expect(p.getByTestId('live-account')).toBeVisible()
  await expect(page.getByTestId('live-account')).toHaveCount(0)

  // nothing that says who the host is, in the sockets of anybody nor in the guests' requests
  const secrets = [host.username, host.email]
  for (const [i, f] of feeds.entries()) {
    expect(f.frames.length).toBeGreaterThan(ROUNDS * 3)
    for (const text of f.frames) for (const s of secrets) expect(text.toLowerCase().includes(s.toLowerCase()), `socket ${i + 1}: ${text.slice(0, 200)}`).toBe(false)
    for (const s of f.states) {
      const people = [...(s.players ?? []), ...(s.top ?? []), s.me]
      for (const x of people) {
        expect(x.name).toBe(`P${x.id}`)
        expect(x.avatar ?? null).toBeNull()
      }
    }
  }
  for (const seen of rest) {
    for (const { path, text } of seen) {
      for (const s of secrets) expect(text.toLowerCase().includes(s.toLowerCase()), path).toBe(false)
      expect(path).toMatch(/^\/api\/(health|auth\/me|live\/[A-Z0-9]{6}(\/guest)?)$/)
    }
  }

  // the browser of a guest keeps one cookie, only for the rooms
  const cookies = (await g2.context().cookies()).filter((c) => c.name.startsWith('mc_'))
  expect(cookies.map((c) => [c.name, c.path, c.httpOnly, c.secure, c.sameSite])).toEqual([['mc_guest', `/api${link}`, true, true, 'Lax']])

  // the same group again, and leaving goes home, not to the login
  await page.getByTestId('live-again').click()
  for (const p of pages) await expect(p.getByTestId('live-lobby')).toBeVisible()
  await g3.getByTestId('live-leave').click()
  await expect(g3).toHaveURL(/\/$/)
  await expect(page.getByTestId('live-players').locator('[data-player]')).toHaveCount(2)
})

test('a room without guests looks like any unknown code without a session @full', async ({ pageAs }) => {
  const p = await pageAs(null)
  await p.goto('/live/ZZZ234')
  await expect(p).toHaveURL(/\/login\?redirect=\/live\/ZZZ234&account=live$/)
  await expect(p.getByTestId('live-need-account')).toBeVisible()
})
