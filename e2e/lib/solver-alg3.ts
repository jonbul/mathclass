// Independent @deep solver for World 17 (cycle 46: linear_systems_three, ruffini_division,
// higher_degree_equations, biquadratic_equations, rational_equations, irrational_equations,
// nonlinear_systems). Reads only what the client receives (prompt.en, expression, choices, figure,
// match items) with the notation of docs/API.md "World 17 notation" — never the server's code or
// stored answer. Equations are solved by trying every whole and half value of x (every solution
// that is asked for is whole); identities between polynomials are checked at several points.

import { Q, fail, parseQ } from './solver-core'
import { ev } from './solver-advcalc'

export const ALG3_SKILLS = [
  'linear_systems_three',
  'ruffini_division',
  'higher_degree_equations',
  'biquadratic_equations',
  'rational_equations',
  'irrational_equations',
  'nonlinear_systems',
]

export type Alg3Question = {
  kind: string
  input?: string
  prompt: { en: string }
  expression: string
  choices?: string[] | null
  figure?: Record<string, any> | null
}

/** A number, or a test for the right choice. */
export type Alg3Sol = { n: number } | { pick: (choice: string) => boolean }

const POINTS = [-3.7, -1.3, 0.6, 1.9, 4.2, 7.1]
const near = (a: number, b: number) => Math.abs(a - b) <= 1e-7 * Math.max(1, Math.abs(a), Math.abs(b))
const num = (s: string): number => parseQ(s)?.toNumber() ?? fail(`not a number: ${s}`)
/** The same function of x. */
const same = (a: (x: number) => number, b: (x: number) => number) => POINTS.every((x) => near(a(x), b(x)))
const f = (src: string) => (x: number) => ev(src, x)

function sides(eq: string): [string, string] {
  const p = eq.split(' = ')
  if (p.length !== 2) fail(`not an equation: ${eq}`)
  return [p[0], p[1]]
}

const HALVES = Array.from({ length: 181 }, (_, k) => (k - 90) / 2)

/** Whole and half solutions of an equation in x, ascending. */
function solutions(eq: string): number[] {
  const [l, r] = sides(eq)
  return HALVES.filter((x) => {
    const [a, b] = [ev(l, x), ev(r, x)]
    return Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) < 1e-9
  })
}

/** Whole values of x where a side of the equation divides by 0. */
function excluded(eq: string): number[] {
  const [l, r] = sides(eq)
  return HALVES.filter((x) => !Number.isFinite(ev(l, x)) || !Number.isFinite(ev(r, x)))
}

/** An expression in several letters at a point (`xy`, `x^2 + y^2`, `2x − y + 3z`). */
function at(src: string, v: Record<string, number>): number {
  const text = src.replace(/xy/g, 'x×y').replace(/[xyzkt]/g, (l) => `(${v[l] ?? fail(`no value for ${l}`)})`)
  return ev(text)
}

/** Coefficients [x, y, z, right side] of a linear equation. */
function linear(eq: string): number[] {
  const [l, r] = sides(eq)
  const O = { x: 0, y: 0, z: 0 }
  return [at(l, { ...O, x: 1 }), at(l, { ...O, y: 1 }), at(l, { ...O, z: 1 }), num(r)]
}

function solveThree(rows: number[][]): number[] {
  const m = rows.map((r) => [...r])
  for (let c = 0; c < 3; c++) {
    const p = m.findIndex((r, i) => i >= c && Math.abs(r[c]) > 1e-9)
    if (p < 0) fail('the system has no single solution')
    ;[m[c], m[p]] = [m[p], m[c]]
    for (let i = 0; i < 3; i++) {
      if (i === c) continue
      const k = m[i][c] / m[c][c]
      m[i] = m[i].map((v, j) => v - k * m[c][j])
    }
  }
  return m.map((r, i) => r[3] / r[i])
}

function linearSystem(q: Alg3Question): Alg3Sol {
  const [given, asked] = q.expression.split(' → ')
  const rows = given.split(', ').map(linear)
  if (!asked) {
    const sum = rows[0].map((v, i) => v + rows[1][i])
    return { pick: (c) => linear(c).every((v, i) => near(v, sum[i])) }
  }
  const [x, y, z] = solveThree(rows)
  return { n: at(asked.replace(' = ?', ''), { x, y, z }) }
}

function ruffini(q: Alg3Question): Alg3Sol {
  const p = q.prompt.en
  if (q.expression.startsWith('P(x) = ')) {
    const poly = q.expression.slice(7)
    return { pick: (c) => near(ev(poly, num(c)), 0) }
  }
  const [dividend, divisor] = q.expression.split(' ÷ ')
  const a = -ev(divisor, 0)
  if (p.includes('value of k')) {
    // The remainder is linear in k.
    const r = (k: number) => at(dividend, { x: a, k })
    return { n: -r(0) / (r(1) - r(0)) }
  }
  if (p.includes('on the left')) return { n: a }
  const rem = ev(dividend, a)
  if (p.includes('quotient')) return { pick: (c) => same(f(dividend), (x) => ev(c, x) * (x - a) + rem) }
  if (p.includes('“?”')) {
    const rows: string[][] = q.figure?.type === 'ruffini' ? q.figure.rows : fail('no table')
    const r = rows.findIndex((row) => row.includes('?'))
    const c = rows[r].indexOf('?')
    return { n: r === 1 ? num(rows[2][c - 1]) * a : num(rows[0][c]) + num(rows[1][c]) }
  }
  return { n: rem }
}

