// Independent solver for every MathClass skill and every question kind (cycle 22, @deep).
//
// `solve(skillKey, question)` returns the answer string to send to
// `POST /api/sessions/{id}/answer` (and the exam/daily/duel equivalents). It only reads what the
// client receives — prompt (English text), expression, choices, figure, match/order/number_line —
// and recomputes the maths from the notation in docs/API.md. It never sees the server's stored
// answer, so a checker that accepts a wrong answer (or rejects a right one) shows up as a verdict
// mismatch in the @deep suite. Unit tests: tests/deep/solver.unit.spec.ts.

import {
  type Env,
  Poly,
  Q,
  SolverError,
  close,
  exact,
  fail,
  fkey,
  fval,
  linear2,
  parseQ,
  poly,
  sides,
  solveMatch,
  solveOrder,
  solveUnknown,
  solveX,
} from './solver-core'
import {
  EXTRA_SKILLS,
  extraItemKey,
  extraMatches,
  extraOrderValue,
  extraTyped,
  extraWrongTyped,
  solveExtra,
} from './solver-extra'
import { COORD_SKILLS, coordItemKey, coordMatches, coordTyped, solveCoords } from './solver-coords'
import { EXPLOG_SKILLS, expLogItemKey, expLogMatches, expLogTyped, solveExpLog } from './solver-explog'
import { ADVCALC_SKILLS, advCalcItemKey, advCalcMatches, advCalcTyped, solveAdvCalc } from './solver-advcalc'
import {
  LOGICMAT_SKILLS,
  logicMatItemKey,
  logicMatMatches,
  logicMatTyped,
  logicMatWrongTyped,
  solveLogicMat,
} from './solver-logicmat'
import { ALG3_SKILLS, alg3ItemKey, alg3Matches, alg3Typed, solveAlg3 } from './solver-alg3'
import { FUNCTION_SKILLS, functionItemKey, functionMatches, functionTyped, solveFunction } from './solver-functions'
import { LINPROG_SKILLS, linprogItemKey, linprogMatches, linprogTyped, solveLinprog } from './solver-linprog'
import { STORY_SKILLS, solveStory, storyMatches, storyTyped } from './solver-stories'

export { SolverError } from './solver-core'

export type L10n = { en: string; es?: string; eu?: string; ca?: string; gl?: string }
export type Figure = Record<string, any> & { type: string }
export type Question = {
  id?: string
  kind: 'numeric' | 'choice' | 'match' | 'order' | 'number_line' | string
  input?: string
  prompt: L10n
  expression: string
  choices?: string[] | null
  figure?: Figure | null
  match?: { left: string[]; right: string[] }
  order?: { items: string[]; direction: 'asc' | 'desc' }
  number_line?: { min: string; max: string; step: string; labels: string[] }
  choice_labels?: L10n[] | null
}

/**
 * What a skill handler computes:
 * - `q`: an exact value (typed answers are formatted by `input`; choices compared by value,
 *   preferring a choice written exactly like `prefer`);
 * - `approx`: a value to round to `dp` decimals (typed: the rounded value; choices: the nearest);
 * - `text`: the answer is a choice chosen by a predicate (expressions, sets, `16π`, `<`).
 */
type Sol =
  | { q: Q; prefer?: string }
  | { approx: number; dp: number }
  | { pick: (choice: string) => boolean; what: string }

const MINUS = '−'
const ascii = (s: string) => s.replace(/−/g, '-')
const en = (q: Question) => q.prompt.en

// ------------------------------------------------------------------ answer formatting

function formatQ(v: Q, input: string | undefined): string {
  if (input === 'decimal') return v.toDecimal() ?? fail(`${v} has no exact decimal`)
  return v.toString()
}

function round(v: number, dp: number): number {
  const f = 10 ** dp
  return Math.round((v + Math.sign(v) * 1e-9) * f) / f
}

function fmtRounded(v: number, dp: number): string {
  return `${round(v, dp)}`.replace(/^-0$/, '0')
}

/** Value of a choice / item string, exact when possible. */
function choiceQ(c: string): Q | null {
  const s = c.trim()
  const direct = parseQ(s)
  if (direct) return direct
  try {
    return exact(s)
  } catch (e) {
    if (e instanceof SolverError) return null
    throw e
  }
}

function pickChoice(q: Question, sol: Sol): string {
  const choices = q.choices ?? fail('choice question without choices')
  if ('pick' in sol) {
    const hits = choices.filter(sol.pick)
    if (hits.length !== 1) fail(`${hits.length} choices are ${sol.what}: ${JSON.stringify(choices)}`)
    return hits[0]
  }
  if ('approx' in sol) {
    const target = round(sol.approx, sol.dp)
    const scored = choices
      .map((c) => ({ c, v: parseQ(c)?.toNumber() }))
      .filter((x): x is { c: string; v: number } => x.v !== undefined)
      .map((x) => ({ ...x, d: Math.abs(x.v - target) }))
      .sort((a, b) => a.d - b.d)
    if (!scored.length || scored[0].d > 0.051) fail(`no choice near ${target}: ${JSON.stringify(choices)}`)
    if (scored.length > 1 && scored[1].d <= 0.051) fail(`two choices near ${target}`)
    return scored[0].c
  }
  const same = choices.filter((c) => choiceQ(c)?.eq(sol.q))
  if (sol.prefer) {
    const exactText = choices.filter((c) => ascii(c) === ascii(sol.prefer!))
    if (exactText.length === 1) return exactText[0]
  }
  const canonical = same.filter((c) => ascii(c) === sol.q.toString() || ascii(c) === sol.q.toDecimal())
  if (canonical.length === 1) return canonical[0]
  if (same.length !== 1) fail(`${same.length} choices equal ${sol.q}: ${JSON.stringify(choices)}`)
  return same[0]
}

function answerFrom(q: Question, sol: Sol): string {
  if (q.kind === 'choice') return pickChoice(q, sol)
  if ('pick' in sol) fail(`a text answer for a typed question (${sol.what})`)
  if ('approx' in sol) return fmtRounded(sol.approx, sol.dp)
  if (q.input === 'ratio') fail('ratio answers are formatted by the ratios handler')
  return formatQ(sol.q, q.input)
}

// ------------------------------------------------------------------ shared pieces

/** `lhs = rhs` with one `?`: the value of `?`. */
const unknown = (expr: string, env?: Env): Sol => ({ q: solveUnknown(expr, env) })

/** `a, b, ?, d` arithmetic sequence (two numbers alone: neighbours, step 1). */
function sequence(expr: string): Q {
  const parts = expr.split(',').map((s) => s.trim())
  const gap = parts.indexOf('?')
  if (gap < 0 || parts.filter((p) => p === '?').length !== 1) fail(`bad sequence ${expr}`)
  const known = parts.map((p, i) => (p === '?' ? null : { i, v: parseQ(p) ?? fail(`bad term ${p}`) }))
  const ks = known.filter((k): k is { i: number; v: Q } => k !== null)
  let step: Q
  if (ks.length === 1) step = Q.ONE
  else {
    const [a, b] = [ks[0], ks[1]]
    step = b.v.sub(a.v).div(Q.of(b.i - a.i))
    for (const k of ks) if (!a.v.add(step.mul(Q.of(k.i - a.i))).eq(k.v)) fail(`not arithmetic: ${expr}`)
  }
  return ks[0].v.add(step.mul(Q.of(gap - ks[0].i)))
}

/** `a ? b` comparison sign. */
function compareSign(expr: string, value: (s: string) => number): Sol {
  const parts = expr.split(' ? ')
  if (parts.length !== 2) fail(`bad comparison ${expr}`)
  const [a, b] = parts.map(value)
  const sign = close(a, b) ? '=' : a < b ? '<' : '>'
  return { pick: (c) => c.trim() === sign, what: `the sign ${sign}` }
}

/** Value of a display item (`3/4`, `0.75`, `2^5`, `√30`, `√3/2`, `sin 30°`, `25%`, `−5`). */
export function itemValue(s: string): number {
  const q = parseQ(s)
  if (q) return q.toNumber()
  return fval(s)
}

