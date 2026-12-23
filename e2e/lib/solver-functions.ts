// Independent @deep solver for World 18 (cycle 48, the study of functions: function_domain,
// limits_infinity, asymptotes, growth_intervals, curvature_inflection, complete_graph,
// area_between_curves). Reads only what the client receives (prompt.en, expression, choices, figure,
// match items) with the notation of docs/API.md "World 18 notation". Everything is numeric: the
// function is evaluated near the point, far away, or integrated.

import { Q, fail, parseQ } from './solver-core'
import { ev } from './solver-advcalc'

export const FUNCTION_SKILLS = [
  'function_domain',
  'limits_infinity',
  'asymptotes',
  'growth_intervals',
  'curvature_inflection',
  'complete_graph',
  'area_between_curves',
]

export type FunctionQuestion = {
  kind: string
  input?: string
  prompt: { en: string }
  expression: string
  choices?: string[] | null
  figure?: Record<string, any> | null
}
/** A number, or a test for the right choice. */
export type FunctionSol = { n: number } | { pick: (choice: string) => boolean }
type Fn = (x: number) => number

const near = (a: number, b: number, tol = 1e-7) => Math.abs(a - b) <= tol * Math.max(1, Math.abs(a), Math.abs(b))
const num = (s: string): number => parseQ(s)?.toNumber() ?? fail(`not a number: ${s}`)
const fn = (src: string): Fn => (x) => {
  const v = ev(src, x)
  return Number.isFinite(v) ? v : NaN
}
const range = (a: number, b: number, step: number) => Array.from({ length: Math.round((b - a) / step) + 1 }, (_, k) => a + k * step)
const GRID = range(-20, 20, 0.25)
const WHOLE = range(-30, 30, 1)
const minus = (v: number) => String(v).replace('-', '−')

const snap = (v: number, eps: number) => (Math.abs(v) < eps ? 0 : v)
const slope = (f: Fn): Fn => (x) => snap((f(x + 1e-3) - f(x - 1e-3)) / 2e-3, 1e-4)
const bend = (f: Fn): Fn => (x) => snap((f(x + 1e-2) - 2 * f(x) + f(x - 1e-2)) / 1e-4, 1e-3)
/** Where g changes its sign, among the quarters. */
const changes = (g: Fn) => GRID.filter((x) => Math.sign(g(x - 0.01)) * Math.sign(g(x + 0.01)) < 0)
const poles = (f: Fn) => WHOLE.filter((a) => Math.abs(f(a + 1e-7)) > 1e4)
const zeros = (f: Fn) => WHOLE.filter((x) => Math.abs(f(x)) < 1e-9)

/** Does x meet `x ≥ −2, x ≠ 1` or `−1 < x < 3`? */
function meets(cond: string, x: number): boolean {
  if (cond === 'all_reals') return true
  return cond.split(', ').every((c) => {
    const w = c.split(' ')
    const val = (t: string) => (t === 'x' ? x : num(t))
    for (let i = 0; i + 2 < w.length; i += 2) {
      const [a, b] = [val(w[i]), val(w[i + 2])]
      const ok = { '>': a > b, '<': a < b, '≥': a >= b, '≤': a <= b, '≠': a !== b }[w[i + 1]]
      if (ok === undefined) fail(`condition ${cond}`)
      if (!ok) return false
    }
    return true
  })
}

const polyFn = (cs: number[]): Fn => (x) => cs.reduceRight((v, c) => v * x + c, 0)
/** Points of the curve(s) of a `graph`. */
function drawn(fig: any): [number, number][] {
  if (fig?.type !== 'graph') return fail('no graph')
  if (fig.poly) return range(-5, 5, 0.25).map((x) => [x, polyFn(fig.poly)(x)])
  return fig.curves.flatMap((c: any) => c.points)
}
const sameGraph = (fig: any, f: Fn) => drawn(fig).every(([x, y]) => Math.abs(f(x) - y) < 0.01 + 0.002 * y * y)

/** The function of a drawing without a formula (a branch curve: line + r/(x − c)). */
function functionOf(fig: any): Fn {
  if (fig?.poly) return polyFn(fig.poly)
  const c = fig.lines.find((l: any) => l.kind === 'vertical').at
  const end = fig.lines.find((l: any) => l.kind !== 'vertical')
  const line = (x: number) => end.at + (end.slope ?? 0) * x
  const [x, y] = drawn(fig).find((p) => Math.abs(p[0] - c) > 0.9 && Math.abs(p[0] - c) < 1.6) ?? fail('no point near x = c')
  const r = Math.round((y - line(x)) * (x - c))
  return (t) => line(t) + r / (t - c)
}

