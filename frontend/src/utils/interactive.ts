import type { Locale, MatchData, NumberLineData, OrderData } from '@/api/types'
import { speakMath } from '@/utils/speech'

/**
 * Interactive question kinds (cycle 21, docs/API.md): match (relate items), order (sort items)
 * and number_line (place a value on a line). Pure helpers shared by the inputs, the feedback /
 * review rendering and the announcements.
 *
 * Answer encodings (same for what the player sends and for `correct_answer`):
 * - match: for each left index in order, the index of its right partner — `"2,0,1"`;
 * - order: item indices in the chosen order — `"3,1,0,2"`;
 * - number_line: the tick value as a number string — `"3/4"`, `"-2"`, `"0.6"`.
 */
export type InteractiveKind = 'match' | 'order' | 'number_line'

/** What a question (or a review item) carries for the interactive kinds. */
export interface InteractiveLike {
  kind?: string | null
  match?: MatchData | null
  order?: OrderData | null
  number_line?: NumberLineData | null
}

const isStrList = (v: unknown, min: number): v is string[] =>
  Array.isArray(v) && v.length >= min && v.every((s) => typeof s === 'string')

/** The interactive kind of `q`, or null (classic numeric / choice, or the data is missing or broken). */
export function interactiveKind(q: InteractiveLike | null | undefined): InteractiveKind | null {
  if (!q) return null
  if (q.kind === 'match') {
    const m = q.match
    return m && isStrList(m.left, 2) && isStrList(m.right, 2) && m.left.length === m.right.length ? 'match' : null
  }
  if (q.kind === 'order') return q.order && isStrList(q.order.items, 2) ? 'order' : null
  if (q.kind === 'number_line') {
    const nl = q.number_line
    return nl && numberLineTicks(nl).length >= 2 ? 'number_line' : null
  }
  return null
}

// ---------------------------------------------------------------- index lists (match / order)
/** `[2, 0, 1]` → `"2,0,1"` (no spaces). */
export function encodeIndices(list: number[]): string {
  return list.join(',')
}

/**
 * `"2,0,1"` → `[2, 0, 1]` when it is a permutation of 0..n-1 (n given), else null. Never read as a
 * decimal number (Spanish decimal comma): this is a list.
 */
export function decodeIndices(answer: string | null | undefined, n: number): number[] | null {
  if (typeof answer !== 'string' || !/^\d+(,\d+)*$/.test(answer.trim())) return null
  const list = answer.trim().split(',').map(Number)
  if (list.length !== n) return null
  const seen = new Set<number>()
  for (const i of list) {
    if (i < 0 || i >= n || seen.has(i)) return null
    seen.add(i)
  }
  return list
}

/** Match answer from the pairs chosen: `pairs[left] = right` (all set) → `"…"`, or null when incomplete. */
export function encodeMatch(pairs: (number | null)[]): string | null {
  if (!pairs.length || pairs.some((p) => p == null)) return null
  const used = new Set(pairs)
  if (used.size !== pairs.length) return null
  return encodeIndices(pairs as number[])
}

// ---------------------------------------------------------------- rationals (number line)
export interface Rational {
  n: number
  d: number
}

function gcd(a: number, b: number): number {
  a = Math.abs(a)
  b = Math.abs(b)
  while (b) [a, b] = [b, a % b]
  return a || 1
}
function norm(n: number, d: number): Rational {
  if (d < 0) {
    n = -n
    d = -d
  }
  const g = gcd(n, d)
  return { n: n / g, d: d / g }
}

/**
 * A number string as a fraction: `"3/4"`, `"-2"`, `"−1/2"`, `"0.6"`, `"0,6"`, `"1 1/2"`. Null when
 * it is not a plain number.
 */
export function parseRational(raw: string | null | undefined): Rational | null {
  if (typeof raw !== 'string') return null
  const s = raw.trim().replace(/[−–]/g, '-').replace(/\s+/g, ' ')
  let m = /^(-?)(\d+) (\d+)\/(\d+)$/.exec(s)
  if (m) {
    const d = Number(m[4])
    if (!d) return null
    const v = norm(Number(m[2]) * d + Number(m[3]), d)
    return m[1] ? { n: -v.n, d: v.d } : v
  }
  m = /^(-?\d+)\/(-?\d+)$/.exec(s)
  if (m) {
    const d = Number(m[2])
    return d ? norm(Number(m[1]), d) : null
  }
  m = /^(-?)(\d*)[.,](\d+)$/.exec(s)
  if (m) {
    if (m[3].length > 9) return null
    const d = 10 ** m[3].length
    const v = norm(Number(m[2] || '0') * d + Number(m[3]), d)
    return m[1] ? { n: -v.n, d: v.d } : v
  }
  m = /^-?\d+$/.exec(s)
  if (m) return { n: Number(s), d: 1 }
  return null
}

export const ratAdd = (a: Rational, b: Rational): Rational => norm(a.n * b.d + b.n * a.d, a.d * b.d)
export const ratMul = (a: Rational, k: number): Rational => norm(a.n * k, a.d)
export const ratEq = (a: Rational, b: Rational): boolean => a.n * b.d === b.n * a.d
export const ratValue = (a: Rational): number => a.n / a.d

/** Decimal places of a decimal string ("0.25" → 2), 0 for integers and fractions. */
function decimalPlaces(raw: string): number {
  const m = /[.,](\d+)$/.exec(raw.trim())
  return m ? m[1].length : 0
}

