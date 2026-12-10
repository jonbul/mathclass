// Independent @deep solver for World 14 (cycle 28: powers_exponent_rules, log_basics,
// exponential_equations, growth_decay, series_sums). Reads only what the client receives
// (prompt.en, expression, choices, match items) with the notation of docs/API.md "World 14
// notation" — never the server's code or stored answer. Values are computed in floating point
// (powers, `log₂ 8`, `ln 7`) and turned back into exact fractions with small denominators.

import { Q, fail, parseQ } from './solver-core'

export const EXPLOG_SKILLS = ['powers_exponent_rules', 'log_basics', 'exponential_equations', 'growth_decay', 'series_sums']

export type ExpLogQuestion = {
  kind: string
  input?: string
  prompt: { en: string }
  expression: string
  choices?: string[] | null
}

/** What the handler found. */
export type ExpLogSol =
  | { q: Q } // an exact value
  | { approx: number } // rounded to 1 decimal place (tolerance 0.05)
  | { value: number } // a choice whose value (an expression such as `ln 7 ÷ ln 2`) is this

// ------------------------------------------------------------------ float evaluator

const SUB = '₀₁₂₃₄₅₆₇₈₉'

/** Evaluates `2^(−3) × (1/2)^t`, `log₂ (x − 1)`, `ln 7 ÷ ln 2`, `27^(2/3)`, `2x` (vars by letter). */
export function ev(src: string, vars: Record<string, number> = {}): number {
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
      if (c === '×' || c === '÷' || c === '/' || c === '*') {
        i++
        const r = unary()
        v = c === '÷' || c === '/' ? v / r : v * r
      } else if (c !== undefined && /[a-z(]/.test(c)) {
        // implicit product: `2x`, `3(x + 1)`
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
      return Math.pow(b, unary())
    }
    return b
  }
  const atom = (): number => {
    skip()
    if (s.startsWith('log', i)) {
      i += 3
      let digits = ''
      while (i < s.length && SUB.includes(s[i])) digits += SUB.indexOf(s[i++])
      if (!digits) fail(`log without a base in ${src}`)
      return Math.log(atom()) / Math.log(Number(digits))
    }
    if (s.startsWith('ln', i)) {
      i += 2
      return Math.log(atom())
    }
    const c = peek()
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
    if (c !== undefined && /[a-z]/.test(c) && c in vars) {
      i++
      return vars[c]
    }
    fail(`cannot read ${JSON.stringify(src)} at ${i}`)
  }
  const v = expr()
  skip()
  if (i !== s.length) fail(`trailing text in ${JSON.stringify(src)} at ${i}`)
  return v
}

const near = (a: number, b: number, tol = 1e-9) => Math.abs(a - b) <= tol * Math.max(1, Math.abs(a), Math.abs(b))

/** The exact fraction (denominator ≤ 10^6, or a power of 10) that `v` is, or a failure. */
export function toQ(v: number): Q {
  for (let d = 1; d <= 1000; d++) {
    const n = Math.round(v * d)
    if (near(n / d, v, 1e-10)) return new Q(BigInt(n), BigInt(d))
  }
  for (let d = 10_000; d <= 100_000_000; d *= 10) {
    const n = Math.round(v * d)
    if (near(n / d, v, 1e-12)) return new Q(BigInt(n), BigInt(d))
  }
  fail(`${v} is not a simple fraction`)
}

/** `x` with `f(x) = 0` when f is linear in x. */
function linearRoot(f: (x: number) => number): number {
  const f0 = f(0)
  const f1 = f(1)
  if (near(f0, f1)) fail('not linear')
  return f0 / (f0 - f1)
}

/** `lhs = rhs` in `letter`: exponentials compared by logarithms, logarithms by powers. */
function solveEq(lhs: string, rhs: string, letter: string): number {
  const at = (side: string, x: number) => ev(side, { [letter]: x })
  const log = /^log([₀-₉]+) (.+)$/.exec(lhs)
  let x: number
  if (log) {
    const b = Number([...log[1]].map((c) => SUB.indexOf(c)).join(''))
    const target = Math.pow(b, ev(rhs))
    x = linearRoot((v) => at(log[2], v) - target)
  } else {
    x = linearRoot((v) => Math.log(at(lhs, v)) - Math.log(at(rhs, v)))
  }
  if (!near(at(lhs, x), at(rhs, x), 1e-7)) fail(`root ${x} does not solve ${lhs} = ${rhs}`)
  return x
}

const ints = (s: string): Q[] => s.split(', ').map((t) => parseQ(t.trim()) ?? fail(`term ${t}`))

// ------------------------------------------------------------------ handlers

