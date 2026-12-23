// Drive question screens (practice, mistakes, daily, duel, exam) through the real UI.
import { expect, type Page, type Response } from '@playwright/test'
import { solve, solveMatch, solveNumberLine, solveOrder, ticks, type Q } from './answers'

export type Mode = 'tap' | 'keyboard'

const QUESTION_SOURCES = [
  /\/api\/skills\/\d+\/sessions$/,
  /\/api\/mistakes\/start$/,
  /\/api\/daily-challenge\/start$/,
  /\/api\/duels\/[^/]+\/start$/,
  /\/api\/worlds\/[^/]+\/exam\/start$/,
]

/**
 * Records the questions the API sends to the page (in order), so tests can answer them with the
 * independent finder in answers.ts. Call before the action that starts the session.
 */
export class QuestionFeed {
  questions: Q[] = []
  /** Raw JSON bodies of the start responses (e.g. to compare duel questions between players). */
  bodies: any[] = []
  private pos = 0
  private pending: Promise<void>[] = []

  private page: Page
  constructor(page: Page) {
    this.page = page
    page.on('response', (r) => this.pending.push(this.onResponse(r)))
  }

  private async onResponse(r: Response) {
    if (r.request().method() !== 'POST' || !r.ok()) return
    if (!QUESTION_SOURCES.some((re) => re.test(new URL(r.url()).pathname))) return
    try {
      const body = await r.json()
      if (Array.isArray(body?.questions)) {
        this.bodies.push(body)
        this.questions = body.questions
        this.pos = 0
      }
    } catch {
      /* page navigated away */
    }
  }

  /** The next question of the current session (waits for the start response if needed). */
  async next(): Promise<Q> {
    await expect.poll(async () => {
      await Promise.all(this.pending)
      return this.questions.length > this.pos
    }, { timeout: 15_000, message: 'waiting for the session questions from the API' }).toBe(true)
    return this.questions[this.pos++]
  }

  get total() {
    return this.questions.length
  }
}

async function isCoarse(page: Page) {
  return page.evaluate(() => matchMedia('(pointer: coarse)').matches)
}

/** A well-formed but wrong answer (for mistakes). */
function wrongFor(q: Q, right: string | null): string {
  if (q.kind === 'choice' && q.choices) return q.choices.find((c) => c !== right) ?? q.choices[0]
  if (right !== null && /^-?\d+$/.test(right)) return String(Number(right) + 1)
  return '987'
}

export type AnswerOptions = { mode?: Mode; correct?: boolean; /** Typed / choice answer to use instead of the built-in finder's (e.g. from lib/solver.ts). */ answer?: string }

/**
 * Answer the question on screen. Returns whether the server said it was right.
 * correct=true (default) answers with the independent solution (falls back to an arbitrary
 * well-formed answer when the finder does not know the question; `solved` tells which).
 */