/** Biggest / smallest of the listed numbers (`8   4   1   19`). */
function extreme(q: Question): Sol {
  const nums = q.expression.trim().split(/\s{2,}/).map((s) => parseQ(s) ?? fail(`bad number ${s}`))
  const p = en(q).toLowerCase()
  const big = p.includes('biggest') || p.includes('largest')
  if (!big && !p.includes('smallest')) fail(`biggest or smallest? ${en(q)}`)
  const best = nums.reduce((a, b) => ((big ? b.cmp(a) > 0 : b.cmp(a) < 0) ? b : a))
  return { q: best }
}

/** Number of characters `ch` in `s`. */
const count = (s: string, ch: string) => [...s].filter((c) => c === ch).length

/** A length label (`8 cm`, `1.2 m`) in `unit` (cm/m). */
function length(label: string | undefined, unit: string): Q {
  if (!label) fail('missing length label')
  const m = /^([\d.]+)\s*(cm|m)$/.exec(label.trim())
  if (!m) fail(`bad length label ${label}`)
  const v = parseQ(m[1])!
  if (m[2] === unit) return v
  return m[2] === 'm' ? v.mul(Q.of(100)) : v.div(Q.of(100))
}

/** Unit asked in the prompt: `(in cm)`, `(in m²)` → `cm` / `m`. */
function unitOf(q: Question): string {
  const m = /\(in (cm|m)[²³]?\)/.exec(en(q))
  return m ? m[1] : 'cm'
}

/** The given total in `P = 36 cm, x = ?`. */
function givenTotal(expr: string): Q {
  const m = /^[PAV] = ([\d.]+) (?:cm|m)[²³]?, x = \?$/.exec(expr.trim())
  if (!m) fail(`bad total in ${expr}`)
  return parseQ(m[1])!
}

// ------------------------------------------------------------------ world 8 figures

function lshapeDims(f: Figure, unit: string): { w: Q; h: Q; cw: Q; ch: Q } {
  const L = f.labels ?? {}
  const get = (k: string) => (L[k] ? length(L[k], unit) : null)
  const bottom = get('bottom')
  const top = get('top')
  const left = get('left')
  const right = get('right')
  const stepH = get('step_h')
  const stepV = get('step_v')
  const w = bottom ?? (top && stepH ? top.add(stepH) : fail('L-shape width'))
  const h = left ?? (right && stepV ? right.add(stepV) : fail('L-shape height'))
  const cw = stepH ?? (top ? w.sub(top) : fail('L-shape cut width'))
  const ch = stepV ?? (right ? h.sub(right) : fail('L-shape cut height'))
  return { w, h, cw, ch }
}

/** Label of the side between vertices `p` and `q` (`AB`, `BC`, `CA`). */
function sideLabel(f: Figure, p: string, q: string): string | undefined {
  const L = f.labels ?? {}
  return L[p + q] ?? L[q + p]
}

function perimeter(q: Question): Sol {
  const f = q.figure ?? fail('perimeter without figure')
  const unit = unitOf(q)
  const asksX = q.expression.includes('x = ?')
  if (f.type === 'rect') {
    if (asksX) {
      const P = givenTotal(q.expression)
      if (f.equal_sides) return { q: P.div(Q.of(4)) }
      const known = f.labels.w === 'x' ? f.labels.h : f.labels.w
      return { q: P.div(Q.of(2)).sub(length(known, unit)) }
    }
    const w = length(f.labels.w ?? f.labels.h, unit)
    const h = f.equal_sides ? w : length(f.labels.h, unit)
    return { q: w.add(h).mul(Q.of(2)) }
  }
  if (f.type === 'triangle') {
    const s = ['AB', 'BC', 'CA'].map((k) => length(f.labels[k], unit))
    return { q: s[0].add(s[1]).add(s[2]) }
  }
  if (f.type === 'lshape') {
    const { w, h } = lshapeDims(f, unit)
    return { q: w.add(h).mul(Q.of(2)) }
  }
  return fail(`perimeter of ${f.type}`)
}

function area(q: Question): Sol {
  const f = q.figure ?? fail('area without figure')
  const unit = unitOf(q)
  if (f.type === 'rect') {
    if (q.expression.includes('x = ?')) {
      const A = givenTotal(q.expression)
      if (f.equal_sides) return { q: A.sqrt() ?? fail('square side not whole') }
      const known = f.labels.w === 'x' ? f.labels.h : f.labels.w
      return { q: A.div(length(known, unit)) }
    }
    const w = length(f.labels.w ?? f.labels.h, unit)
    const h = f.equal_sides ? w : length(f.labels.h, unit)
    return { q: w.mul(h) }
  }
  if (f.type === 'triangle') {
    if (f.height && f.labels.h) return { q: length(f.labels.AB, unit).mul(length(f.labels.h, unit)).div(Q.of(2)) }
    const r = f.right_angle as string | null
    if (!r) fail('triangle area without height or right angle')
    const others = ['A', 'B', 'C'].filter((v) => v !== r)
    const a = length(sideLabel(f, r, others[0]), unit)
    const b = length(sideLabel(f, r, others[1]), unit)
    return { q: a.mul(b).div(Q.of(2)) }
  }
  if (f.type === 'lshape') {
    const { w, h, cw, ch } = lshapeDims(f, unit)
    return { q: w.mul(h).sub(cw.mul(ch)) }
  }
  return fail(`area of ${f.type}`)
}

function circle(q: Question): Sol {
  const f = q.figure ?? fail('circle without figure')
  const unit = unitOf(q)
  const r = f.labels.r ? length(f.labels.r, unit) : length(f.labels.d, unit).div(Q.of(2))
  const isArea = q.expression.trim().startsWith('A')
  const k = isArea ? r.mul(r) : r.mul(Q.of(2)) // π·k
  if (en(q).includes('in terms of π')) {
    const text = k.eq(Q.ONE) ? 'π' : `${k}π`
    return { pick: (c) => c.trim() === text, what: text }
  }
  // "Use π ≈ 3.14 and round to 1 decimal place"
  return { approx: k.toNumber() * 3.14, dp: 1 }
}

function angles(q: Question): Sol {
  const f = q.figure ?? fail('angles without figure')
  const known: number[] = f.known
  const sum = known.reduce((a, b) => a + b, 0)
  switch (f.kind) {
    case 'straight':
    case 'triangle':
      return { q: Q.of(180 - sum) }
    case 'point':
      return { q: Q.of(360 - sum) }
    case 'vertical':
      return { q: Q.of(f.position === 'opposite' ? known[0] : 180 - known[0]) }
  }
  return fail(`angles kind ${f.kind}`)
}

/**
 * triangle_angle_sum (cycle 37), from the expression alone (the drawing is only a picture):
 * `∠A = 50°, ∠B = 60°, ∠C = ?`, `BC = CA, ∠C = 40°, ∠A = ?`, `∠A = x, ∠B = 2x, ∠C = x + 20, x = ?`,
 * `∠A = 50°, ∠C = 60°, ∠CBD = ?` (exterior) and the true / false "can these be the angles".
 */
