// Independent @deep solver for linear programming (cycle 49, extra skills of world 17:
// linear_inequalities_plane, feasible_region, linear_programming). Reads only what the client
// receives (prompt.en, expression, choices, figure, match items) with the notation of docs/API.md
// "Linear programming notation". Inequalities are evaluated point by point, drawings compared with
// them over a grid, and the best values come from trying every whole point of the region.

import { fail, parseQ } from './solver-core'

export const LINPROG_SKILLS = ['linear_inequalities_plane', 'feasible_region', 'linear_programming']

export type LinprogQuestion = {
  kind: string
  input?: string
  prompt: { en: string }
  expression: string
  choices?: string[] | null
  figure?: Record<string, any> | null
}
/** A number, a point, or a test for the right choice. */
export type LinprogSol = { n: number } | { p: P } | { pick: (choice: string) => boolean }
type P = [number, number]

const num = (s: string): number => parseQ(s)?.toNumber() ?? fail(`not a number: ${s}`)
const near0 = (v: number, tol = 1e-9) => Math.abs(v) < tol
const range = (a: number, b: number, step = 1) => Array.from({ length: Math.round((b - a) / step) + 1 }, (_, k) => a + k * step)
const wholes = (lo: number, hi: number): P[] => range(lo, hi).flatMap((x) => range(lo, hi).map((y): P => [x, y]))

/** `3x − 2y + 1` at a point. */
function at(text: string, [x, y]: P): number {
  let sum = 0
  for (const m of ` + ${text.replace(/^−/, '− ')}`.replace(/^ \+ − /, ' − ').matchAll(/ ([+−]) (\d*)([xy]?)(?= |$)/g)) {
    if (!m[2] && !m[3]) fail(`linear ${text}`)
    sum += (m[1] === '−' ? -1 : 1) * (m[2] ? Number(m[2]) : 1) * (m[3] === 'x' ? x : m[3] === 'y' ? y : 1)
  }
  return sum
}
function gap(ineq: string, p: P): [number, string] {
  const m = /^(.+) ([≤≥<>]) (.+)$/.exec(ineq) ?? fail(`inequality ${ineq}`)
  return [at(m[1], p) - at(m[3], p), m[2]]
}
function holds(ineq: string, p: P): boolean {
  const [d, op] = gap(ineq, p)
  return op === '≤' ? d <= 0 : op === '≥' ? d >= 0 : op === '<' ? d < 0 : d > 0
}
const onBorder = (ineq: string, p: P) => near0(gap(ineq, p)[0])
const parts = (system: string) => system.split(', ')
const allHold = (system: string, p: P) => parts(system).every((i) => holds(i, p))

function point(s: string): P {
  const m = /^\(?(?:x = )?([−-]?\d+), (?:y = )?([−-]?\d+)\)?$/.exec(s) ?? fail(`point ${s}`)
  return [num(m[1]), num(m[2])]
}

function corner(system: string, p: P): boolean {
  const list = parts(system)
  const slope = (i: string): P => [gap(i, [1, 0])[0] - gap(i, [0, 0])[0], gap(i, [0, 1])[0] - gap(i, [0, 0])[0]]
  const on = list.filter((i) => onBorder(i, p)).map(slope)
  const crossed = on.some((a) => on.some((b) => !near0(a[0] * b[1] - a[1] * b[0])))
  return crossed && list.every((i) => holds(i, p) || onBorder(i, p))
}

function inPolygon(poly: P[], [x, y]: P): boolean {
  let inside = false
  poly.forEach((p, k) => {
    const q = poly[(k + 1) % poly.length]
    if (p[1] > y !== q[1] > y && x < p[0] + ((y - p[1]) / (q[1] - p[1])) * (q[0] - p[0])) inside = !inside
  })
  return inside
}

/** Is the drawing the one of the system: the same shading, and each border solid or dashed as it must be? */
function draws(fig: any, system: string): boolean {
  if (fig?.type !== 'graph' || fig.areas?.length !== 1) return fail('no shaded graph')
  const list = parts(system)
  const [lo, hi] = fig.x_range as P
  if (fig.borders.length !== list.length) return false
  const grid = range(lo + 0.13, hi - 0.12, 0.25).flatMap((x) => range(lo + 0.071, hi - 0.179, 0.25).map((y): P => [x, y]))
  return (
    grid.every((p) => inPolygon(fig.areas[0].points, p) === allHold(system, p)) &&
    list.every((i) => fig.borders.some((b: any) => near0(gap(i, b.from)[0], 1e-3) && near0(gap(i, b.to)[0], 1e-3) && b.dashed === /[<>]/.test(i)))
  )
}

