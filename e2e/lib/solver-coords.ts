// Independent @deep solver for World 13 (cycle 27: distance_midpoint, line_equations,
// circles_plane, vectors_basic, vector_length_dot). Reads only what the client receives
// (prompt.en, expression, choices, match items) with the notation of docs/API.md "World 13
// notation", and never the server's code or stored answer.

import { Q, fail, parseQ } from './solver-core'

export const COORD_SKILLS = ['distance_midpoint', 'line_equations', 'circles_plane', 'vectors_basic', 'vector_length_dot']

type Pt = [number, number]
export type CoordQuestion = {
  kind: string
  input?: string
  prompt: { en: string }
  expression: string
  choices?: string[] | null
}

/** What the handler found. */
export type CoordSol =
  | { q: Q }
  | { approx: number } // a length rounded to 1 decimal place (tolerance 0.05)
  | { root: number } // an exact length √n (choices)
  | { point: Pt }
  | { text: string }
  | { line: [Q, Q] } // y = mx + b
  | { circle: [number, number, number] } // (x − a)^2 + (y − b)^2 = k
  | { perp: Pt } // any non-zero vector perpendicular to this one

const int = (s: string): number => {
  const v = Number(s.trim().replace('−', '-'))
  if (!Number.isInteger(v)) fail(`not a whole number ${JSON.stringify(s)}`)
  return v
}

/** `(3, −2)` → [3, −2], or null. */
export function readPair(s: string): Pt | null {
  const m = /^\s*\(\s*([−-]?\d+)\s*[,;]\s*([−-]?\d+)\s*\)\s*$/.exec(s)
  return m ? [int(m[1]), int(m[2])] : null
}

/** `A(1, 2)` or `u = (3, −1)` inside a list. */
function named(list: string, name: string): Pt {
  const esc = name.replace(/[|+]/g, (c) => `\\${c}`)
  const m = new RegExp(`(?:^|, )${esc}(?: = )?(\\([^)]*\\))`).exec(list) ?? fail(`no ${name} in ${list}`)
  return readPair(m[1]) ?? fail(`bad pair ${m[1]}`)
}

/** `y = 2x + 3`, `y = −x`, `y = 5` → [m, b]. */
export function readLine(s: string): [Q, Q] | null {
  const t = /^y = (.+)$/.exec(s.trim())
  if (!t) return null
  const rhs = t[1]
  const xm = /^([−-]?\d*)x(?: ([+−]) (\d+))?$/.exec(rhs)
  if (xm) {
    const c = xm[1] === '' ? 1 : xm[1] === '−' || xm[1] === '-' ? -1 : int(xm[1])
    const b = xm[2] ? (xm[2] === '+' ? int(xm[3]) : -int(xm[3])) : 0
    return [Q.of(c), Q.of(b)]
  }
  const k = parseQ(rhs)
  return k ? [Q.ZERO, k] : null
}

/** `(x − 2)^2 + (y + 3)^2 = 25` → [2, −3, 25], or null. */
export function readCircle(s: string): [number, number, number] | null {
  const m = /^(.+?\^2) \+ (.+) = (\d+)$/.exec(s.trim())
  if (!m) return null
  const part = (p: string, v: string): number | null => {
    if (p === `${v}^2`) return 0
    const r = new RegExp(`^\\(${v} ([+−]) (\\d+)\\)\\^2$`).exec(p)
    return r ? (r[1] === '−' ? int(r[2]) : -int(r[2])) : null
  }
  const a = part(m[1], 'x')
  const b = part(m[2], 'y')
  return a === null || b === null ? null : [a, b, int(m[3])]
}

/** `2u − 3v`, `v − u`, `−2u` with the given u, v. */
function combo(t: string, u: Pt, v: Pt): Pt {
  const r: Pt = [0, 0]
  for (const term of t.replace(/ − /g, ' + −').split(' + ')) {
    const var_ = term.slice(-1)
    const c = term.slice(0, -1)
    const k = c === '' ? 1 : c === '−' ? -1 : int(c)
    const w = var_ === 'u' ? u : var_ === 'v' ? v : fail(`term ${term}`)
    r[0] += k * w[0]
    r[1] += k * w[1]
  }
  return r
}