export async function answerQuestion(page: Page, q: Q, opts: AnswerOptions = {}) {
  const mode = opts.mode ?? 'tap'
  const wantRight = opts.correct ?? true
  const coarse = await isCoarse(page)
  const tap = async (sel: string | ReturnType<Page['locator']>) => {
    const loc = typeof sel === 'string' ? page.locator(sel) : sel
    if (coarse) await loc.tap()
    else await loc.click()
  }
  let solved = false
  await expect(page.locator('.qcard')).toBeVisible()

  if (q.kind === 'match') {
    let sol = opts.answer ? opts.answer.split(',').map(Number) : solveMatch(q)
    solved = !!sol
    sol = sol ?? q.match!.left.map((_, i) => i)
    if (!wantRight) [sol[0], sol[1]] = [sol[1], sol[0]]
    const check = page.getByTestId('ia-check')
    await expect(check).toBeDisabled()
    for (let i = 0; i < sol.length; i++) {
      if (mode === 'tap') {
        await tap(`[data-left="${i}"]`)
        await tap(`[data-right="${sol[i]}"]`)
      } else {
        await page.locator(`[data-left="${i}"]`).focus()
        await page.keyboard.press(i % 2 ? 'Space' : 'Enter')
        await page.locator(`[data-right="${sol[i]}"]`).focus()
        await page.keyboard.press(i % 2 ? 'Enter' : 'Space')
      }
    }
    await expect(check).toBeEnabled()
    if (mode === 'tap') await tap(check)
    else {
      await check.focus()
      await page.keyboard.press('Enter')
    }
  } else if (q.kind === 'order') {
    let target = solveOrder(q)
    solved = !!target
    target = target ?? q.order!.items.map((_, i) => i)
    if (!wantRight) [target[0], target[1]] = [target[1], target[0]]
    const current = () => page.$$eval('[data-row-item]', (els) => els.map((e) => Number((e as HTMLElement).dataset.rowItem)))
    for (let pos = 0; pos < target.length; pos++) {
      const cur = await current()
      const steps = cur.indexOf(target[pos]) - pos
      if (steps <= 0) continue
      if (mode === 'tap') {
        for (let s = 0; s < steps; s++) await tap(`[data-row-item="${target[pos]}"] .mv-up`)
      } else {
        await page.locator(`[data-item="${target[pos]}"]`).focus()
        await page.keyboard.press('Space')
        for (let s = 0; s < steps; s++) await page.keyboard.press('ArrowUp')
        await page.keyboard.press('Space')
      }
    }
    expect(await current()).toEqual(target)
    const check = page.getByTestId('ia-check')
    if (mode === 'tap') await tap(check)
    else {
      await check.focus()
      await page.keyboard.press('Enter')
    }
  } else if (q.kind === 'number_line') {
    let k = solveNumberLine(q)
    solved = k !== null
    const all = ticks(q)
    k = k ?? 0
    if (!wantRight) k = k === 0 ? 1 : k - 1
    const check = page.getByTestId('ia-check')
    const thumb = page.getByTestId('nl-thumb')
    await expect(check).toBeDisabled()
    if (mode === 'tap') {
      const track = page.locator('[data-testid=nl-area] .nl-track').first()
      const box = (await track.boundingBox()) ?? (await page.getByTestId('nl-area').boundingBox())!
      const x = box.x + (box.width * k) / (all.length - 1)
      const y = box.y + box.height / 2
      if (coarse) await page.touchscreen.tap(x, y)
      else await page.mouse.click(x, y)
      await expect(check).toBeEnabled()
      await tap(check)
    } else {
      await thumb.focus()
      await page.keyboard.press('Home')
      for (let s = 0; s < k; s++) await page.keyboard.press('ArrowRight')
      await page.keyboard.press('Enter') // Enter on the slider checks
    }
  } else if (q.input === 'matrix' && (q as Q & { matrix?: { rows: number; cols: number } }).matrix) {
    // cycle 30: a grid of boxes (MatrixInput); the canonical answer `[[1, -2], [3/5, 4]]`
    const { rows, cols } = (q as Q & { matrix: { rows: number; cols: number } }).matrix
    const right = solve(q)
    const grid = right ? parseGrid(right) : null
    solved = !!grid && grid.length === rows && grid.every((r) => r.length === cols)
    const cells = solved ? grid!.map((r) => [...r]) : Array.from({ length: rows }, () => Array.from({ length: cols }, () => '0'))
    if (!wantRight) cells[0][0] = String(Number(cells[0][0].replace('−', '-')) + 1 || 1)
    await fillMatrix(page, cells, mode)
  } else {
    const right = solve(q)
    solved = right !== null
    const choices = q.choices ?? null
    let ans = opts.answer ?? (wantRight ? right : wrongFor(q, right))
    if (choices) {
      ans = ans ?? choices[0]
      const ci = choices.indexOf(ans)
      const btn = page.locator('.choices .choice').nth(ci)
      if (mode === 'tap') await tap(btn)
      else if (!coarse) await page.keyboard.press(String(ci + 1))
      else {
        await btn.focus()
        await page.keyboard.press('Enter')
      }
    } else {
      // a malformed answer would be refused (400); a clock time needs h:mm
      ans = ans ?? (q.input === 'time' ? '3:05' : '1')
      const input = page.locator('.answer-input')
      const keypad = page.locator('.keypad')
      if (mode === 'tap' && (await keypad.isVisible())) {
        for (const ch of ans) await tap(keypad.locator(`[data-key="${ch === '-' ? '-' : ch}"]`))
        await tap(page.locator('.answer-form button.check'))
      } else if (mode === 'tap') {
        await input.click()
        await input.fill(ans)
        await page.locator('.answer-form button.check').click()
      } else {
        await input.focus()
        await page.keyboard.type(ans)
        await page.keyboard.press('Enter')
      }
    }
  }
  const fb = page.locator('.feedback')
  await expect(fb).toBeVisible()
  const correct = await fb.evaluate((e) => e.classList.contains('fb-ok'))
  return { correct, solved }
}