/** The only best one of some points. */
function best(z: string, pts: P[], max: boolean): P {
  const v = pts.map((p) => at(z, p) * (max ? 1 : -1))
  const top = Math.max(...v)
  const hits = pts.filter((_, k) => v[k] === top)
  return hits.length === 1 ? hits[0] : fail(`${hits.length} best points for ${z}`)
}

const ints = (s: string) => (s.match(/\d+/g) ?? []).map(Number)

export function solveLinprog(q: LinprogQuestion): LinprogSol {
  const p = q.prompt.en
  const has = (t: string) => p.includes(t)
  const e = q.expression.split(' → ')[0]
  const asked = () => point(/\([^)]*\)/.exec(p)?.[0] ?? fail(`no point in ${p}`))

  if (has('Which inequality is drawn')) return { pick: (c) => draws(q.figure, c) }
  if (has('Which graph shows')) return { pick: (c) => draws(q.figure?.graphs['abcd'.indexOf(c.slice(-1))], e) }
  if (has('complete the region')) return { pick: (c) => draws(q.figure, e.replace('?', c)) }
  if (has('Which inequality says')) {
    const v = ints(p)
    const ok = ([x, y]: P) => (v.length === 3 ? v[0] * x + v[1] * y <= v[2] : has('at least') ? x + y >= v[0] : x + y <= v[0])
    return { pick: (c) => wholes(0, 25).every((xy) => holds(c, xy) === ok(xy)) }
  }
  if (has('objective function')) {
    const [a, b] = ints(p)
    return { pick: (c) => wholes(0, 6).every(([x, y]) => at(c.slice(4), [x, y]) === a * x + b * y) }
  }
  if (has('value of z at the point')) {
    const [z, xy] = e.split(/, (?=\()/)
    return { n: at(z.slice(4), point(xy)) }
  }
  const k = e.indexOf('z = ')
  if (k >= 0) {
    const [system, z] = [e.slice(0, k).replace(/, $/, ''), e.slice(k + 4)]
    const max = has('greatest')
    if (max === (has('z least') || has('least value') || has('lowest'))) fail(`greatest or least? ${p}`)
    if (/[≤≥]/.test(system)) {
      const xy = best(z, wholes(-2, 45).filter((t) => allHold(system, t)), max)
      return q.input === 'integer' ? { n: at(z, xy) } : { pick: (c) => point(c).join() === xy.join() }
    }
    if (system) return { n: at(z, best(z, system.split(/(?<=\)), /).map(point), max)) }
    const dots: { x: number; y: number; label: string }[] = q.figure?.points ?? fail('no vertices')
    const xy = best(z, dots.map((d): P => [d.x, d.y]), max)
    if (has('At which vertex')) return { pick: (c) => c === dots.find((d) => d.x === xy[0] && d.y === xy[1])?.label }
    return { n: at(z, xy) }
  }
  if (has('Is the point')) {
    const [ok, on] = [holds(e, asked()), onBorder(e, asked())]
    const t = on ? (ok ? 'yes_border' : 'no_border') : ok ? 'yes_inside' : 'no_outside'
    return { pick: (c) => c === t }
  }
  if (has('How is this inequality drawn')) {
    const t = `${/[<>]/.test(e) ? 'dashed' : 'solid'}_${holds(e, [0, 0]) ? 'with' : 'without'}`
    return { pick: (c) => c === t }
  }
  const one = (v: P[], what: string): P => (v.length === 1 ? v[0] : fail(`${v.length} ${what} for ${e}`))
  if (has('cut the x-axis')) return { n: one(range(-60, 60).map((x): P => [x, 0]).filter((t) => onBorder(e, t)), 'cuts')[0] }
  if (has('cut the y-axis')) return { n: one(range(-60, 60).map((y): P => [0, y]).filter((t) => onBorder(e, t)), 'cuts')[1] }
  if (has('do the borders')) return { p: one(wholes(-20, 20).filter((t) => parts(e).every((i) => onBorder(i, t))), 'meeting points') }
  if (has('is a vertex')) return { pick: (c) => corner(e, point(c)) }
  if (has('does it not meet')) return { pick: (c) => !holds(c, asked()) }
  if (has('of these points')) return { pick: (c) => allHold(e, point(c)) !== has('is not a solution') }
  return fail(`unknown question: ${p}`)
}

export function linprogMatches(sol: LinprogSol, choice: string): boolean {
  if ('pick' in sol) return sol.pick(choice)
  return 'p' in sol ? point(choice).join() === sol.p.join() : num(choice) === sol.n
}

export function linprogTyped(sol: LinprogSol): string {
  if ('n' in sol) return String(sol.n)
  return 'p' in sol ? `(${sol.p.join(', ')})` : fail('a choice question was sent without choices')
}

/** Match questions: a point ↔ the value of z there (`z = …` is the expression). */
export function linprogItemKey(expression: string, item: string, left: boolean): string {
  return String(left ? at(expression.slice(4), point(item)) : num(item))
}