function triangleAngleSum(q: Question): Sol {
  const e = q.expression.trim()
  const parts = e.split(',').map((x) => x.trim())
  const known: Record<string, string> = {}
  let asked: string | null = null
  let equal = false
  for (const part of parts) {
    if (/^BC\s*=\s*CA$/.test(part)) {
      equal = true
      continue
    }
    const m = /^∠([A-Z]+)\s*=\s*(.+)$/.exec(part)
    if (m) {
      if (m[2].trim() === '?') asked = m[1]
      else known[m[1]] = m[2].replace(/°/g, '')
      continue
    }
    if (/^x\s*=\s*\?$/.test(part)) {
      asked = 'x'
      continue
    }
    fail(`triangle_angle_sum part "${part}" of ${e}`)
  }
  const val = (v: string) => exact(known[v] ?? fail(`no ∠${v} in ${e}`), {})
  const ONE80 = Q.of(180)
  if (asked === 'x') {
    const total = ['A', 'B', 'C'].reduce((acc, v) => acc.add(poly(known[v] ?? fail(`no ∠${v}`))), Poly.const(Q.ZERO))
    const roots = total.sub(Poly.const(ONE80)).roots()
    if (roots.length !== 1) fail(`x of ${e}`)
    return { q: roots[0] }
  }
  if (asked === null) {
    // "True or false? A triangle can have these three angles."
    const a = ['A', 'B', 'C'].map(val)
    const ok = a.reduce((x, y) => x.add(y), Q.ZERO).eq(ONE80) && a.every((v) => v.cmp(Q.ZERO) > 0)
    return { pick: (c) => c.trim() === (ok ? 'T' : 'F'), what: ok ? 'T' : 'F' }
  }
  if (asked === 'CBD') {
    // exterior angle at B = the two opposite interior angles
    return { q: val('A').add(val('C')) }
  }
  if (equal) {
    // isosceles with BC = CA: the angles at A and B are equal
    if (asked === 'C') {
      const base = known.A !== undefined ? val('A') : val('B')
      return { q: ONE80.sub(base.mul(Q.of(2))) }
    }
    if (known.C !== undefined) return { q: ONE80.sub(val('C')).div(Q.of(2)) }
    return { q: known.A !== undefined ? val('A') : val('B') }
  }
  if (!['A', 'B', 'C'].includes(asked)) fail(`unknown ∠${asked}`)
  const others = ['A', 'B', 'C'].filter((v) => v !== asked)
  return { q: ONE80.sub(val(others[0])).sub(val(others[1])) }
}

function pythagoras(q: Question): Sol {
  const f = q.figure ?? fail('pythagoras without figure')
  const r = f.right_angle as string
  const [p, s] = ['A', 'B', 'C'].filter((v) => v !== r)
  const hyp = sideLabel(f, p, s)
  const l1 = sideLabel(f, r, p)
  const l2 = sideLabel(f, r, s)
  const val = (l: string | undefined) => length(l, 'cm')
  let sq: Q
  if (hyp === 'x') sq = val(l1).pow(2).add(val(l2).pow(2))
  else if (l1 === 'x') sq = val(hyp).pow(2).sub(val(l2).pow(2))
  else if (l2 === 'x') sq = val(hyp).pow(2).sub(val(l1).pow(2))
  else return fail('no side x')
  const root = sq.sqrt()
  if (root) return { q: root }
  return { approx: Math.sqrt(sq.toNumber()), dp: 1 }
}

function volume(q: Question): Sol {
  const f = q.figure ?? fail('volume without figure')
  const unit = unitOf(q)
  const L = f.labels
  if (q.expression.includes('x = ?')) {
    const V = givenTotal(q.expression)
    const others = (['l', 'w', 'h'] as const).filter((k) => L[k] !== 'x')
    if (others.length !== 2) fail('cuboid: x and two known edges expected')
    return { q: V.div(length(L[others[0]], unit).mul(length(L[others[1]], unit))) }
  }
  const l = length(L.l, unit)
  const w = L.w ? length(L.w, unit) : l
  const h = L.h ? length(L.h, unit) : l
  return { q: l.mul(w).mul(h) }
}

// ------------------------------------------------------------------ world 10 triangles

const DEG = Math.PI / 180

/** Triangle data from a figure: sides a, b, c (opposite A, B, C) and angles (degrees). */
function triangleData(f: Figure) {
  const sideOf = { A: ['B', 'C'], B: ['C', 'A'], C: ['A', 'B'] } as const
  const side: Record<string, number | 'x' | undefined> = {}
  const angle: Record<string, number | 'x' | undefined> = {}
  for (const v of ['A', 'B', 'C'] as const) {
    const l = sideLabel(f, sideOf[v][0], sideOf[v][1])
    side[v] = l === undefined ? undefined : l === 'x' ? 'x' : length(l, 'cm').toNumber()
    const a = f.angles?.[v]
    angle[v] =
      f.right_angle === v
        ? 90
        : a === undefined || a === 'θ'
          ? undefined
          : a === 'x'
            ? 'x'
            : Number((/^([\d.]+)°$/.exec(a) ?? fail(`bad angle ${a}`))[1])
  }
  return { side, angle }
}

/** Interior angle at vertex `v` measured on the drawing (only to pick between two sine-rule cases). */
function drawnAngle(f: Figure, v: 'A' | 'B' | 'C'): number {
  const pts: Record<string, number[]> = { A: f.points[0], B: f.points[1], C: f.points[2] }
  const [o1, o2] = (['A', 'B', 'C'] as const).filter((k) => k !== v)
  const u = [pts[o1][0] - pts[v][0], pts[o1][1] - pts[v][1]]
  const w = [pts[o2][0] - pts[v][0], pts[o2][1] - pts[v][1]]
  return Math.acos((u[0] * w[0] + u[1] * w[1]) / (Math.hypot(u[0], u[1]) * Math.hypot(w[0], w[1]))) / DEG
}

/** Solve a triangle (sine rule, cosine rule, angle sum) until the `x` is known. */
function solveTriangle(f: Figure): number {
  const { side, angle } = triangleData(f)
  const S: Record<string, number> = {}
  const A: Record<string, number> = {}
  let target: { kind: 'side' | 'angle'; v: string } | null = null
  for (const v of ['A', 'B', 'C']) {
    if (side[v] === 'x') target = { kind: 'side', v }
    else if (typeof side[v] === 'number') S[v] = side[v] as number
    if (angle[v] === 'x') target = { kind: 'angle', v }
    else if (typeof angle[v] === 'number') A[v] = angle[v] as number
  }
  if (!target) fail('triangle without x')
  const V = ['A', 'B', 'C'] as const
  for (let round = 0; round < 6; round++) {
    // angle sum
    const knownA = V.filter((v) => v in A)
    if (knownA.length === 2) {
      const miss = V.find((v) => !(v in A))!
      A[miss] = 180 - A[knownA[0]] - A[knownA[1]]
    }
    for (const v of V) {
      const [p, q] = V.filter((k) => k !== v)
      // cosine rule for a side: the two other sides and the included angle
      if (!(v in S) && v in A && p in S && q in S)
        S[v] = Math.sqrt(S[p] ** 2 + S[q] ** 2 - 2 * S[p] * S[q] * Math.cos(A[v] * DEG))
      // cosine rule for an angle: three sides
      if (!(v in A) && v in S && p in S && q in S)
        A[v] = Math.acos((S[p] ** 2 + S[q] ** 2 - S[v] ** 2) / (2 * S[p] * S[q])) / DEG
    }
    // sine rule with a complete (side, opposite angle) pair
    const pair = V.find((v) => v in S && v in A)
    if (pair) {
      const ratio = S[pair] / Math.sin(A[pair] * DEG)
      for (const v of V) {
        if (!(v in S) && v in A) S[v] = ratio * Math.sin(A[v] * DEG)
        if (!(v in A) && v in S) {
          const s = Math.min(1, S[v] / ratio)
          const a1 = Math.asin(s) / DEG
          const a2 = 180 - a1
          const others = V.filter((k) => k !== v && k in A).reduce((t, k) => t + A[k], 0)
          const ok2 = a2 + others < 180 - 1e-9 && Math.abs(a2 - a1) > 1e-9
          // two triangles fit the data: the drawing (to scale) says which one is meant
          A[v] = !ok2 ? a1 : Math.abs(drawnAngle(f, v) - a1) <= Math.abs(drawnAngle(f, v) - a2) ? a1 : a2
        }
      }
    }
    const done = target.kind === 'side' ? target.v in S : target.v in A
    if (done) return target.kind === 'side' ? S[target.v] : A[target.v]
  }
  return fail('triangle not solvable from its labels')
}