export function solveExpLog(skill: string, q: ExpLogQuestion): ExpLogSol {
  const e = q.expression.trim()
  const en = q.prompt.en
  switch (skill) {
    case 'powers_exponent_rules': {
      const [lhs, rhs] = splitLast(e, ' = ')
      const l = ev(lhs.replace(/a/g, '2'))
      if (rhs === '?') return { q: toQ(l) }
      const base = ev(rhs.replace(/\^\?$/, '').replace(/a/g, '2'))
      return { q: toQ(Math.log(l) / Math.log(base)) }
    }
    case 'log_basics': {
      const [lhs, rhs] = splitLast(e, ' = ')
      if (rhs === '?') return /Which expression/.test(en) ? { value: ev(lhs) } : { q: toQ(ev(lhs)) }
      const m = /^log([₀-₉]+) \?$/.exec(rhs) ?? fail(`log rule ${e}`)
      const b = Number([...m[1]].map((c) => SUB.indexOf(c)).join(''))
      return { q: toQ(Math.pow(b, ev(lhs))) }
    }
    case 'exponential_equations': {
      const eq = e.replace(/ → x = \?$/, '')
      const [l, r] = eq.split(' = ')
      const x = solveEq(l, r, 'x')
      return q.kind === 'choice' && /exact value/.test(en) ? { value: x } : { q: toQ(x) }
    }
    case 'growth_decay': {
      const [given, asked] = splitLast(e, ' → ')
      const rhs = (f: string) => f.slice(f.indexOf(' = ') + 3)
      if (asked === '?%') {
        const factor = ev(rhs(given).split(' × ')[1].replace(/\^t$/, ''))
        return { q: toQ(Math.abs(factor - 1) * 100) }
      }
      if (asked === 't = ?') {
        const [f1, f2] = given.split(', ')
        return { q: toQ(solveEq(rhs(f1), rhs(f2), 't')) }
      }
      const t = (/\((\d+)\) = \?$/.exec(asked) ?? fail(`growth ${e}`))[1]
      const v = ev(rhs(given), { t: Number(t) })
      return /Round to 1 decimal place/.test(en) ? { approx: v } : { q: toQ(v) }
    }
    case 'series_sums': {
      if (e.includes(' → ')) {
        const [given, asked] = splitLast(e, ' → ')
        const ts = ints(given.replace(/, …$/, ''))
        const [a, b, c] = ts
        const arith = b.sub(a).eq(c.sub(b))
        // An arithmetic series may start at 0 (no ratio then).
        const r = arith ? Q.ONE : b.div(a)
        if (!arith && !c.div(b).eq(r)) fail(`neither arithmetic nor geometric: ${e}`)
        if (asked === 'S(∞) = ?') {
          if (arith || r.toNumber() <= -1 || r.toNumber() >= 1) fail(`no sum to infinity: ${e}`)
          return { q: a.div(Q.ONE.sub(r)) }
        }
        const n = Number((/^S\((\d+)\) = \?$/.exec(asked) ?? fail(`series ${e}`))[1])
        let s = Q.ZERO
        let x = a
        for (let k = 0; k < n; k++) {
          s = s.add(x)
          x = arith ? x.add(b.sub(a)) : x.mul(r)
        }
        return { q: s }
      }
      const m = /^(.+) \+ … \+ (\S+) = \?$/.exec(e) ?? fail(`written series ${e}`)
      const ts = m[1].split(' + ').map((t) => parseQ(t) ?? fail(`term ${t}`))
      const last = parseQ(m[2]) ?? fail(`last ${m[2]}`)
      const d = ts[1].sub(ts[0])
      if (!ts[2].sub(ts[1]).eq(d) || d.isZero()) fail(`not arithmetic: ${e}`)
      let s = Q.ZERO
      let x = ts[0]
      for (let k = 0; k < 10_000 && x.cmp(last) !== (d.cmp(Q.ZERO) > 0 ? 1 : -1); k++) {
        s = s.add(x)
        x = x.add(d)
      }
      if (!x.sub(d).eq(last)) fail(`${m[2]} is not a term of ${e}`)
      return { q: s }
    }
  }
  fail(`no world 14 solver for ${skill}`)
}

function splitLast(s: string, sep: string): [string, string] {
  const k = s.lastIndexOf(sep)
  if (k < 0) fail(`no ${sep} in ${s}`)
  return [s.slice(0, k), s.slice(k + sep.length)]
}

/** Does `s` (a typed answer or a choice) say what `sol` found? */
export function expLogMatches(sol: ExpLogSol, s: string): boolean {
  const t = s.trim()
  if ('q' in sol) return parseQ(t)?.eq(sol.q) ?? false
  if ('approx' in sol) {
    const v = parseQ(t)
    return v !== null && Math.abs(v.toNumber() - sol.approx) <= 0.05 + 1e-9
  }
  try {
    return near(ev(t), sol.value)
  } catch {
    return false
  }
}

/** Typed answer text. */
export function expLogTyped(sol: ExpLogSol, input: string | undefined): string {
  if ('q' in sol) return input === 'decimal' ? (sol.q.toDecimal() ?? fail(`${sol.q} has no exact decimal`)) : sol.q.toString()
  if ('approx' in sol) return sol.approx.toFixed(1)
  fail('an expression answer for a typed question')
}

/** Comparison key of a match item: left items are evaluated (equations solved), right ones read. */
export function expLogItemKey(skill: string, item: string, left: boolean): string {
  const s = item.trim()
  if (!left) return (parseQ(s) ?? fail(`value ${s}`)).toString()
  if (skill === 'exponential_equations') {
    const [l, r] = s.split(' = ')
    return toQ(solveEq(l, r, 'x')).toString()
  }
  return toQ(ev(s)).toString()
}
