import { test, expect } from '../../lib/fixtures'
import { answerQuestion, fillMatrix, nextQuestion, parseGrid, QuestionFeed } from '../../lib/play'
import { openPractice, skillId } from '../../lib/nav'

// Cycle 30: a world 16 matrix_operations practice answered through the matrix grid (docs/API.md
// "Matrix answers"): labelled boxes, typed by keyboard (Tab between boxes, Enter checks), the
// canonical string `[[a, b], [c, d]]` sent, the correct matrix drawn as a grid in the feedback.
// The test works the matrix out itself from the expression (A ± B, kA, kA ± mB, Aᵀ).

type M = number[][]
const num = (s: string) => {
  const t = s.replace(/−/g, '-').trim()
  const [a, b] = t.split('/')
  return b === undefined ? Number(a) : Number(a) / Number(b)
}
const named = (expr: string, name: string): M | null => {
  const m = expr.match(new RegExp(`(?:^|, )${name} = (\\[\\[.*?\\]\\])(?=, [A-Z] = |\\s*→)`))
  const g = m ? parseGrid(m[1]) : null
  return g ? g.map((r) => r.map(num)) : null
}
/** The asked matrix of a matrix_operations expression, or null when the shape is not one of ours. */
function workOut(expr: string): M | null {
  const asked = expr.split('→').pop()!.replace(/=\s*\?\s*$/, '').trim()
  const A = named(expr, 'A')
  const B = named(expr, 'B')
  if (!A) return null
  if (asked === 'Aᵀ') return A[0].map((_, c) => A.map((r) => r[c]))
  const m = asked.match(/^([−-]?\d*)A(?:\s*([+−-])\s*(\d*)B)?$/)
  if (!m) return null
  const k = m[1] === '' ? 1 : m[1] === '−' || m[1] === '-' ? -1 : num(m[1])
  const s = m[2] === undefined ? 0 : (m[2] === '+' ? 1 : -1) * (m[3] === '' ? 1 : Number(m[3]))
  if (s !== 0 && !B) return null
  return A.map((row, r) => row.map((a, c) => k * a + (s ? s * B![r][c] : 0)))
}
const text = (x: number) => (Number.isInteger(x) ? String(x) : String(x))

test('matrix answer: typed in the grid by keyboard, canonical string sent, correct matrix shown @full', async ({ page, loginAs, apiAs }) => {
  await loginAs('matrix')
  const api = await apiAs('matrix')
  const feed = new QuestionFeed(page)
  await openPractice(page, await skillId(api, 'matrix_operations'))
  const first = await feed.next()
  let q: any = first
  let done = false
  for (let i = 0; i < feed.total && !done; i++) {
    if (i > 0) q = await feed.next()
    if (q.input !== 'matrix') {
      await answerQuestion(page, q, { correct: false })
      await nextQuestion(page)
      await expect(page.locator('.feedback')).toHaveCount(0)
      continue
    }
    done = true
    const { rows, cols } = q.matrix
    const grid = page.getByTestId('matrix-input')
    await expect(grid.locator('input.mx-cell')).toHaveCount(rows * cols)
    await expect(grid.locator('[data-cell="0-1"]')).toHaveAttribute('aria-label', 'Row 1, column 2')
    // the expression's matrices are drawn as grids, never as bracket text
    await expect(page.locator('.expression [data-testid="m-matrix"]').first()).toBeVisible()
    await expect(page.locator('.expression')).not.toContainText('[[')
    // an empty box is pointed out and nothing is sent
    await grid.locator('button.check').click()
    await expect(grid.locator('.hint')).toContainText('row 1, column 1')
    await expect(grid.locator('[data-cell="0-0"]')).toBeFocused()

    const want = workOut(q.expression)
    const cells = want ? want.map((r) => r.map(text)) : Array.from({ length: rows }, () => Array.from({ length: cols }, () => '0'))
    const sent = page.waitForRequest((r) => /\/api\/sessions\/[^/]+\/answer$/.test(r.url()) && r.method() === 'POST')
    await fillMatrix(page, cells, 'keyboard')
    const body = (await sent).postDataJSON()
    expect(body.answer).toBe(`[${cells.map((r) => `[${r.join(', ')}]`).join(', ')}]`)
    const fb = page.locator('.feedback')
    await expect(fb).toBeVisible()
    if (want) await expect(fb).toHaveClass(/fb-ok/)
    else {
      await expect(fb).toHaveClass(/fb-bad/)
      await expect(fb.locator('[data-testid="m-matrix"]')).toBeVisible()
    }
    await expect(grid.locator('input.mx-cell').first()).toHaveAttribute('readonly', '')
  }
  expect(done, 'a 10-question matrix_operations session has a matrix-input question').toBe(true)
})