/** Right-triangle ratio `sin θ` etc. from the side labels (θ at the labelled vertex). */
function trigRatio(q: Question): Sol {
  const f = q.figure ?? fail('trig ratio without figure')
  const m = /^(sin|cos|tan) θ = \?$/.exec(q.expression.trim()) ?? fail(`bad ratio ${q.expression}`)
  const r = f.right_angle as string
  const t = Object.keys(f.angles ?? {}).find((k) => f.angles[k] === 'θ') ?? fail('no θ')
  const o = ['A', 'B', 'C'].find((v) => v !== r && v !== t)!
  const len = (l: string | undefined) => length(l, 'cm')
  const opp = len(sideLabel(f, r, o))
  const adj = len(sideLabel(f, t, r))
  const hyp = len(sideLabel(f, t, o))
  const v = m[1] === 'sin' ? opp.div(hyp) : m[1] === 'cos' ? adj.div(hyp) : opp.div(adj)
  return { q: v, prefer: v.toString() }
}

/** Exact trig values used by `special_angles`. */
const trigValue = (fn: string, deg: number) => fval(`${fn} ${deg}°`)

function specialAngles(q: Question): Sol {
  const e = q.expression.trim()
  let m = /^(sin|cos|tan) x = (.+) → x = \?$/.exec(e)
  if (m) {
    const target = itemValue(m[2])
    const hits = [0, 30, 45, 60, 90].filter((d) => !(m![1] === 'tan' && d === 90) && close(trigValue(m![1], d), target, 1e-9))
    if (hits.length !== 1) fail(`special angle for ${e}: ${hits}`)
    return { q: Q.of(hits[0]) }
  }
  m = /^(.+) = \?$/.exec(e)
  if (m) {
    const v = fval(m[1])
    return { pick: (c) => close(itemValue(c), v, 1e-9), what: `≈ ${v}` }
  }
  return fail(`special angles ${e}`)
}

// ------------------------------------------------------------------ worlds 9–11

/** Definitions before `→`: `x = 3`, `f(x) = …`, `g(x) = …` (comma separated). */
function context(defs: string): Env {
  const env: Env = { vars: {}, funcs: {} }
  for (const d of defs.split(', ')) {
    const [l, r] = sides(d)
    const fm = /^([fg])\(x\)$/.exec(l)
    if (fm) env.funcs![fm[1]] = poly(r)
    else if (/^[xy]$/.test(l)) env.vars![l] = exact(r)
    else fail(`bad definition ${d}`)
  }
  if (env.funcs!.f) env.funcs!['f′'] = env.funcs!.f.derivative()
  return env
}

function splitArrow(expr: string): [string, string] {
  const parts = expr.split(' → ')
  if (parts.length !== 2) fail(`expected one → in ${expr}`)
  return [parts[0], parts[1]]
}

function point(s: string): [Q, Q] {
  const m = /^\(([^,]+), ([^)]+)\)$/.exec(s.trim()) ?? fail(`bad point ${s}`)
  return [parseQ(m[1]) ?? fail(`bad x ${m[1]}`), parseQ(m[2]) ?? fail(`bad y ${m[2]}`)]
}

function linearFunction(q: Question): Sol {
  let pts: [Q, Q][]
  let asked: string
  if (q.expression.includes('→')) {
    const [given, ask] = splitArrow(q.expression)
    pts = (given.match(/\([^)]*\)/g) ?? []).map(point)
    asked = ask
  } else {
    const f = q.figure ?? fail('graph question without figure')
    pts = (f.points as { x: number; y: number; label?: string }[]).map((p) =>
      p.label ? point(p.label) : [Q.of(p.x), Q.of(p.y)],
    )
    asked = q.expression
  }
  if (pts.length !== 2) fail('two points expected')
  const [[x1, y1], [x2, y2]] = pts
  const m = y2.sub(y1).div(x2.sub(x1))
  const b = y1.sub(m.mul(x1))
  if (/^m = \?$/.test(asked.trim())) return { q: m }
  if (/^b = \?$/.test(asked.trim())) return { q: b }
  return fail(`linear function asks ${asked}`)
}

function quadratic(q: Question): Sol {
  const roots = solveX(q.expression)
  if (roots.length !== 2) fail(`expected two solutions of ${q.expression}`)
  const p = en(q)
  if (p.includes('smaller')) return { q: roots[0] }
  if (p.includes('larger')) return { q: roots[1] }
  // "Which are the solutions?": a set {a, b}
  return {
    pick: (c) => {
      const m = /^\{(.+), (.+)\}$/.exec(c.trim())
      if (!m) return false
      const vals = [parseQ(m[1]), parseQ(m[2])]
      return vals.every((v) => v !== null) && vals[0]!.eq(roots[0]) && vals[1]!.eq(roots[1])
    },
    what: `the set {${roots.join(', ')}}`,
  }
}

function simultaneous(q: Question): Sol {
  const [eqs, ask] = splitArrow(q.expression)
  const [e1, e2] = eqs.split(', ')
  const [a1, b1, c1] = linear2(e1)
  const [a2, b2, c2] = linear2(e2)
  const det = a1.mul(b2).sub(a2.mul(b1))
  const x = c1.mul(b2).sub(c2.mul(b1)).div(det)
  const y = a1.mul(c2).sub(a2.mul(c1)).div(det)
  if (ask.trim() === 'x = ?') return { q: x }
  if (ask.trim() === 'y = ?') return { q: y }
  return fail(`simultaneous asks ${ask}`)
}

function limit(q: Question): Sol {
  const m = /^lim x→(\S+) (.+) = \?$/.exec(q.expression.trim()) ?? fail(`bad limit ${q.expression}`)
  const a = parseQ(m[1]) ?? fail(`bad limit point ${m[1]}`)
  const body = m[2]
  const frac = /^\((.+)\)\/\((.+)\)$/.exec(body)
  if (!frac) return { q: poly(body).at(a) }
  let n = poly(frac[1])
  let d = poly(frac[2])
  // cancel (x − a) while both vanish at a
  for (let i = 0; i < 5 && d.at(a).isZero(); i++) {
    if (!n.at(a).isZero()) fail('limit is infinite')
    n = n.divRoot(a)
    d = d.divRoot(a)
  }
  return { q: n.at(a).div(d.at(a)) }
}

function derivative(q: Question): Sol {
  const [defs, ask] = splitArrow(q.expression)
  const env = context(defs)
  return unknown(ask, env)
}

function tangent(q: Question): Sol {
  const [defs, ask] = splitArrow(q.expression)
  const parts = defs.split(', ')
  const f = poly(sides(parts[0])[1])
  const a = exact(sides(parts[1])[1])
  const m = f.derivative().at(a)
  const b = f.at(a).sub(m.mul(a))
  if (ask.trim() === 'm = ?') return { q: m }
  if (ask.trim() === 'b = ?') return { q: b }
  return fail(`tangent asks ${ask}`)
}

function stationary(q: Question): Sol {
  const [def] = splitArrow(q.expression)
  const f = poly(sides(def)[1])
  const d1 = f.derivative()
  const d2 = d1.derivative()
  const xs = d1.roots()
  const wantMin = en(q).includes('minimum')
  if (!wantMin && !en(q).includes('maximum')) fail(`min or max? ${en(q)}`)
  const hits = xs.filter((x) => (wantMin ? d2.at(x).cmp(Q.ZERO) > 0 : d2.at(x).cmp(Q.ZERO) < 0))
  if (hits.length !== 1) fail(`${hits.length} stationary points of the asked type`)
  return { q: hits[0] }
}

function integral(q: Question): Sol {
  const m = /^∫_(\S+?)\^(\S+) \((.+)\) dx = \?$/.exec(q.expression.trim()) ?? fail(`bad integral ${q.expression}`)
  const a = parseQ(m[1]) ?? fail(`bad lower limit ${m[1]}`)
  const b = parseQ(m[2]) ?? fail(`bad upper limit ${m[2]}`)
  const F = poly(m[3]).antiderivative()
  return { q: F.at(b).sub(F.at(a)) }
}

// ------------------------------------------------------------------ per-skill handlers

type Handler = (q: Question) => Sol

/** Questions shaped `… = ?` / `… ? … = …` solved for the `?`. */
const generic: Handler = (q) => unknown(q.expression)

