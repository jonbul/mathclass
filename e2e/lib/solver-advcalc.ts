// Independent @deep solver for World 15 (cycle 29: product_quotient_rule, chain_rule,
// optimisation, area_under_curve, differential_equations_intro). Reads only what the client
// receives (prompt.en, expression, choices, match items) with the notation of docs/API.md
// "World 15 notation" — never the server's code or stored answer. Derivatives by central
// differences, integrals by fine sums, optima by grid search; values are turned back into exact
// fractions with small denominators.

import { Q, fail, parseQ } from './solver-core'

export const ADVCALC_SKILLS = [
  'product_quotient_rule',
  'chain_rule',
  'optimisation',
  'area_under_curve',
  'differential_equations_intro',
]

export type AdvCalcQuestion = {
  kind: string
  input?: string
  prompt: { en: string }
  expression: string
  choices?: string[] | null
}

/** What the handler found. */
export type AdvCalcSol =
  | { q: Q } // an exact value
  | { deriv: string } // a choice that is the derivative of this f(x)
  | { exp: [number, number] } // a choice `y = …` with dy/dx = k·y and y(0) = a
  | { anti: string } // a choice `y = …` whose derivative is this p(x)

// ------------------------------------------------------------------ float evaluator

/** Evaluates `x^2(3x − 1)`, `(2x + 1)/(x − 3)`, `√(2x + 1)`, `3e^(3x)`, `ln(2x + 1)` at x. */
export function ev(src: string, x?: number): number {
  const s = src.replace(/−/g, '-').trim()
  let i = 0
  const peek = () => s[i]
  const skip = () => {
    while (s[i] === ' ') i++
  }
  const expr = (): number => {
    let v = term()
    for (;;) {
      skip()
      const c = peek()
      if (c === '+' || c === '-') {
        i++
        const r = term()
        v = c === '+' ? v + r : v - r
      } else return v
    }
  }
  const term = (): number => {
    let v = unary()
    for (;;) {
      skip()
      const c = peek()
      if (c === '×' || c === '÷' || c === '/') {
        i++
        const r = unary()
        v = c === '×' ? v * r : v / r
      } else if (c !== undefined && /[a-z(√]/.test(c)) {
        v *= power()
      } else return v
    }
  }
  const unary = (): number => {
    skip()
    if (peek() === '-') {
      i++
      return -unary()
    }
    return power()
  }
  const power = (): number => {
    const b = atom()
    skip()
    if (peek() === '^') {
      i++
      skip()
      return Math.pow(b, atom())
    }
    return b
  }
  const atom = (): number => {
    skip()
    if (s.startsWith('ln', i)) {
      i += 2
      return Math.log(atom())
    }
    const c = peek()
    if (c === '√') {
      i++
      return Math.sqrt(atom())
    }
    if (c === '(') {
      i++
      const v = expr()
      skip()
      if (s[i++] !== ')') fail(`missing ) in ${src}`)
      return v
    }
    const num = /^\d+(\.\d+)?/.exec(s.slice(i))
    if (num) {
      i += num[0].length
      return Number(num[0])
    }
    if (c === 'e') {
      i++
      return Math.E
    }
    if (c === 'x' && x !== undefined) {
      i++
      return x
    }
    fail(`cannot read ${JSON.stringify(src)} at ${i}`)
  }
  const v = expr()
  skip()
  if (i !== s.length) fail(`trailing text in ${JSON.stringify(src)} at ${i}`)
  return v
}

/** The fraction with a small denominator (≤ 1000) that `v` is, to 1e-7 (numeric derivatives and
 *  integrals are not exact to the last bit). */
function toQ(v: number): Q {
  for (let d = 1; d <= 1000; d++) {
    const n = Math.round(v * d)
    if (Math.abs(n / d - v) <= 1e-7 * Math.max(1, Math.abs(v))) return new Q(BigInt(n), BigInt(d))
  }
  fail(`${v} is not a simple fraction`)
}

const near = (a: number, b: number, tol = 1e-9) => Math.abs(a - b) <= tol * Math.max(1, Math.abs(a), Math.abs(b))

const at = (f: string, x: number): number | null => {
  try {
    const v = ev(f, x)
    return Number.isFinite(v) ? v : null
  } catch {
    return null
  }
}

/** f′(x) by the five-point stencil (exact for polynomials up to degree 4). */
function d(f: string, x: number): number {
  const h = 1e-3
  const v = [2, 1, -1, -2].map((k) => at(f, x + k * h))
  if (v.some((t) => t === null)) fail(`f′ undefined at ${x} for ${f}`)
  const [p2, p1, m1, m2] = v as number[]
  return (-p2 + 8 * p1 - 8 * m1 + m2) / (12 * h)
}

/** ∫ g from a to b (composite Simpson, exact for cubics). */
function integrate(g: (x: number) => number, a: number, b: number): number {
  const n = 2000
  const h = (b - a) / n
  let s = g(a) + g(b)
  for (let k = 1; k < n; k++) s += g(a + k * h) * (k % 2 === 1 ? 4 : 2)
  return (s * h) / 3
}

/** ∫ |g| from a to b, split where g changes sign (so the sum stays accurate). */
function absIntegral(g: (x: number) => number, a: number, b: number): number {
  const cuts = [a]
  const n = 10_000
  for (let k = 1; k < n; k++) {
    const [x0, x1] = [a + ((k - 1) * (b - a)) / n, a + (k * (b - a)) / n]
    if (g(x1) === 0) cuts.push(x1)
    else if (g(x0) * g(x1) < 0) cuts.push(bisect(g, x0, x1))
  }
  cuts.push(b)
  let s = 0
  for (let k = 1; k < cuts.length; k++) s += Math.abs(integrate(g, cuts[k - 1], cuts[k]))
  return s
}

function bisect(g: (x: number) => number, lo: number, hi: number): number {
  for (let k = 0; k < 80; k++) {
    const m = (lo + hi) / 2
    if (g(lo) * g(m) <= 0) hi = m
    else lo = m
  }
  return (lo + hi) / 2
}

const num = (s: string): number => (parseQ(s.trim()) ?? fail(`number ${s}`)).toNumber()

const PTS = [-2.3, -1.1, -0.4, 0.3, 0.9, 1.7, 2.6, 3.4, 4.2, 5.1, 6.3]

// ------------------------------------------------------------------ handlers

export function solveAdvCalc(skill: string, q: AdvCalcQuestion): AdvCalcSol {
  const e = q.expression.trim()
  const en = q.prompt.en
  const k = e.indexOf(' → ')
  if (k < 0 || !e.endsWith(' = ?')) fail(`world 15 shape ${e}`)
  const lhs = e.slice(0, k)
  const asked = e.slice(k + 3, -4)
  switch (skill) {
    case 'product_quotient_rule':
    case 'chain_rule': {
      const f = lhs.replace(/^f\(x\) = /, '')
      const m = /^f′\((.+)\)$/.exec(asked) ?? fail(`asked ${asked}`)
      if (m[1] === 'x') return { deriv: f }
      return { q: toQ(d(f, num(m[1]))) }
    }
    case 'optimisation': {
      const m = /^[A-Z]\(x\) = (.+), (0 < x < (\S+)|x > 0)$/.exec(lhs) ?? fail(`model ${lhs}`)
      const body = m[1]
      const hi = m[3] ? num(m[3]) : 200
      const max = /largest/.test(en)
      if (!max && !/smallest/.test(en)) fail(`largest or smallest? ${en}`)
      const better = (v: number, b: number) => (max ? v > b : v < b)
      let [bx, bv] = [NaN, max ? -Infinity : Infinity]
      const scan = (lo: number, top: number) => {
        for (let j = 1; j < 4000; j++) {
          const x = lo + ((top - lo) * j) / 4000
          const v = ev(body, x)
          if (better(v, bv)) [bx, bv] = [x, v]
        }
      }
      scan(0, hi)
      const step = hi / 4000
      scan(Math.max(0, bx - step), Math.min(hi, bx + step))
      if (bx < 1e-3 || bx > hi - 1e-3) fail(`optimum at an end of ${lhs}`)
      const x = Math.round(bx)
      return { q: toQ(asked === 'x' ? x : ev(body, x)) }
    }
    case 'area_under_curve': {
      if (asked !== 'A') fail(`asked ${asked}`)
      const [a, b] = lhs.split(', ')
      const f = a.replace(/^y = /, '')
      if (b.startsWith('y = ')) {
        const g = b.slice(4)
        const h = (x: number) => ev(f, x) - ev(g, x)
        const xs: number[] = []
        for (let j = 1; j <= 4000; j++) {
          const [x0, x1] = [-20 + (j - 1) * 0.01, -20 + j * 0.01]
          if (h(x0) === 0) xs.push(x0)
          else if (h(x0) * h(x1) < 0) xs.push(bisect(h, x0, x1))
        }
        if (xs.length !== 2) fail(`${xs.length} crossings in ${e}`)
        return { q: toQ(Math.abs(integrate(h, xs[0], xs[1]))) }
      }
      const r = / ≤ x ≤ /.exec(b) ?? fail(`interval ${b}`)
      const [lo, hi] = [num(b.slice(0, r.index)), num(b.slice(r.index + r[0].length))]
      return { q: toQ(absIntegral((x) => ev(f, x), lo, hi)) }
    }
    case 'differential_equations_intro': {
      const rhs = lhs.replace(/^dy\/dx = /, '')
      const c = rhs.indexOf(', ')
      if (c < 0) return { anti: rhs }
      const [r, start] = [rhs.slice(0, c), rhs.slice(c + 2)]
      const sm = /^y\((\S+)\) = (\S+)$/.exec(start) ?? fail(`start ${start}`)
      const [x0, y0] = [num(sm[1]), num(sm[2])]
      const km = /^(.*)y$/.exec(r)
      if (km) {
        const kk = km[1] === '' ? 1 : km[1] === '−' ? -1 : num(km[1])
        if (x0 !== 0) fail(`exponential start not at 0: ${e}`)
        return { exp: [kk, y0] }
      }
      const b = num((/^y\((\S+)\)$/.exec(asked) ?? fail(`asked ${asked}`))[1])
      return { q: toQ(y0 + integrate((x) => ev(r, x), x0, b)) }
    }
  }
  fail(`no world 15 solver for ${skill}`)
}

/** Does `s` (a typed answer or a choice) say what `sol` found? */
export function advCalcMatches(sol: AdvCalcSol, s: string): boolean {
  const t = s.trim()
  if ('q' in sol) return parseQ(t)?.eq(sol.q) ?? false
  if ('deriv' in sol) {
    let n = 0
    for (const x of PTS) {
      if (at(sol.deriv, x - 3e-3) === null || at(sol.deriv, x + 3e-3) === null) continue
      const c = at(t, x)
      if (c === null || !near(d(sol.deriv, x), c, 1e-5)) return false
      n++
    }
    return n >= 3
  }
  const y = t.startsWith('y = ') ? t.slice(4) : null
  if (y === null) return false
  if ('exp' in sol) {
    const [kk, a] = sol.exp
    const v0 = at(y, 0)
    if (v0 === null || !near(v0, a)) return false
    return PTS.every((x) => {
      const v = at(y, x / 4)
      return v !== null && near(d(y, x / 4), kk * v, 1e-5)
    })
  }
  return PTS.every((x) => near(d(y, x), ev(sol.anti, x), 1e-5))
}

/** Typed answer text. */
export function advCalcTyped(sol: AdvCalcSol, input: string | undefined): string {
  if ('q' in sol) return input === 'decimal' ? (sol.q.toDecimal() ?? fail(`${sol.q} has no exact decimal`)) : sol.q.toString()
  fail('an expression answer for a typed question')
}

/** Comparison key of a match item. Integrals: the value. Functions: the left item's derivative
 *  is compared (to 1e-6, at three points) with every right item, and the key is the text of the
 *  right item it equals (right items are their own key). */
export function advCalcItemKey(skill: string, item: string, left: boolean, right: string[] = []): string {
  const s = item.trim()
  if (skill === 'area_under_curve') {
    if (!left) return (parseQ(s) ?? fail(`value ${s}`)).toString()
    const m = /^∫_(\S+)\^(\S+) \((.+)\) dx$/.exec(s) ?? fail(`integral ${s}`)
    return toQ(integrate((x) => ev(m[3], x), num(m[1]), num(m[2]))).toString()
  }
  if (!left) return s
  const xs = [0.37, 1.13, 2.41]
  const hits = right.filter((r) => xs.every((x) => near(d(s, x), ev(r.trim(), x), 1e-6)))
  if (hits.length !== 1) fail(`${hits.length} derivatives of ${s} among ${JSON.stringify(right)}`)
  return hits[0].trim()
}