const sq = (a: Pt, b: Pt) => (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2

/** Length √s: exact when whole, else rounded (the prompt says so). */
function length(s: number, en: string): CoordSol {
  const r = Q.of(s).sqrt()
  if (en.includes('exact length')) return { root: s }
  if (r) return { q: r }
  if (!en.includes('Round to 1 decimal place')) fail(`length √${s} not whole and no rounding asked`)
  return { approx: Math.sqrt(s) }
}

export function solveCoords(skill: string, q: CoordQuestion): CoordSol {
  const e = q.expression.trim()
  const en = q.prompt.en
  const i = e.lastIndexOf(' → ')
  if (i < 0) fail(`no → in ${e}`)
  const given = e.slice(0, i)
  const asked = e.slice(i + 3)
  const slope = (a: Pt, b: Pt) => new Q(BigInt(b[1] - a[1]), BigInt(b[0] - a[0]))
  switch (skill) {
    case 'distance_midpoint':
      if (asked === 'AB = ?') return length(sq(named(given, 'A'), named(given, 'B')), en)
      if (asked === 'M = ?') {
        const [a, b] = [named(given, 'A'), named(given, 'B')]
        return { point: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2] }
      }
      if (asked === 'B = ?') {
        const [a, m] = [named(given, 'A'), named(given, 'M')]
        return { point: [2 * m[0] - a[0], 2 * m[1] - a[1]] }
      }
      break
    case 'line_equations': {
      if (asked === 'm = ?') return { q: slope(named(given, 'A'), named(given, 'B')) }
      if (asked === 'm∥ = ?' || asked === 'm⊥ = ?') {
        const [m] = readLine(given) ?? fail(`line ${given}`)
        return { q: asked === 'm∥ = ?' ? m : Q.ONE.neg().div(m) }
      }
      if (asked === 'b = ?' || asked === 'y = ?') {
        const ms = /^m = ([−-]?\d+), /.exec(given)
        const p = named(given, 'A')
        const m = ms ? Q.of(int(ms[1])) : slope(p, named(given, 'B'))
        const b = Q.of(p[1]).sub(m.mul(Q.of(p[0])))
        return asked === 'b = ?' ? { q: b } : { line: [m, b] }
      }
      break
    }
    case 'circles_plane': {
      if (asked === 'C = ?') {
        const c = readCircle(given) ?? fail(`circle ${given}`)
        return { point: [c[0], c[1]] }
      }
      if (asked === 'r = ?') {
        if (given.startsWith('C(')) return length(sq(named(given, 'C'), named(given, 'P')), en)
        const c = readCircle(given) ?? fail(`circle ${given}`)
        return { q: Q.of(c[2]).sqrt() ?? fail(`r^2 = ${c[2]} not square`) }
      }
      if (asked === '?') {
        if (given.startsWith('C(')) {
          const c = named(given, 'C')
          const r = int(/r = (\d+)$/.exec(given)?.[1] ?? fail(`radius in ${given}`))
          return { circle: [c[0], c[1], r * r] }
        }
        const j = given.lastIndexOf(', P(')
        const c = readCircle(given.slice(0, j)) ?? fail(`circle ${given}`)
        const p = readPair(given.slice(j + 3)) ?? fail(`point ${given}`)
        const d = (p[0] - c[0]) ** 2 + (p[1] - c[1]) ** 2
        return { text: d < c[2] ? 'inside' : d === c[2] ? 'on' : 'outside' }
      }
      break
    }
    case 'vectors_basic': {
      if (asked === 'AB = ?') {
        const [a, b] = [named(given, 'A'), named(given, 'B')]
        return { point: [b[0] - a[0], b[1] - a[1]] }
      }
      if (asked === 'v = ?') {
        const u = named(given, 'u')
        const w = readPair(given.split('u + v = ')[1]) ?? fail(`u + v in ${given}`)
        return { point: [w[0] - u[0], w[1] - u[1]] }
      }
      const t = asked.replace(/ = \?$/, '')
      const u = named(given, 'u')
      const v = given.includes('v = (') ? named(given, 'v') : ([0, 0] as Pt)
      return { point: combo(t, u, v) }
    }
    case 'vector_length_dot': {
      if (asked === '|u| = ?') return length(sq([0, 0], named(given, 'u')), en)
      if (asked === '|AB| = ?') return length(sq(named(given, 'A'), named(given, 'B')), en)
      if (asked === 'u · v = ?') {
        const [u, v] = [named(given, 'u'), named(given, 'v')]
        return { q: Q.of(u[0] * v[0] + u[1] * v[1]) }
      }
      if (asked === 'k = ?') {
        const u = named(given, 'u')
        const c = int(/v = \(k, ([−-]?\d+)\)/.exec(given)?.[1] ?? fail(`v in ${given}`))
        return { q: new Q(BigInt(-u[1] * c), BigInt(u[0])) }
      }
      if (asked === 'v = ?') return { perp: named(given, 'u') }
      break
    }
  }
  fail(`unknown world 13 shape ${JSON.stringify(e)}`)
}

