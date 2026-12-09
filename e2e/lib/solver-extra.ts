// Independent @deep solver for the cycle 26 skills (money_change, time_clock, measurement_units,
// sequences, transformations). Reads only what the client receives (prompt.en, expression,
// choices, figure, match/order/number_line items) with the notation of docs/API.md "Cycle 26
// skills notation", and never the server's code or stored answer.

import { Q, fail, parseQ } from './solver-core'

export const EXTRA_SKILLS = ['money_change', 'time_clock', 'measurement_units', 'sequences', 'transformations']

type Fig = Record<string, any> & { type: string }
export type ExtraQuestion = {
  kind: string
  input?: string
  prompt: { en: string }
  expression: string
  choices?: string[] | null
  figure?: Fig | null
}

/** What the handler found: a number, a clock time (minutes past 12), a point, a choice text, or a
 *  formula that must give these terms. */
export type ExtraSol =
  | { q: Q }
  | { time: number }
  | { point: [number, number] }
  | { text: string }
  | { terms: Q[] }

const num = (s: string): Q => parseQ(s.trim()) ?? fail(`bad number ${JSON.stringify(s)}`)
const euros = (s: string): Q => num(s.trim().replace(/\s*€$/, ''))

/** `3:40` (hour 1–12) → minutes past 12. */
export function clockTime(s: string): number {
  const m = /^(\d{1,2}):(\d{2})$/.exec(s.trim()) ?? fail(`bad time ${s}`)
  const h = Number(m[1])
  if (h < 1 || h > 12) fail(`hour ${h}`)
  return (h % 12) * 60 + Number(m[2])
}

/** Any accepted time (`3:05`, `15:05`, `03:05`) on a 12-hour face, or null. */
export function readTime(s: string): number | null {
  const m = /^\s*(\d{1,2}):(\d{2})\s*$/.exec(s)
  if (!m || Number(m[1]) > 23 || Number(m[2]) > 59) return null
  return (Number(m[1]) % 12) * 60 + Number(m[2])
}

export const timeText = (m: number): string => {
  const t = ((m % 720) + 720) % 720
  const h = Math.floor(t / 60)
  return `${h === 0 ? 12 : h}:${String(t % 60).padStart(2, '0')}`
}

/** `(3, −2)` / `(3,-2)` → [3, −2], or null. */
export function readPoint(s: string): [number, number] | null {
  const m = /^\s*\(\s*([−-]?\d+)\s*,\s*([−-]?\d+)\s*\)\s*$/.exec(s)
  if (!m) return null
  const v = (t: string) => Number(t.replace('−', '-'))
  return [v(m[1]), v(m[2])]
}

/** `25 min`, `2 h`, `1 h 35 min` → minutes. */
function duration(s: string): Q {
  const w = s.trim().split(/\s+/)
  let total = Q.ZERO
  for (let i = 0; i < w.length; i += 2) {
    const v = num(w[i])
    if (w[i + 1] === 'h') total = total.add(v.mul(Q.of(60)))
    else if (w[i + 1] === 'min') total = total.add(v)
    else fail(`duration ${s}`)
  }
  return total
}

const UNIT: Record<string, [number, string]> = {
  mm: [1, 'length'], cm: [10, 'length'], m: [1000, 'length'], km: [1000000, 'length'],
  g: [1, 'mass'], kg: [1000, 'mass'], ml: [1, 'volume'], l: [1000, 'volume'],
  min: [1, 'time'], h: [60, 'time'],
}

/** A measurement in its kind's smallest unit (mm, g, ml, min). */
function measure(s: string): { v: Q; kind: string } {
  const t = s.trim()
  if (/ h \d+ min$/.test(t)) return { v: duration(t), kind: 'time' }
  const m = /^(\S+) (\S+)$/.exec(t) ?? fail(`measurement ${s}`)
  const u = UNIT[m[2]] ?? fail(`unit ${m[2]}`)
  return { v: num(m[1]).mul(Q.of(u[0])), kind: u[1] }
}

/** `3n + 2`, `n − 4`, `−2n + 20`, `5n` at n = k. */
export function ruleAt(rule: string, k: number): Q | null {
  const m = /^\s*(−?)(\d*)n(?:\s*([+−])\s*(\d+))?\s*$/.exec(rule)
  if (!m) return null
  let d = Q.of(m[2] === '' ? 1 : Number(m[2]))
  if (m[1]) d = d.neg()
  let c = m[4] ? Q.of(Number(m[4])) : Q.ZERO
  if (m[3] === '−') c = c.neg()
  return d.mul(Q.of(k)).add(c)
}

function terms(s: string): Q[] {
  return s.split(',').map((t) => num(t))
}

