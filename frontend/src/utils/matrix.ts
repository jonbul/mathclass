/**
 * Matrices (cycle 30, world 16 "Logic, sets & matrices", docs/API.md "World 16 notation"):
 * the bracketed-grid notation `[[1, 2], [3, 4]]` used in expressions, choices and answers, and the
 * matrix answer input (`input: "matrix"`, a grid of small boxes) that sends the canonical string.
 */

/** Characters a matrix entry may hold while typing: digits, minus, fraction bar, decimal separators. */
const CELL_CHARS = /[^0-9\-/.,]/g

/** A typed entry as the box keeps it: `−`/`–` become `-`, anything else is dropped, 8 characters at most. */
export function sanitizeCell(raw: string): string {
  return raw.replace(/[−–]/g, '-').replace(CELL_CHARS, '').slice(0, 8)
}

/** Is a typed entry a number (whole, decimal or fraction, maybe negative)? */
export function cellValid(raw: string): boolean {
  return /^\s*-?\d+(?:[.,]\d+)?(?:\s*\/\s*-?\d+)?\s*$/.test(raw)
}

/**
 * Split `[[1, 2], [3, 4]]` into its rows of entries (`[['1', '2'], ['3', '4']]`); null when the
 * text is not one well-formed matrix (rows of equal length, at least one entry each).
 */
export function parseMatrix(text: string): string[][] | null {
  const t = text.trim()
  if (!/^\[\s*\[/.test(t) || !/\]\s*\]$/.test(t)) return null
  const inner = t.slice(1, -1).trim()
  const rows: string[][] = []
  const re = /\[([^[\]]*)\]\s*(,\s*|$)/gy
  let m: RegExpExecArray | null
  let at = 0
  while ((m = re.exec(inner))) {
    // entries are separated by ", " (or ";"); a comma without a space is a decimal comma (`0,5`)
    // unless the row has no spaced separator at all (`[1,2]`)
    const sep = /,\s|;/.test(m[1]) ? /\s*;\s*|,\s+/ : /\s*,\s*/
    const cells = m[1].split(sep).map((c) => c.trim())
    if (!cells.length || cells.some((c) => !c)) return null
    rows.push(cells)
    at = re.lastIndex
    if (!m[2]) break
  }
  if (!rows.length || at !== inner.length) return null
  if (rows.some((r) => r.length !== rows[0].length)) return null
  return rows
}

/**
 * The canonical answer string of a filled grid (docs/API.md `input: "matrix"`): `[[1, -2], [3/4, 0]]`
 * — rows in brackets, entries separated by `, `, ASCII minus, no spaces inside an entry, a decimal
 * comma written as a point.
 */
export function matrixAnswer(cells: string[][]): string {
  const entry = (c: string) => sanitizeCell(c).replace(/,/g, '.')
  return `[${cells.map((r) => `[${r.map(entry).join(', ')}]`).join(', ')}]`
}

/** Shape of a matrix question: `question.matrix` `{rows, cols}` (1–4 each), else null. */
export interface MatrixShape {
  rows: number
  cols: number
}
export interface MatrixLike {
  input?: string | null
  matrix?: { rows?: unknown; cols?: unknown } | null
}
const dim = (v: unknown): number | null => (typeof v === 'number' && Number.isInteger(v) && v >= 1 && v <= 4 ? v : null)
export function matrixShape(q: MatrixLike | null | undefined): MatrixShape | null {
  if (!q || q.input !== 'matrix') return null
  const rows = dim(q.matrix?.rows)
  const cols = dim(q.matrix?.cols)
  return rows && cols ? { rows, cols } : null
}

/** An empty grid, or the entries of an earlier answer (a resumed exam) when it has the right shape. */
export function initialCells(shape: MatrixShape, given?: string | null): string[][] {
  const g = given ? parseMatrix(given) : null
  const ok = g && g.length === shape.rows && g.every((r) => r.length === shape.cols)
  return Array.from({ length: shape.rows }, (_, r) => Array.from({ length: shape.cols }, (_, c) => (ok ? sanitizeCell(g![r][c]) : '')))
}

/** Position of the first empty or malformed entry (row, column), or null when every entry is a number. */
export function firstInvalidCell(cells: string[][]): [number, number] | null {
  for (let r = 0; r < cells.length; r++) for (let c = 0; c < cells[r].length; c++) if (!cellValid(cells[r][c])) return [r, c]
  return null
}

/** Does a typed entry divide by zero (`1/0`, `3/00`)? The server refuses it, so the box says so first (cycle 32). */
export function zeroDenominator(raw: string): boolean {
  const m = /\/\s*(-?\d+(?:[.,]\d+)?)\s*$/.exec(raw)
  return !!m && Number(m[1].replace(',', '.')) === 0
}

/** Position of the first entry with a zero denominator, or null. */
export function firstZeroDenominator(cells: string[][]): [number, number] | null {
  for (let r = 0; r < cells.length; r++) for (let c = 0; c < cells[r].length; c++) if (zeroDenominator(cells[r][c])) return [r, c]
  return null
}

/**
 * Where an arrow key moves focus inside a rows × cols grid (clamped at the edges; Home/End go to
 * the row's first/last box). Null for other keys.
 */
export function moveInGrid(key: string, r: number, c: number, rows: number, cols: number): [number, number] | null {
  switch (key) {
    case 'ArrowUp':
      return [Math.max(0, r - 1), c]
    case 'ArrowDown':
      return [Math.min(rows - 1, r + 1), c]
    case 'ArrowLeft':
      return [r, Math.max(0, c - 1)]
    case 'ArrowRight':
      return [r, Math.min(cols - 1, c + 1)]
    case 'Home':
      return [r, 0]
    case 'End':
      return [r, cols - 1]
    default:
      return null
  }
}