/** `max:2`, `falls:−1 < x < 3`, `horizontal:3`… */
function isTrue(s: string, f: Fn): boolean {
  const [kind, arg] = s.split(':')
  const [d, b] = [slope(f), bend(f)]
  const all = (ok: (x: number) => boolean) => GRID.filter((x) => meets(arg, x) && meets(arg, x - 0.1) && meets(arg, x + 0.1)).every(ok)
  switch (kind) {
    case 'max':
      return d(num(arg)) === 0 && b(num(arg)) < 0
    case 'min':
      return d(num(arg)) === 0 && b(num(arg)) > 0
    case 'inflection':
      return b(num(arg)) === 0 && b(num(arg) + 0.5) * b(num(arg) - 0.5) < 0
    case 'grows':
      return all((x) => d(x) > 0)
    case 'falls':
      return all((x) => d(x) < 0)
    case 'up':
      return all((x) => b(x) > 0)
    case 'down':
      return all((x) => b(x) < 0)
    case 'vertical':
      return poles(f).includes(num(arg))
    case 'horizontal':
      return Math.abs(f(1e6) - num(arg)) < 1e-3
    case 'cuts_x':
      return Math.abs(f(num(arg))) < 1e-9
    case 'cuts_y':
      return Math.abs(f(0) - num(arg)) < 1e-9
  }
  return fail(`statement ${s}`)
}

function limitValue(src: string): number {
  const m = /^lim x→(\S+) (.*?)(?: = \?)?$/.exec(src) ?? fail(`not a limit: ${src}`)
  const f = fn(m[2])
  if (m[1] === '+∞') return f(1e6)
  if (m[1] === '−∞') return f(-1e6)
  const side = m[1].endsWith('⁺') ? 1e-6 : m[1].endsWith('⁻') ? -1e-6 : fail(m[1])
  return f(num(m[1].slice(0, -1)) + side)
}
function limitText(y: number): string {
  if (Math.abs(y) > 1e5) return y > 0 ? '+∞' : '−∞'
  for (let d = 1; d <= 12; d++) if (Math.abs(y * d - Math.round(y * d)) < 2e-3) return Q.of(Math.round(y * d) + 0).div(Q.of(d)).toString()
  return fail(`limit ${y}`)
}

function areas(q: FunctionQuestion): FunctionSol {
  const [a, b] = q.expression.replace(' → A = ?', '').split(', ')
  const [f, g] = [fn(a.slice(4)), fn(b.slice(4))]
  const cuts = zeros((x) => f(x) - g(x))
  const [lo, hi] = [cuts[0], cuts[cuts.length - 1]]
  const gap: Fn = (x) => Math.abs(f(x) - g(x))
  if (q.prompt.en.includes('Between which')) return { pick: (c) => c === `${minus(lo)} ≤ x ≤ ${minus(hi)}` }
  if (q.prompt.en.includes('Which integral')) {
    return {
      pick: (c) => {
        const m = /^∫_(\S+?)\^(\S+) \((.*)\) dx$/.exec(c) ?? fail(`integral ${c}`)
        return num(m[1]) === lo && num(m[2]) === hi && GRID.filter((x) => x > lo && x < hi).every((x) => near(ev(m[3], x), gap(x)))
      },
    }
  }
  // Simpson between each two crossings (exact for cubics).
  let s = 0
  for (let k = 1; k < cuts.length; k++) {
    const [u, v] = [cuts[k - 1], cuts[k]]
    const m = (u + v) / 2
    s += (Math.abs(f(u) - g(u) + 4 * (f(m) - g(m)) + f(v) - g(v)) * (v - u)) / 6
  }
  return { n: s }
}