/** The image of p under the transformation the English prompt describes. */
export function transform(en: string, [x, y]: [number, number]): [number, number] {
  const p = en.replace(/−/g, '-')
  if (/^Translate /.test(p)) {
    let dx = 0
    let dy = 0
    for (const m of p.matchAll(/(\d+) units? (right|left|up|down)/g)) {
      const k = Number(m[1])
      if (m[2] === 'right') dx += k
      if (m[2] === 'left') dx -= k
      if (m[2] === 'up') dy += k
      if (m[2] === 'down') dy -= k
    }
    if (!dx && !dy) fail(`translation ${en}`)
    return [x + dx, y + dy]
  }
  if (/^Reflect /.test(p)) {
    if (/in the x-axis/.test(p)) return [x, -y]
    if (/in the y-axis/.test(p)) return [-x, y]
    const m = /in the line ([xy]) = (-?\d+)/.exec(p) ?? fail(`reflection ${en}`)
    const k = Number(m[2])
    return m[1] === 'x' ? [2 * k - x, y] : [x, 2 * k - y]
  }
  if (/^Rotate /.test(p) && /about the origin/.test(p)) {
    if (/180°/.test(p)) return [-x, -y]
    if (/90° clockwise/.test(p)) return [y, -x]
    if (/90° anticlockwise/.test(p)) return [-y, x]
  }
  fail(`transformation ${en}`)
}

const fix0 = (v: number) => (Object.is(v, -0) ? 0 : v)

/** A point named `name` in `A(1, 1), B(4, 1), C(1, 3)`. */
function namedPoint(list: string, name: string): [number, number] {
  const m = new RegExp(`(?:^|, )${name}(\\([^)]*\\))`).exec(list) ?? fail(`no point ${name} in ${list}`)
  return readPoint(m[1]) ?? fail(`bad point ${m[1]}`)
}

export function solveExtra(skill: string, q: ExtraQuestion): ExtraSol {
  const e = q.expression.trim()
  const en = q.prompt.en
  switch (skill) {
    case 'money_change': {
      if (e === '? €') {
        if (q.figure?.type !== 'coins') fail('coins figure missing')
        const cents = (q.figure.items as number[]).reduce((a, b) => a + b, 0)
        return { q: new Q(BigInt(cents), 100n) }
      }
      const body = e.replace(/\s*=\s*\?$/, '')
      if (body.includes(' ÷ ')) {
        const [a, b] = body.split(' ÷ ')
        const k = euros(a).div(euros(b))
        if (!k.isInt()) fail(`not a whole number of coins: ${e}`)
        return { q: k }
      }
      if (body.includes(' − ')) {
        const [a, b] = body.split(' − ')
        return { q: euros(a).sub(euros(b)) }
      }
      return { q: body.split(' + ').map(euros).reduce((a, b) => a.add(b), Q.ZERO) }
    }
    case 'time_clock': {
      const dm = /^(\S+) → (\S+) = \? min$/.exec(e)
      if (dm) return { q: Q.of(clockTime(dm[2]) - clockTime(dm[1])) }
      let start: number
      let rest: string
      if (q.figure?.type === 'clock') {
        start = (q.figure.hour % 12) * 60 + q.figure.minute
        rest = e
      } else {
        const sp = e.indexOf(' ')
        start = clockTime(e.slice(0, sp))
        rest = e.slice(sp + 1)
      }
      if (rest === '?') return { time: start }
      const sm = /^([+−]) (.+) = \?$/.exec(rest) ?? fail(`time ${e}`)
      const d = duration(sm[2]).toNumber()
      return { time: (((start + (sm[1] === '+' ? d : -d)) % 720) + 720) % 720 }
    }
    case 'measurement_units': {
      const cm = /^(.+) = \? (\S+)$/.exec(e)
      if (cm) {
        const [lhs, unit] = [cm[1], cm[2]]
        const to = UNIT[unit] ?? fail(`unit ${unit}`)
        let v: Q
        const op = / ([+−]) (?=\d)/.exec(lhs)
        if (op) {
          const a = measure(lhs.slice(0, op.index))
          const b = measure(lhs.slice(op.index + 3))
          if (a.kind !== b.kind || a.kind !== to[1]) fail(`mixed kinds ${e}`)
          v = op[1] === '+' ? a.v.add(b.v) : a.v.sub(b.v)
        } else {
          const a = measure(lhs)
          if (a.kind !== to[1]) fail(`kind ${e}`)
          v = a.v
        }
        return { q: v.div(Q.of(to[0])) }
      }
      const items = e.split(', ')
      const vals = items.map(measure)
      if (vals.some((v) => v.kind !== vals[0].kind)) fail(`mixed kinds ${e}`)
      const most = /longest|heaviest/.test(en)
      if (!most && !/shortest|lightest/.test(en)) fail(`which? ${en}`)
      const best = vals.reduce((a, b) => ((most ? b.v.cmp(a.v) > 0 : b.v.cmp(a.v) < 0) ? b : a))
      const hits = items.filter((_, i) => vals[i].v.eq(best.v))
      if (hits.length !== 1) fail(`tie in ${e}`)
      return { text: hits[0] }
    }
    case 'sequences': {
      const rm = /^(.+) → a\(n\) = \?$/.exec(e)
      if (rm) return { terms: terms(rm[1]) }
      const nm = /^a\(n\) = (.+) → a\((\d+)\) = \?$/.exec(e)
      if (nm) return { q: ruleAt(nm[1], Number(nm[2])) ?? fail(`rule ${nm[1]}`) }
      const wm = /^a\(n\) = (.+) = (\S+) → n = \?$/.exec(e)
      if (wm) {
        const val = num(wm[2])
        for (let k = 1; k <= 1000; k++) if ((ruleAt(wm[1], k) ?? fail(`rule ${wm[1]}`)).eq(val)) return { q: Q.of(k) }
        fail(`no n for ${e}`)
      }
      const parts = e.split(', ')
      const hole = parts.indexOf('?')
      if (hole < 0) fail(`sequence ${e}`)
      const known = parts.map((p, i) => ({ i, p })).filter((k) => k.p !== '?').map((k) => ({ i: k.i, v: num(k.p) }))
      const [a, b] = known
      const d = b.v.sub(a.v).div(Q.of(b.i - a.i))
      if (known.every((k) => k.v.eq(a.v.add(d.mul(Q.of(k.i - a.i)))))) return { q: a.v.add(d.mul(Q.of(hole - a.i))) }
      // geometric: same ratio, next term
      if (hole !== parts.length - 1) fail(`not arithmetic: ${e}`)
      const r = b.v.div(a.v)
      for (let i = 1; i < known.length; i++) if (!known[i].v.eq(known[i - 1].v.mul(r))) fail(`neither arithmetic nor geometric: ${e}`)
      return { q: known[known.length - 1].v.mul(r) }
    }
    case 'transformations': {
      const m = /^(.+) → (\S+)′ = \?$/.exec(e) ?? fail(`transformation ${e}`)
      const [x, y] = transform(en, namedPoint(m[1], m[2]))
      return { point: [fix0(x), fix0(y)] }
    }
  }
  fail(`not a cycle 26 skill: ${skill}`)
}