/** `[[1, -2], [3/5, 4]]` → its rows of entries (null when it is not a matrix). */
export function parseGrid(text: string): string[][] | null {
  const m = text.trim().match(/^\[\s*(\[.*\])\s*\]$/)
  if (!m) return null
  const rows = [...m[1].matchAll(/\[([^[\]]*)\]/g)].map((r) => r[1].split(/\s*,\s*/).map((c) => c.trim()))
  return rows.length && rows.every((r) => r.length === rows[0].length && r.every(Boolean)) ? rows : null
}

/**
 * Type a matrix into the grid (cycle 30) and check it: by keyboard (first box, then Tab through
 * the boxes, Enter) or by tapping each box and typing (the on-screen keypad on touch screens).
 */
export async function fillMatrix(page: Page, cells: string[][], mode: Mode = 'tap') {
  const grid = page.getByTestId('matrix-input')
  await expect(grid).toBeVisible()
  const box = (r: number, c: number) => grid.locator(`[data-cell="${r}-${c}"]`)
  if (mode === 'keyboard') {
    await box(0, 0).focus()
    for (let r = 0; r < cells.length; r++) {
      for (let c = 0; c < cells[r].length; c++) {
        await page.keyboard.type(cells[r][c].replace(/−/g, '-'))
        if (r < cells.length - 1 || c < cells[r].length - 1) await page.keyboard.press('Tab')
      }
    }
    await page.keyboard.press('Enter')
    return
  }
  const keypad = grid.locator('.keypad')
  for (let r = 0; r < cells.length; r++) {
    for (let c = 0; c < cells[r].length; c++) {
      const v = cells[r][c].replace(/−/g, '-')
      if (await keypad.isVisible()) {
        await box(r, c).tap()
        for (const ch of v) await keypad.locator(`[data-key="${ch}"]`).tap()
      } else await box(r, c).fill(v)
    }
  }
  await grid.locator('button.check').click()
}

/** Click "Next" / "See results" on the feedback panel. */
export async function nextQuestion(page: Page, mode: Mode = 'tap') {
  const btn = page.locator('.feedback button.btn-lg')
  await expect(btn).toBeEnabled()
  if (mode === 'keyboard') {
    await btn.focus()
    await page.keyboard.press('Enter')
  } else await btn.click()
}

/**
 * Play every remaining question of the session on screen. `pick` decides per question how to
 * answer (default: right, by tap). Returns the per-question results.
 */
export async function playSession(
  page: Page,
  feed: QuestionFeed,
  pick: (q: Q, i: number) => AnswerOptions = () => ({}),
) {
  const results: { q: Q; correct: boolean; solved: boolean; wanted: boolean }[] = []
  const first = await feed.next()
  const total = feed.total
  let q = first
  for (let i = 0; i < total; i++) {
    if (i > 0) q = await feed.next()
    const o = pick(q, i)
    const r = await answerQuestion(page, q, o)
    results.push({ q, ...r, wanted: o.correct ?? true })
    await nextQuestion(page, o.mode)
    if (i < total - 1) await expect(page.locator('.feedback')).toHaveCount(0)
  }
  return results
}