function percentChange(q: Question): Sol {
  const e = q.expression.trim()
  let m = /^([\d.]+) € ([+−]) ([\d.]+)% = \?$/.exec(e)
  if (m) {
    const base = parseQ(m[1])!
    const p = parseQ(m[3])!.div(Q.of(100))
    return { q: base.mul(m[2] === '+' ? Q.ONE.add(p) : Q.ONE.sub(p)) }
  }
  m = /^([\d.]+) € → ([\d.]+) €$/.exec(e)
  if (m) {
    const from = parseQ(m[1])!
    const to = parseQ(m[2])!
    const ch = to.sub(from)
    return { q: (ch.cmp(Q.ZERO) < 0 ? ch.neg() : ch).div(from).mul(Q.of(100)) }
  }
  return fail(`percent change ${e}`)
}

function ratio(q: Question): string | Sol {
  const e = q.expression.trim()
  let m = /^(\d+):(\d+) = \?$/.exec(e)
  if (m) {
    const r = new Q(BigInt(m[1]), BigInt(m[2]))
    const text = `${r.n}:${r.d}`
    return q.kind === 'choice' ? { pick: (c) => c.trim() === text, what: text } : text
  }
  m = /^(\d+):(\d+) = (\d+|\?):(\d+|\?)$/.exec(e)
  if (m) {
    const [a, b] = [Q.of(Number(m[1])), Q.of(Number(m[2]))]
    const v = m[3] === '?' ? a.mul(Q.of(Number(m[4]))).div(b) : b.mul(Q.of(Number(m[3]))).div(a)
    return { q: v }
  }
  return fail(`ratio ${e}`)
}

function proportion(q: Question): Sol {
  const m = /^([\d.]+) → ([\d.]+), ([\d.]+) → \?$/.exec(q.expression.trim()) ?? fail(`proportion ${q.expression}`)
  const [a, b, c] = [m[1], m[2], m[3]].map((s) => parseQ(s)!)
  return { q: b.mul(c).div(a) }
}

function placeValue(q: Question): Sol {
  const n = parseQ(q.expression) ?? fail(`place value of ${q.expression}`)
  const p = en(q)
  const place = p.includes('hundreds') ? 2 : p.includes('tens') ? 1 : p.includes('ones') ? 0 : fail(`place? ${p}`)
  const digits = n.toString()
  const d = digits[digits.length - 1 - place] ?? '0'
  return { q: Q.of(Number(d)) }
}

function fractionOfShape(q: Question): Sol {
  const shaded = count(q.expression, '■')
  const empty = count(q.expression, '□')
  const total = shaded + empty
  if (!total) fail(`no bar in ${q.expression}`)
  const part = en(q).includes('NOT') ? empty : shaded
  return { q: new Q(BigInt(part), BigInt(total)), prefer: `${part}/${total}` }
}

function divisionRemainder(q: Question): Sol {
  const m = /^(\d+) ÷ (\d+)$/.exec(q.expression.trim()) ?? fail(`division ${q.expression}`)
  const [a, d] = [Number(m[1]), Number(m[2])]
  if (en(q).includes('remainder') && !en(q).includes('ignore')) return { q: Q.of(a % d) }
  return { q: Q.of(Math.floor(a / d)) }
}

function squareRoots(q: Question): Sol {
  if (en(q).includes('Between')) {
    const n = (/^√(\d+)$/.exec(q.expression.trim()) ?? fail(`root ${q.expression}`))[1]
    const v = Math.sqrt(Number(n))
    return {
      pick: (c) => {
        const m = new RegExp(`^(\\d+) < √${n} < (\\d+)$`).exec(c.trim())
        return !!m && Number(m[2]) === Number(m[1]) + 1 && Number(m[1]) < v && v < Number(m[2])
      },
      what: `the bracket around √${n}`,
    }
  }
  return generic(q)
}

function evaluateExpression(q: Question): Sol {
  const [defs, ask] = splitArrow(q.expression)
  return unknown(ask, context(defs))
}

function likeTerms(q: Question): Sol {
  if (q.expression.includes('=')) return generic(q)
  const target = poly(q.expression)
  return {
    pick: (c) => {
      try {
        return poly(c).eq(target)
      } catch (e) {
        if (e instanceof SolverError) return false
        throw e
      }
    },
    what: `equal to ${q.expression}`,
  }
}

function linearEquation(q: Question): Sol {
  const roots = solveX(q.expression)
  if (roots.length !== 1) fail(`linear equation ${q.expression}`)
  return { q: roots[0] }
}

function expandFactorise(q: Question): Sol {
  if (q.expression.includes('=')) return generic(q)
  const target = poly(q.expression)
  return {
    pick: (c) => {
      try {
        return poly(c).eq(target)
      } catch (e) {
        if (e instanceof SolverError) return false
        throw e
      }
    },
    what: `the factorised form of ${q.expression}`,
  }
}

function functionValue(q: Question): Sol {
  const [defs, ask] = splitArrow(q.expression)
  return unknown(ask, context(defs))
}

function compare(q: Question, value: (s: string) => number): Sol {
  if (q.expression.includes(' ? ')) return compareSign(q.expression, value)
  return extreme(q)
}


// ------------------------------------------------------------------ world 12 (statistics)
// docs/API.md "World 12 notation". Probabilities are found by listing the equally likely
// outcomes (faces, sides, counters, degrees of a spinner) and counting the favourable ones.

const LIKELIHOOD = ['impossible', 'unlikely', 'even_chance', 'likely', 'certain']

/** `4, −2, ?, 7` → the numbers (the `?` left out). */
function dataList(s: string): Q[] {
  return s
    .split(', ')
    .filter((p) => p.trim() !== '?')
    .map((p) => parseQ(p) ?? fail(`bad data value ${p}`))
}

const sumQ = (v: Q[]) => v.reduce((a, b) => a.add(b), Q.ZERO)
const sortQ = (v: Q[]) => v.slice().sort((a, b) => a.cmp(b))
const maxQ = (v: Q[]) => sortQ(v)[v.length - 1]
const minQ = (v: Q[]) => sortQ(v)[0]

/** The whole number right after `marker` in `text`. */
function numberAfter(text: string, marker: string): Q {
  const i = text.indexOf(marker)
  if (i < 0) fail(`"${marker}" not in ${JSON.stringify(text)}`)
  const m = /^[−-]?\d+/.exec(text.slice(i + marker.length)) ?? fail(`no number after ${marker}`)
  return parseQ(m[0])!
}

function between(text: string, a: string, b: string): string {
  const i = text.indexOf(a)
  if (i < 0) fail(`"${a}" not in ${JSON.stringify(text)}`)
  const rest = text.slice(i + a.length)
  const j = rest.indexOf(b)
  if (j < 0) fail(`"${b}" not after "${a}"`)
  return rest.slice(0, j)
}

function meanMedianMode(q: Question): Sol {
  const p = en(q)
  const v = dataList(q.expression)
  if (p.includes('mean of these numbers is ')) {
    const m = numberAfter(p, 'mean of these numbers is ')
    return { q: m.mul(Q.of(v.length + 1)).sub(sumQ(v)) }
  }
  if (/\bthe mean\b/.test(p)) return { q: sumQ(v).div(Q.of(v.length)) }
  if (/\bthe median\b/.test(p)) {
    const s = sortQ(v)
    const k = s.length
    return { q: k % 2 ? s[(k - 1) / 2] : s[k / 2 - 1].add(s[k / 2]).div(Q.of(2)) }
  }
  if (/\bthe mode\b/.test(p)) {
    const freq = new Map<string, number>()
    for (const x of v) freq.set(x.toString(), (freq.get(x.toString()) ?? 0) + 1)
    const top = Math.max(...freq.values())
    const tops = [...freq].filter(([, c]) => c === top)
    if (top < 2 || tops.length !== 1) fail(`no single mode in ${q.expression}`)
    return { q: parseQ(tops[0][0])! }
  }
  return fail(`unknown statistic: ${p}`)
}