function nonlinear(q: Alg3Question): Alg3Sol {
  const [given, asked] = q.expression.split(' → ')
  const parts = given.split(', ')
  const p = q.prompt.en
  if (p.includes('How many')) {
    // y = … twice: the difference is x² + bx + c; its discriminant tells.
    const g = (x: number) => ev(parts[1].slice(4), x) - ev(parts[0].slice(4), x)
    const c = g(0)
    const a = (g(1) + g(-1)) / 2 - c
    const d = ((g(1) - g(-1)) / 2) ** 2 - 4 * a * c
    return { n: d > 1e-9 ? 2 : d < -1e-9 ? 0 : 1 }
  }
  if (!asked) {
    const line = parts[0].slice(4)
    const [l, r] = sides(parts[1])
    const g = (x: number) => {
      const v = { x, y: ev(line, x) }
      return at(l, v) - at(r, v)
    }
    return {
      pick: (c) => {
        const h = f(sides(c)[0])
        return same(g, h) || same(g, (x) => -h(x))
      },
    }
  }
  const holds = (rel: string, v: Record<string, number>) => {
    const [l, op, r] = rel.split(/ ([=<>]) /)
    const [a, b] = [at(l, v), at(r, v)]
    return op === '=' ? near(a, b) : op === '<' ? a < b : a > b
  }
  const found: Record<string, number>[] = []
  for (let x = -20; x <= 20; x++) {
    for (let y = -40; y <= 40; y++) if (parts.every((rel) => holds(rel, { x, y }))) found.push({ x, y })
  }
  if (found.length !== 1) fail(`${found.length} solutions of ${q.expression}`)
  return { n: found[0][asked[0]] }
}

function equation(q: Alg3Question): Alg3Sol {
  const p = q.prompt.en
  const e = q.expression
  if (p.includes('Substitute t = x^2. Which')) {
    // Back to x: t² is x⁴ and t is x².
    return { pick: (c) => same((x) => at(sides(c)[0], { t: x * x }), f(sides(e)[0])) }
  }
  if (e.endsWith(' → t = ?')) {
    const t = solutions(e.replace(' → t = ?', '').replace('x^2', 'x').replace('x^4', 'x^2'))
    if (t.length !== 2) fail(`${t.length} values of t`)
    return { n: p.includes('larger') ? t[1] : t[0] }
  }
  if (p.startsWith('Square both sides.')) {
    const [l, r] = sides(e)
    return { pick: (c) => same((x) => ev(l.slice(1), x), f(sides(c)[0])) && same((x) => ev(r, x) ** 2, f(sides(c)[1])) }
  }
  if (p.includes('is a solution. Divide')) {
    const r = num(/x = (−?\d+) is/.exec(p)?.[1] ?? fail(p))
    return { pick: (c) => same(f(sides(e)[0]), (x) => (x - r) * ev(sides(c)[0], x)) }
  }
  if (p.includes('lowest common denominator')) {
    const dens = [...e.matchAll(/\/(x|\([^)]*\))/g)].map((m) => m[1])
    if (dens.length !== 2) fail(`denominators of ${e}`)
    return { pick: (c) => same(f(c), (x) => ev(dens[0], x) * ev(dens[1], x)) }
  }
  const set = (v: number[]) => ({ pick: (c: string) => c === `{${v.join(', ').replace(/-/g, '−')}}` })
  if (p.includes('can x not take')) {
    const v = excluded(e)
    if (p.includes('values')) return set(v)
    return v.length === 1 ? { n: v[0] } : fail(`${v.length} excluded values`)
  }
  const s = solutions(e)
  if (p.includes('How many')) return { n: s.length }
  if (p.includes('all its real solutions')) return set(s)
  if (p.includes('largest')) return { n: s[s.length - 1] }
  if (p.includes('smallest')) return { n: s[0] }
  if (p.includes('Which of the two values')) {
    const no = [...p.matchAll(/x = (−?\d+)/g)].map((m) => num(m[1])).filter((v) => !s.includes(v))
    return no.length === 1 ? { n: no[0] } : fail(`${no.length} values are not solutions`)
  }
  return s.length === 1 ? { n: s[0] } : fail(`${s.length} solutions of ${e}`)
}

export function solveAlg3(skill: string, q: Alg3Question): Alg3Sol {
  if (skill === 'linear_systems_three') return linearSystem(q)
  if (skill === 'ruffini_division') return ruffini(q)
  if (skill === 'nonlinear_systems') return nonlinear(q)
  return equation(q)
}

export function alg3Matches(sol: Alg3Sol, choice: string): boolean {
  return 'pick' in sol ? sol.pick(choice) : near(num(choice), sol.n)
}

export function alg3Typed(sol: Alg3Sol): string {
  if ('pick' in sol) return fail('a choice question was sent without choices')
  const n = Math.round(sol.n)
  if (!near(n, sol.n)) fail(`${sol.n} is not whole`)
  return Q.of(n + 0).toString()
}

/** Match questions: equations with their solutions, how many they are, or the excluded value. */
export function alg3ItemKey(skill: string, item: string, left: boolean): string {
  if (!left) return item.replace(/−/g, '-')
  if (skill === 'rational_equations') return excluded(item).join()
  const s = solutions(item)
  return skill === 'biquadratic_equations' ? String(s.length) : `{${s.join(', ')}}`
}
