import type { Locale, WorksheetCount, WorksheetFormat, WorksheetQuestion } from '@/api/types'
import { LOCALES } from '@/api/types'
import { numberLineTicks, type Tick } from '@/utils/interactive'

/**
 * Printable worksheets (cycle 38, docs/API.md "Worksheets"): pure helpers for
 * `/worksheet/:skillId?count=&seed=&lang=`. The query is checked here, so a hand-edited link never
 * reaches the API with junk (the server would answer 400).
 */
export const WORKSHEET_COUNTS: readonly WorksheetCount[] = [10, 20]

const first = (v: unknown) => String((Array.isArray(v) ? v[0] : v) ?? '').trim()

/** `?count=20` → 20; anything else → 10. */
export function parseCount(v: unknown): WorksheetCount {
  return first(v) === '20' ? 20 : 10
}

/** A seed code: 1–16 letters or digits, uppercased (as the server returns it); anything else → null. */
export function parseSeed(v: unknown): string | null {
  const s = first(v).toUpperCase()
  return /^[A-Z0-9]{1,16}$/.test(s) ? s : null
}

/** `?lang=ca` (the sheet language a teacher picked) → the locale, or null ("same as the app"). */
export function parseLang(v: unknown): Locale | null {
  const s = first(v)
  return (LOCALES as string[]).includes(s) ? (s as Locale) : null
}

/** The query of a worksheet link (only what is set). */
export function worksheetQuery(o: { count: WorksheetCount; seed?: string | null; lang?: Locale | null }): Record<string, string> {
  const q: Record<string, string> = { count: String(o.count) }
  if (o.seed) q.seed = o.seed
  if (o.lang) q.lang = o.lang
  return q
}

const FORMATS: WorksheetFormat[] = ['write', 'choice', 'match', 'order', 'number_line', 'matrix']
/**
 * The paper form to draw. A format the client does not know, or one whose data is missing, falls
 * back to an answer line: every question stays answerable with a pen.
 */
export function paperForm(q: WorksheetQuestion): WorksheetFormat {
  const f = FORMATS.includes(q.format as WorksheetFormat) ? (q.format as WorksheetFormat) : 'write'
  if (f === 'choice' && !q.choices?.length) return 'write'
  if (f === 'match' && !(q.match?.left.length && q.match.right.length)) return 'write'
  if (f === 'order' && !q.order?.items.length) return 'write'
  if (f === 'number_line' && numberLineTicks(q.number_line ?? { min: '', max: '', step: '', labels: [] }).length < 2) return 'write'
  if (f === 'matrix' && !(q.matrix && q.matrix.rows > 0 && q.matrix.cols > 0)) return 'write'
  return f
}

/** The number line's ticks (`min + k·step`, labels only where the API prints them). */
export function paperTicks(q: WorksheetQuestion): Tick[] {
  return q.number_line ? numberLineTicks(q.number_line) : []
}

/** The answer space for a `write` question: `time` → `__ : __`, `point` → `( __ , __ )`, else a line. */
export type AnswerSpace = 'line' | 'time' | 'point'
export function answerSpace(q: WorksheetQuestion): AnswerSpace {
  return q.input === 'time' ? 'time' : q.input === 'point' ? 'point' : 'line'
}

/** Rows of a matrix grid / 1-based numbers of the match items, for `v-for`. */
export const range = (n: number) => Array.from({ length: Math.max(0, Math.min(n, 40)) }, (_, i) => i)