function rangeSpread(q: Question): Sol {
  const e = q.expression
  const p = en(q)
  const range = (v: Q[]) => maxQ(v).sub(minQ(v))
  if (e.includes(': ')) {
    const sets = e.split('; ').map((s) => {
      const [name, d] = s.split(': ')
      return { name, r: range(dataList(d)) }
    })
    const most = p.includes('most spread')
    if (!most && !p.includes('least spread')) fail(`spread question: ${p}`)
    const best = sets.reduce((a, b) => ((most ? b.r.cmp(a.r) > 0 : b.r.cmp(a.r) < 0) ? b : a))
    if (sets.filter((s) => s.r.eq(best.r)).length !== 1) fail('tied ranges')
    return { pick: (c) => c === best.name, what: `set ${best.name}` }
  }
  if (e.includes('?')) {
    const v = dataList(e)
    const r = numberAfter(p, 'range of the data is ')
    if (p.includes('is the largest')) return { q: minQ(v).add(r) }
    if (p.includes('is the smallest')) return { q: maxQ(v).sub(r) }
    fail(`missing extreme: ${p}`)
  }
  return { q: range(dataList(e)) }
}

function readCharts(q: Question): Sol {
  const f = q.figure ?? fail('chart without figure')
  if (f.type !== 'bar_chart' && f.type !== 'table') fail(`figure ${f.type}`)
  const cats: string[] = f.categories
  const vals: number[] = f.values
  if (f.type === 'bar_chart') {
    // Every value must be readable from the drawing: on a tick or halfway (half glyph).
    const unit = f.glyph_value ?? f.axis_step
    for (const v of vals) if ((v * 2) % unit !== 0 || v > f.axis_max) fail(`unreadable bar ${v}`)
  }
  const body = q.expression.replace(/ = \?$/, '')
  let total = Q.ZERO
  let sign = 1
  for (const t of body.split(' ')) {
    if (t === '+') sign = 1
    else if (t === MINUS) sign = -1
    else {
      const i = cats.indexOf(t)
      if (i < 0) fail(`category ${t} not in the chart`)
      total = total.add(Q.of(sign * vals[i]))
    }
  }
  return { q: total }
}

function pieCharts(q: Question): Sol {
  const f = q.figure ?? fail('pie without figure')
  if (f.type !== 'pie_chart') fail(`figure ${f.type}`)
  const sectors: { label: string; angle: number; text?: string | null }[] = f.sectors
  if (sectors.reduce((a, s) => a + s.angle, 0) !== 360) fail('angles do not add up to 360')
  let e = q.expression
  let people: Q | null = null
  const m = /^n = (\d+) → (.*)$/.exec(e)
  if (m) {
    people = parseQ(m[1])!
    e = m[2]
  }
  const percent = e.endsWith(' = ?%')
  const label = e.replace(/ = \?%?$/, '')
  const mine = sectors.filter((s) => s.label === label)
  if (!mine.length) fail(`no sector ${label}`)
  if (mine.some((s) => s.text)) fail('the asked sector shows its value')
  const share = new Q(mine.reduce((a, s) => a + s.angle, 0), 360)
  if (people) return { q: share.mul(people) }
  return { q: percent ? share.mul(Q.of(100)) : share }
}

/** Faces of one die that satisfy the English event. */
function dieFaces(ev: string): number[] {
  const all = [1, 2, 3, 4, 5, 6]
  const n = (re: RegExp) => {
    const m = re.exec(ev)
    return m ? Number(m[1]) : null
  }
  if (ev === 'an even number') return all.filter((x) => x % 2 === 0)
  if (ev === 'an odd number') return all.filter((x) => x % 2 === 1)
  if (ev === 'a multiple of 3') return all.filter((x) => x % 3 === 0)
  if (ev === 'a number from 1 to 6') return all
  let k = n(/^a number greater than (\d+)$/)
  if (k !== null) return all.filter((x) => x > k!)
  k = n(/^a number less than (\d+)$/)
  if (k !== null) return all.filter((x) => x < k!)
  k = n(/^a number that is not (\d+)$/)
  if (k !== null) return all.filter((x) => x !== k)
  k = n(/^an? (\d+)$/)
  if (k !== null) return all.filter((x) => x === k)
  return fail(`unknown die event ${ev}`)
}

function askedEvent(p: string): string {
  if (p.includes('probability of getting ')) return between(p, 'probability of getting ', '?')
  return between(p, 'likely is it to get ', '?')
}

/** `3 🔴, 5 🟦` → one entry per counter. */
function counters(bag: string): string[] {
  return bag.split(', ').flatMap((p) => {
    const m = /^(\d+) (\S+)$/.exec(p) ?? fail(`bad bag part ${p}`)
    return Array(Number(m[1])).fill(m[2])
  })
}

const shareOf = <T>(all: T[], ok: (o: T) => boolean) => new Q(all.filter(ok).length, all.length)

function likelihoodOf(p: Q): string {
  if (p.isZero()) return 'impossible'
  if (p.eq(Q.ONE)) return 'certain'
  const half = new Q(1, 2)
  if (p.eq(half)) return 'even_chance'
  return p.cmp(half) < 0 ? 'unlikely' : 'likely'
}

/** A probability in the asked form: `?%` → percent, "How likely" → a word. */
function probSol(q: Question, p: Q): Sol {
  if (en(q).includes('How likely')) {
    // Always the five likelihood keys, in order, with their localized labels.
    if (JSON.stringify(q.choices) !== JSON.stringify(LIKELIHOOD)) fail(`likelihood choices ${q.choices}`)
    if (q.choice_labels?.length !== 5) fail('likelihood choices without choice_labels')
    const w = likelihoodOf(p)
    return { pick: (c) => c === w, what: w }
  }
  if (q.expression.endsWith('?%')) return { q: p.mul(Q.of(100)) }
  return { q: p }
}

function probabilityBasic(q: Question): Sol {
  const e = q.expression
  if (e.startsWith('🎲 → P')) {
    const faces = dieFaces(askedEvent(en(q)))
    return probSol(q, new Q(faces.length, 6))
  }
  if (e.startsWith('🪙 → P')) {
    const ev = askedEvent(en(q))
    return probSol(q, shareOf(['heads', 'tails'], (s) => s === ev))
  }
  const bagAsk = /^(.*) → P\((\S+)\) = \?%?$/.exec(e)
  if (bagAsk) return probSol(q, shareOf(counters(bagAsk[1]), (c) => c === bagAsk[2]))
  const spin = /^P\((\S+)\) = \?%?$/.exec(e) ?? fail(`probability notation ${e}`)
  const f = q.figure ?? fail('spinner without figure')
  if (f.type !== 'pie_chart' || !f.spinner) fail('not a spinner')
  // Every degree of the spinner is equally likely.
  const sectors: { label: string; angle: number }[] = f.sectors
  const fav = sectors.filter((s) => s.label === spin[1]).reduce((a, s) => a + s.angle, 0)
  return probSol(q, new Q(fav, 360))
}

/** All outcomes of an experiment `🪙 🎲` (lists of part outcomes), or null if not one. */
function outcomes(exp: string): string[][] | null {
  const parts = exp.split(' ')
  if (!parts.every((p) => p === '🪙' || p === '🎲')) return null
  let all: string[][] = [[]]
  for (const p of parts) {
    const opts = p === '🪙' ? ['heads', 'tails'] : ['1', '2', '3', '4', '5', '6']
    all = all.flatMap((o) => opts.map((x) => [...o, x]))
  }
  return all
}