/** Does `s` (a typed answer or a choice) say what `sol` found? */
export function extraMatches(sol: ExtraSol, s: string): boolean {
  if ('q' in sol) return parseQ(s)?.eq(sol.q) ?? false
  if ('time' in sol) return readTime(s) === sol.time
  if ('point' in sol) {
    const p = readPoint(s)
    return !!p && p[0] === sol.point[0] && p[1] === sol.point[1]
  }
  if ('text' in sol) return s.trim() === sol.text
  return sol.terms.every((t, i) => ruleAt(s, i + 1)?.eq(t) ?? false)
}

/** Typed answer text (`decimal` inputs as exact decimals). */
export function extraTyped(sol: ExtraSol, input: string | undefined): string {
  if ('q' in sol) return input === 'decimal' ? (sol.q.toDecimal() ?? fail(`${sol.q} has no exact decimal`)) : sol.q.toString()
  if ('time' in sol) return timeText(sol.time)
  if ('point' in sol) return `(${sol.point[0]}, ${sol.point[1]})`
  fail('a choice answer for a typed question')
}

/** Comparison key of a match item, and value of an order item. */
export function extraItemKey(skill: string, q: ExtraQuestion, item: string): string {
  const s = item.trim()
  switch (skill) {
    case 'money_change':
      return s.split(' + ').map(euros).reduce((a, b) => a.add(b), Q.ZERO).toString()
    case 'time_clock': {
      const m = /^(\S+) ([+−]) (.+)$/.exec(s)
      if (m) {
        const d = duration(m[3]).toNumber()
        return timeText(clockTime(m[1]) + (m[2] === '+' ? d : -d))
      }
      return s.includes(':') ? timeText(clockTime(s)) : duration(s).toString()
    }
    case 'measurement_units':
      return measure(s).v.toString()
    case 'sequences': {
      // a sequence or a rule, keyed by its first three terms
      if (s.includes('n')) return [1, 2, 3].map((k) => (ruleAt(s, k) ?? fail(`rule ${s}`)).toString()).join(',')
      return terms(s).slice(0, 3).map(String).join(',')
    }
    case 'transformations': {
      const m = /^([A-Z])(\(.*\))$/.exec(s)
      const p = m ? transform(q.prompt.en, readPoint(m[2]) ?? fail(`point ${s}`)) : (readPoint(s) ?? fail(`point ${s}`))
      return `${fix0(p[0])},${fix0(p[1])}`
    }
  }
  fail(`not a cycle 26 skill: ${skill}`)
}

export function extraOrderValue(skill: string, item: string): number {
  const s = item.trim()
  if (skill === 'money_change') return euros(s).toNumber()
  if (skill === 'time_clock') return duration(s).toNumber()
  if (skill === 'measurement_units') return measure(s).v.toNumber()
  fail(`no order items for ${skill}`)
}

/** A wrong typed answer of the same format (time +7 minutes, point moved right). */
export function extraWrongTyped(input: string | undefined, right: string): string | null {
  if (input === 'time') return timeText((readTime(right) ?? fail(`time ${right}`)) + 7)
  if (input === 'point') {
    const p = readPoint(right) ?? fail(`point ${right}`)
    return `(${p[0] + 1}, ${p[1]})`
  }
  return null
}