export function solveFunction(skill: string, q: FunctionQuestion): FunctionSol {
  const has = (t: string) => q.prompt.en.includes(t)
  if (skill === 'limits_infinity') {
    const t = limitText(limitValue(q.expression))
    return { pick: (c) => c === t || (parseQ(c) && parseQ(t) ? num(c) === num(t) : false) }
  }
  if (skill === 'area_between_curves') return areas(q)
  if (has('Which function')) return { pick: (c) => sameGraph(q.figure, fn(c)) }

  let [body, at] = q.expression.split(' → ')[0].split(', x = ')
  const [name, src] = body.split(' = ')
  const f = body === 'y = f(x)' ? functionOf(q.figure) : fn(src)
  const one = (v: number[]): FunctionSol => (v.length === 1 ? { n: v[0] } : fail(`${v.length} values for ${q.expression}`))
  const set = (v: number[]): FunctionSol => ({ pick: (c) => c === `{${v.map(minus).join(', ')}}` })
  const [d, b] = [slope(f), bend(f)]
  const whole = (g: Fn, up: boolean): FunctionSol => ({ pick: (c) => GRID.filter((x) => g(x) !== 0).every((x) => meets(c, x) === g(x) > 0 === up) })

  if (has('statement')) return { pick: (c) => isTrue(c, f) }
  if (has('Which graph')) return { pick: (c) => sameGraph(q.figure?.graphs['abcd'.indexOf(c.slice(-1))], f) }
  if (has('not in the domain')) {
    const v = WHOLE.filter((x) => Number.isNaN(f(x)))
    return has('Which values') ? set(v) : one(v)
  }
  if (has('What is the domain')) return { pick: (c) => GRID.every((x) => meets(c, x) === !Number.isNaN(f(x))) }
  if (has('cut the x-axis')) return has('which values') ? set(zeros(f)) : one(zeros(f))
  if (has('cut the y-axis')) return { n: f(0) }
  if (has('vertical asymptote')) return one(poles(f))
  if (has('horizontal asymptote')) return { n: Math.round(f(1e6)) + 0 }
  if (has('oblique asymptote')) return { pick: (c) => [1e5, -1e5].every((x) => Math.abs(f(x) - ev(c.slice(4), x)) < 1e-2) }
  if (has('all the asymptotes')) {
    const t = [...poles(f).map((x) => `x = ${minus(x)}`), `y = ${minus(Math.round(f(1e6)) + 0)}`].join(', ')
    return { pick: (c) => c === t }
  }
  if (has('growing or falling')) {
    const x = num(at)
    const t = d(x) > 0 ? 'grows' : d(x) < 0 ? 'falls' : b(x) < 0 ? 'maximum' : 'minimum'
    return { pick: (c) => c === t }
  }
  if (has('interval where f')) return whole(d, has('grows'))
  if (has('interval where the graph opens')) return whole(b, has('upwards'))
  const up = has('maximum') ? 1 : -1
  if (name === 'f′(x)') return one(changes(f).filter((x) => f(x - 0.1) * up > 0))
  if (has('y-coordinate')) return { n: f(changes(d).find((x) => d(x - 0.1) * up > 0) ?? fail('no turning point')) }
  if (name === 'f″(x)') return one(changes(f))
  if (has('inflection point')) {
    const x = changes(b)
    if (has('At which x')) return one(x)
    return { pick: (c) => c === `(${minus(x[0])}, ${minus(Math.round(f(x[0])) + 0)})` }
  }
  if (has('open at')) {
    const v = b(at !== undefined ? num(at) : q.figure!.points[0].x)
    const t = v > 0 ? 'opens_up' : v < 0 ? 'opens_down' : 'inflection'
    return { pick: (c) => c === t }
  }
  return fail(`unknown question: ${q.prompt.en}`)
}

export function functionMatches(sol: FunctionSol, choice: string): boolean {
  return 'pick' in sol ? sol.pick(choice) : parseQ(choice) !== null && near(num(choice), sol.n, 1e-6)
}

export function functionTyped(sol: FunctionSol, q: FunctionQuestion): string {
  // A typed limit is a number.
  if ('pick' in sol) return q.expression.startsWith('lim') ? limitText(limitValue(q.expression)) : fail('a choice question was sent without choices')
  for (let d = 1; d <= 12; d++) {
    const n = Math.round(sol.n * d)
    if (near(n, sol.n * d, 1e-6)) return Q.of(n + 0).div(Q.of(d)).toString()
  }
  return fail(`${sol.n} is not a simple fraction`)
}

/** Match questions: a function ↔ its domain or its far asymptote, a limit ↔ its value. */
export function functionItemKey(skill: string, item: string, left: boolean): string {
  if (skill === 'limits_infinity') return left ? limitText(limitValue(item)) : item.replace('−', item === '−∞' ? '−' : '-')
  if (skill === 'function_domain') {
    const f = fn(item)
    return GRID.map((x) => (left ? !Number.isNaN(f(x)) : meets(item, x)) ? '1' : '0').join('')
  }
  const f = fn(left ? item : item.slice(4))
  return [1e5, -1e5].map((x) => (Math.round(f(x)) + 0).toString()).join()
}