function combinedEvents(q: Question): Sol {
  const [exp, asked] = q.expression.split(' → ')
  const p = en(q)
  const all = outcomes(exp)
  if (all) {
    if (asked === 'n = ?') return { q: Q.of(all.length) }
    if (asked !== 'P = ?') fail(`combined notation ${q.expression}`)
    const ev = askedEvent(p)
    const heads = (o: string[]) => o.filter((x) => x === 'heads').length
    if (exp === '🪙 🎲') {
      const [face, die] = ev.split(' and ')
      const faces = dieFaces(die)
      return { q: shareOf(all, (o) => o[0] === face && faces.includes(Number(o[1]))) }
    }
    if (exp === '🎲 🎲') {
      if (ev === 'the same number on both dice') return { q: shareOf(all, (o) => o[0] === o[1]) }
      const t = /^a total of (\d+)$/.exec(ev)
      if (t) return { q: shareOf(all, (o) => Number(o[0]) + Number(o[1]) === Number(t[1])) }
      const one = ev.replace(/ on both dice$/, '')
      if (one === ev) fail(`two dice event ${ev}`)
      const faces = dieFaces(one)
      return { q: shareOf(all, (o) => faces.includes(Number(o[0])) && faces.includes(Number(o[1]))) }
    }
    const want: Record<string, number> = { 'two heads': 2, 'two tails': 0, 'one head and one tail': 1, 'three heads': 3 }
    if (!(ev in want)) fail(`coin event ${ev}`)
    return { q: shareOf(all, (o) => heads(o) === want[ev]) }
  }
  const bag = counters(exp)
  if (p.includes('both are ')) {
    const c = between(p, 'both are ', '?')
    const putBack = !p.includes('without')
    // Ordered pairs of draws; the same counter twice only when it goes back in the bag.
    const pairs: [number, number][] = []
    bag.forEach((_, i) => bag.forEach((__, j) => (putBack || i !== j) && pairs.push([i, j])))
    return { q: shareOf(pairs, ([i, j]) => bag[i] === c && bag[j] === c) }
  }
  const [a, b] = between(p, 'that it is ', '?').split(' or ')
  return { q: shareOf(bag, (x) => x === a || x === b) }
}

/** World 12 interactive items: a counter (its probability in the bag) or an experiment. */
function statsItem(skill: string, q: Question, item: string): Q {
  if (skill === 'combined_events') return Q.of((outcomes(item) ?? fail(`experiment ${item}`)).length)
  const bag = q.expression.split(' → ')[0]
  return shareOf(counters(bag), (c) => c === item)
}

const roundedTriangle: Handler = (q) => ({ approx: solveTriangle(q.figure ?? fail('no figure')), dp: 1 })

/** Every skill key → its handler for typed and choice questions. */
const HANDLERS: Record<string, Handler> = {
  count_to_20: (q) => ({ q: Q.of(count(q.expression, '★')) }),
  before_after: (q) => ({ q: sequence(q.expression) }),
  compare_numbers: (q) => compare(q, itemValue),
  place_value: placeValue,
  skip_counting: (q) => ({ q: sequence(q.expression) }),
  add_within_20: generic,
  sub_within_20: generic,
  add_within_100: generic,
  sub_within_100: generic,
  missing_number: generic,
  times_tables_2_5_10: generic,
  times_tables: generic,
  division_facts: generic,
  multiply_one_digit: generic,
  division_remainder: divisionRemainder,
  fraction_of_shape: fractionOfShape,
  equivalent_fractions: generic,
  simplify_fractions: generic,
  compare_fractions: (q) => compare(q, itemValue),
  add_sub_fractions: generic,
  decimals_fractions: generic,
  percent_to_fraction_decimal: generic,
  percent_of_number: generic,
  percent_change: percentChange,
  ratios: (q) => {
    const r = ratio(q)
    return typeof r === 'string' ? { pick: () => fail('unreachable'), what: r } : r
  },
  proportions: proportion,
  compare_integers: (q) => compare(q, itemValue),
  add_sub_integers: generic,
  mul_div_integers: generic,
  order_of_operations: generic,
  powers: generic,
  square_roots: squareRoots,
  evaluate_expressions: evaluateExpression,
  simplify_like_terms: likeTerms,
  one_step_equations: linearEquation,
  two_step_equations: linearEquation,
  equations_negatives_fractions: linearEquation,
  perimeter,
  area_rect_triangle: area,
  area_circle_circumference: circle,
  angles,
  triangle_angle_sum: triangleAngleSum,
  pythagoras,
  volume_cuboid: volume,
  expand_factorise: expandFactorise,
  quadratic_equations: quadratic,
  linear_functions: linearFunction,
  function_values: functionValue,
  simultaneous_equations: simultaneous,
  trig_ratios_right_triangle: trigRatio,
  find_side: roundedTriangle,
  find_angle: roundedTriangle,
  special_angles: specialAngles,
  sine_cosine_rule: roundedTriangle,
  limits_basic: limit,
  derivative_power_rule: derivative,
  tangent_slope: tangent,
  stationary_points: stationary,
  integral_basic: integral,
  mean_median_mode: meanMedianMode,
  range_spread: rangeSpread,
  read_charts: readCharts,
  pie_charts: pieCharts,
  probability_basic: probabilityBasic,
  combined_events: combinedEvents,
}

// Cycle 26 skills: lib/solver-extra.ts (clock times, points, formulas as answers).
// World 13 (cycle 27): lib/solver-coords.ts (points, vectors, lines and circles as answers).
// World 14 (cycle 28): lib/solver-explog.ts (powers, logarithms, growth and series).
// World 15 (cycle 29): lib/solver-advcalc.ts (derivatives, optima, areas, differential equations).
// World 16 (cycle 30): lib/solver-logicmat.ts (sets, truth tables, matrices, determinants).
// Everyday word problems (cycle 45): lib/solver-stories.ts (the English story, no expression).
export const SOLVER_SKILLS = [
  ...Object.keys(HANDLERS),
  ...EXTRA_SKILLS,
  ...COORD_SKILLS,
  ...EXPLOG_SKILLS,
  ...ADVCALC_SKILLS,
  ...LOGICMAT_SKILLS,
  ...STORY_SKILLS,
  ...ALG3_SKILLS,
  ...FUNCTION_SKILLS,
  ...LINPROG_SKILLS,
]

// ------------------------------------------------------------------ interactive kinds

/** Comparison key of a match item (left side may need the skill's context). */
function matchKey(skill: string, q: Question, item: string, left: boolean): string {
  const ctx = q.expression.trim()
  if (EXTRA_SKILLS.includes(skill)) return extraItemKey(skill, q, item)
  if (COORD_SKILLS.includes(skill)) return coordItemKey(skill, q, item, left)
  if (EXPLOG_SKILLS.includes(skill)) return expLogItemKey(skill, item, left)
  if (ADVCALC_SKILLS.includes(skill)) return advCalcItemKey(skill, item, left, q.match?.right ?? [])
  if (LOGICMAT_SKILLS.includes(skill)) return logicMatItemKey(skill, q, item, left)
  if (ALG3_SKILLS.includes(skill)) return alg3ItemKey(skill, item, left)
  if (FUNCTION_SKILLS.includes(skill)) return functionItemKey(skill, item, left)
  if (LINPROG_SKILLS.includes(skill)) return linprogItemKey(ctx, item, left)
  switch (skill) {
    case 'evaluate_expressions':
      return left ? exact(item, context(ctx)).toString() : parseQ(item)!.toString()
    case 'function_values':
      return left ? exact(item, context(ctx)).toString() : parseQ(item)!.toString()
    case 'one_step_equations':
      return left ? (linearEquation({ ...q, expression: item }) as { q: Q }).q.toString() : parseQ(item)!.toString()
    case 'derivative_power_rule':
      return (left ? poly(item).derivative() : poly(item)).key()
    case 'special_angles':
      return fkey(itemValue(item))
    case 'probability_basic':
    case 'combined_events':
      return left ? statsItem(skill, q, item).toString() : parseQ(item)!.toString()
    default: {
      // arithmetic, fractions, percentages: compare exact values
      const v = choiceQ(item) ?? fail(`match item ${item}`)
      return v.toString()
    }
  }
}