/** Number line style: fractions when the step is written as a fraction, decimals when as a decimal. */
export type TickStyle = 'integer' | 'fraction' | 'decimal'
export function tickStyle(nl: NumberLineData): TickStyle {
  if ([nl.step, nl.min, nl.max].some((s) => /\//.test(s ?? ''))) return 'fraction'
  if ([nl.step, nl.min, nl.max].some((s) => /[.,]/.test(s ?? ''))) return 'decimal'
  return 'integer'
}

/** A rational as the answer string of a number line in `style` ("3/4", "-2", "0.6"). */
export function formatRational(r: Rational, style: TickStyle, places = 1): string {
  if (r.d === 1) return String(r.n)
  if (style === 'decimal') {
    const v = ratValue(r)
    return String(Number(v.toFixed(Math.max(places, 1))))
  }
  return `${r.n}/${r.d}`
}

export interface Tick {
  /** Position on the line, 0..1. */
  pos: number
  value: Rational
  /** The answer string for this tick. */
  text: string
  /** The tick's printed label (from `labels`), or null when not printed. */
  label: string | null
}

/** Most ticks a line may have (a broken payload must not freeze the page). */
export const MAX_TICKS = 101

/** All ticks of a number line (min + k·step up to max), with their printed labels; [] when broken. */
export function numberLineTicks(nl: NumberLineData): Tick[] {
  const min = parseRational(nl.min)
  const max = parseRational(nl.max)
  const step = parseRational(nl.step)
  if (!min || !max || !step || step.n <= 0 || ratValue(max) <= ratValue(min)) return []
  const span = ratAdd(max, ratMul(min, -1))
  const countR = norm(span.n * step.d, span.d * step.n)
  if (countR.d !== 1 || countR.n + 1 > MAX_TICKS) return []
  const count = countR.n
  const style = tickStyle(nl)
  const places = Math.max(decimalPlaces(nl.step), decimalPlaces(nl.min), decimalPlaces(nl.max))
  const labels = (nl.labels ?? []).map((s) => ({ s, r: parseRational(s) }))
  const ticks: Tick[] = []
  for (let k = 0; k <= count; k++) {
    const value = ratAdd(min, ratMul(step, k))
    const label = labels.find((x) => x.r && ratEq(x.r, value))?.s ?? null
    ticks.push({ pos: k / count, value, text: formatRational(value, style, places), label })
  }
  return ticks
}

/** Index of the tick equal to `answer` (numerically: "0.75" = "3/4"), or -1. */
export function tickIndexOf(ticks: Tick[], answer: string | null | undefined): number {
  const r = parseRational(answer)
  if (!r) return -1
  return ticks.findIndex((tk) => ratEq(tk.value, r))
}

/** Nearest tick index to a position 0..1 along the line. */
export function nearestTick(ticks: Tick[], pos: number): number {
  if (!ticks.length) return -1
  const p = Math.max(0, Math.min(1, pos))
  return Math.round(p * (ticks.length - 1))
}

// ---------------------------------------------------------------- describing answers
export type ArrangementRow = { left: string; right: string }

/** Match answer as rows (left ↔ right), or null when it does not decode. */
export function matchRows(m: MatchData, answer: string | null | undefined): ArrangementRow[] | null {
  const list = decodeIndices(answer, m.left.length)
  return list ? m.left.map((left, i) => ({ left, right: m.right[list[i]] })) : null
}

/** Order answer as the items in that order, or null when it does not decode. */
export function orderItems(o: OrderData, answer: string | null | undefined): string[] | null {
  const list = decodeIndices(answer, o.items.length)
  return list ? list.map((i) => o.items[i]) : null
}

/**
 * An answer of any kind as words for screen readers: "3 times 4 with 12; 2 times 5 with 10" /
 * "1 over 4, 1 over 2, 3 over 4" / "3 over 4". Falls back to the plain spoken answer.
 */
export function speakInteractiveAnswer(
  q: InteractiveLike,
  answer: string,
  locale: Locale,
  t: (key: string, params?: Record<string, unknown>) => string,
): string {
  const kind = interactiveKind(q)
  if (kind === 'match') {
    const rows = matchRows(q.match!, answer)
    if (rows) return rows.map((r) => t('interactive.pairSpoken', { left: speakMath(r.left, locale), right: speakMath(r.right, locale) })).join('; ')
  } else if (kind === 'order') {
    const items = orderItems(q.order!, answer)
    if (items) return items.map((s) => speakMath(s, locale)).join(', ')
  }
  return speakMath(answer, locale)
}

/** The instruction key of an interactive kind (read with the question in the live region). */
export function instructionKey(q: InteractiveLike): string | null {
  const kind = interactiveKind(q)
  if (kind === 'match') return 'interactive.matchInstruction'
  if (kind === 'order') return q.order?.direction === 'desc' ? 'interactive.orderInstructionDesc' : 'interactive.orderInstructionAsc'
  if (kind === 'number_line') return 'interactive.numberLineInstruction'
  return null
}

/** Copy the interactive fields of `from` onto a review item (keeps what the item already has). */
export function withInteractive<T extends InteractiveLike>(item: T, from: InteractiveLike | null | undefined): T {
  if (!from || interactiveKind(item) || !interactiveKind(from)) return item
  return { ...item, kind: from.kind, match: from.match ?? null, order: from.order ?? null, number_line: from.number_line ?? null }
}

/**
 * Review items enriched with the interactive data of the session's questions (matched by id,
 * else by index), for servers that send the review without it.
 */
export function enrichReview<T extends InteractiveLike & { id?: string; index?: number }>(
  items: T[],
  questions: (InteractiveLike & { id?: string; index?: number })[],
): T[] {
  return items.map((it, i) => {
    const q = questions.find((x) => it.id != null && x.id === it.id) ?? questions.find((x) => x.index === (it.index ?? i))
    return withInteractive(it, q)
  })
}