/** The value of a typed number or choice: whole, fraction, decimal, or `√n`. */
function numberOf(s: string): number | null {
  const t = s.trim()
  if (t.startsWith('√')) {
    const n = Number(t.slice(1))
    return Number.isInteger(n) ? Math.sqrt(n) : null
  }
  return parseQ(t)?.toNumber() ?? null
}

/** Does `s` (a typed answer or a choice) say what `sol` found? */
export function coordMatches(sol: CoordSol, s: string): boolean {
  if ('q' in sol) return !s.trim().startsWith('√') && (parseQ(s)?.eq(sol.q) ?? false)
  if ('approx' in sol) {
    const v = numberOf(s)
    return v !== null && Math.abs(v - sol.approx) <= 0.05 + 1e-9
  }
  if ('root' in sol) {
    const v = numberOf(s)
    return v !== null && Math.abs(v - Math.sqrt(sol.root)) < 1e-9
  }
  if ('point' in sol) {
    const p = readPair(s)
    return !!p && p[0] === sol.point[0] && p[1] === sol.point[1]
  }
  if ('text' in sol) return s.trim() === sol.text
  if ('line' in sol) {
    const l = readLine(s)
    return !!l && l[0].eq(sol.line[0]) && l[1].eq(sol.line[1])
  }
  if ('circle' in sol) {
    const c = readCircle(s)
    return !!c && c.every((x, k) => x === sol.circle[k])
  }
  const p = readPair(s)
  return !!p && (p[0] !== 0 || p[1] !== 0) && p[0] * sol.perp[0] + p[1] * sol.perp[1] === 0
}

/** Typed answer text. */
export function coordTyped(sol: CoordSol, input: string | undefined): string {
  if ('q' in sol) return input === 'decimal' ? (sol.q.toDecimal() ?? fail(`${sol.q} has no exact decimal`)) : sol.q.toString()
  if ('approx' in sol) return sol.approx.toFixed(1)
  if ('point' in sol) return `(${sol.point[0]}, ${sol.point[1]})`
  fail('a choice answer for a typed question')
}

/** Comparison key of a match item (left items read with the expression's u, v). */
export function coordItemKey(skill: string, q: CoordQuestion, item: string, left: boolean): string {
  const s = item.trim()
  switch (skill) {
    case 'line_equations':
      if (left) return (readLine(s) ?? fail(`line ${s}`))[0].toString()
      return (parseQ(s) ?? fail(`slope ${s}`)).toString()
    case 'vectors_basic': {
      if (!left) return String(readPair(s) ?? fail(`vector ${s}`))
      const e = q.expression
      return String(combo(s, named(e, 'u'), named(e, 'v')))
    }
    case 'vector_length_dot': {
      if (!left) return (parseQ(s) ?? fail(`length ${s}`)).toString()
      const p = readPair(s) ?? fail(`vector ${s}`)
      return (Q.of(p[0] ** 2 + p[1] ** 2).sqrt() ?? fail(`length of ${s} not whole`)).toString()
    }
  }
  fail(`no match items for ${skill}`)
}