/** Target value of a number-line question, before snapping to a tick. */
function numberLineTarget(skill: string, q: Question): Q {
  const e = q.expression.trim()
  switch (skill) {
    case 'count_to_20':
      return Q.of(count(e, '★'))
    case 'before_after':
    case 'sequences':
      return sequence(e)
    case 'fraction_of_shape':
      return (fractionOfShape(q) as { q: Q }).q
    case 'probability_basic': {
      // `3 🔴, 5 🟦 → P(🟦)`
      const m = /^(.*) → P\((\S+)\)$/.exec(e) ?? fail(`number line ${e}`)
      return shareOf(counters(m[1]), (c) => c === m[2])
    }
    default:
      return exact(e)
  }
}

function numberLine(skill: string, q: Question): string {
  const nl = q.number_line ?? fail('number line data missing')
  const target = numberLineTarget(skill, q)
  const [min, max, step] = [nl.min, nl.max, nl.step].map((s) => parseQ(s) ?? fail(`bad line ${s}`))
  if (target.cmp(min) < 0 || target.cmp(max) > 0) fail(`target ${target} outside the line`)
  const k = target.sub(min).div(step)
  if (!k.isInt()) fail(`target ${target} is not on a tick`)
  if (nl.labels.some((l) => parseQ(l)?.eq(target))) fail(`target ${target} is a printed label`)
  return target.toString()
}

// ------------------------------------------------------------------ entry point

/** The answer string for question `q` of skill `skill` (throws `SolverError` if unsure). */
export function solve(skill: string, q: Question): string {
  switch (q.kind) {
    case 'order': {
      const o = q.order ?? fail('order data missing')
      // probability_basic: counters ordered by how likely they are.
      const value =
        skill === 'probability_basic'
          ? (it: string) => statsItem(skill, q, it).toNumber()
          : EXTRA_SKILLS.includes(skill)
            ? (it: string) => extraOrderValue(skill, it)
            : itemValue
      return solveOrder(o.items.map(value), o.direction === 'desc').join(',')
    }
    case 'match': {
      const m = q.match ?? fail('match data missing')
      const left = m.left.map((it) => matchKey(skill, q, it, true))
      const right = m.right.map((it) => matchKey(skill, q, it, false))
      return solveMatch(left, right).join(',')
    }
    case 'number_line':
      return numberLine(skill, q)
  }
  if (EXTRA_SKILLS.includes(skill)) {
    const sol = solveExtra(skill, q)
    if (q.kind !== 'choice') return extraTyped(sol, q.input)
    const hits = (q.choices ?? fail('choice question without choices')).filter((c) => extraMatches(sol, c))
    if (hits.length !== 1) fail(`${hits.length} choices are right for ${JSON.stringify(q.expression)}: ${JSON.stringify(q.choices)}`)
    return hits[0]
  }
  if (COORD_SKILLS.includes(skill)) {
    const sol = solveCoords(skill, q)
    if (q.kind !== 'choice') return coordTyped(sol, q.input)
    const hits = (q.choices ?? fail('choice question without choices')).filter((c) => coordMatches(sol, c))
    if (hits.length !== 1) fail(`${hits.length} choices are right for ${JSON.stringify(q.expression)}: ${JSON.stringify(q.choices)}`)
    return hits[0]
  }
  if (EXPLOG_SKILLS.includes(skill)) {
    const sol = solveExpLog(skill, q)
    if (q.kind !== 'choice') return expLogTyped(sol, q.input)
    const hits = (q.choices ?? fail('choice question without choices')).filter((c) => expLogMatches(sol, c))
    if (hits.length !== 1) fail(`${hits.length} choices are right for ${JSON.stringify(q.expression)}: ${JSON.stringify(q.choices)}`)
    return hits[0]
  }
  if (ADVCALC_SKILLS.includes(skill)) {
    const sol = solveAdvCalc(skill, q)
    if (q.kind !== 'choice') return advCalcTyped(sol, q.input)
    const hits = (q.choices ?? fail('choice question without choices')).filter((c) => advCalcMatches(sol, c))
    if (hits.length !== 1) fail(`${hits.length} choices are right for ${JSON.stringify(q.expression)}: ${JSON.stringify(q.choices)}`)
    return hits[0]
  }
  if (LOGICMAT_SKILLS.includes(skill)) {
    const sol = solveLogicMat(skill, q)
    if (q.kind !== 'choice') return logicMatTyped(sol, q.input)
    const hits = (q.choices ?? fail('choice question without choices')).filter((c) => logicMatMatches(sol, c))
    if (hits.length !== 1) fail(`${hits.length} choices are right for ${JSON.stringify(q.expression)}: ${JSON.stringify(q.choices)}`)
    return hits[0]
  }
  if (ALG3_SKILLS.includes(skill)) {
    const sol = solveAlg3(skill, q)
    if (q.kind !== 'choice') return alg3Typed(sol)
    const hits = (q.choices ?? fail('choice question without choices')).filter((c) => alg3Matches(sol, c))
    if (hits.length !== 1) fail(`${hits.length} choices are right for ${JSON.stringify(q.expression)}: ${JSON.stringify(q.choices)}`)
    return hits[0]
  }
  if (FUNCTION_SKILLS.includes(skill)) {
    const sol = solveFunction(skill, q)
    if (q.kind !== 'choice') return functionTyped(sol, q)
    const hits = (q.choices ?? fail('choice question without choices')).filter((c) => functionMatches(sol, c))
    if (hits.length !== 1) fail(`${hits.length} choices are right for ${JSON.stringify(q.expression)}: ${JSON.stringify(q.choices)}`)
    return hits[0]
  }
  if (LINPROG_SKILLS.includes(skill)) {
    const sol = solveLinprog(q)
    if (q.kind !== 'choice') return linprogTyped(sol)
    const hits = (q.choices ?? fail('choice question without choices')).filter((c) => linprogMatches(sol, c))
    if (hits.length !== 1) fail(`${hits.length} choices are right for ${JSON.stringify(q.expression)}: ${JSON.stringify(q.choices)}`)
    return hits[0]
  }
  if (STORY_SKILLS.includes(skill)) {
    const want = solveStory(skill, q)
    if (q.kind !== 'choice') return storyTyped(want, q.input)
    const hits = (q.choices ?? fail('choice question without choices')).filter((c) => storyMatches(want, c))
    if (hits.length !== 1) fail(`${hits.length} choices are right for ${JSON.stringify(q.prompt.en)}: ${JSON.stringify(q.choices)}`)
    return hits[0]
  }
  if (skill === 'ratios') {
    const r = ratio(q)
    if (typeof r === 'string') return r
    return answerFrom(q, r)
  }
  const h = HANDLERS[skill] ?? fail(`no solver for skill ${skill}`)
  return answerFrom(q, h(q))
}

/**
 * A wrong but well-formed answer for `q` (same format, never correct), to check that the server
 * says "wrong" — built from the solver's own answer.
 */
export function wrongAnswer(skill: string, q: Question): string {
  const right = solve(skill, q)
  if (q.kind === 'choice') {
    const other = (q.choices ?? []).find((c) => c !== right)
    return other ?? fail('no wrong choice')
  }
  if (q.kind === 'match' || q.kind === 'order') {
    const p = right.split(',')
    ;[p[0], p[1]] = [p[1], p[0]]
    return p.join(',')
  }
  if (q.kind === 'number_line') {
    const nl = q.number_line!
    const [min, max, step] = [nl.min, nl.max, nl.step].map((s) => parseQ(s)!)
    const v = parseQ(right)!
    const alt = v.add(step).cmp(max) <= 0 ? v.add(step) : v.sub(step)
    if (alt.cmp(min) < 0) fail('line too short')
    return alt.toString()
  }
  if (q.input === 'ratio') {
    const [a, b] = right.split(':').map(Number)
    return `${a + 1}:${b}`
  }
  const typed = extraWrongTyped(q.input, right) ?? logicMatWrongTyped(q.input, right)
  if (typed) return typed
  const v = parseQ(right) ?? fail(`unparsable answer ${right}`)
  // far outside any tolerance (≤ 0.2)
  const w = v.add(Q.of(7))
  return q.input === 'decimal' ? (w.toDecimal() ?? w.toString()) : w.toString()
}

export const _internal = { sequence, itemValue, triangleData, solveTriangle, MINUS }
