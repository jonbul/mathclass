// Small, independent answer finder for the skills the UI suites play (count_to_20, before_after,
// compare_numbers, times tables, world-2 arithmetic, …). It works from the question JSON the API
// sent to the page (prompt/expression/choices/items), never from the server's answer.
// The full per-skill solver for @deep lives in lib/solver* (Backend); this one only needs to be
// right for the UI flows and returns null when it does not recognise a question.

export type Q = {
  id: string
  index?: number
  kind: 'numeric' | 'choice' | 'match' | 'order' | 'number_line'
  input?: string
  prompt: Record<string, string>
  expression: string
  choices?: string[] | null
  match?: { left: string[]; right: string[] }
  order?: { items: string[]; direction: 'asc' | 'desc' }
  number_line?: { min: string; max: string; step: string; labels: string[] }
}

const MINUS = /−/g

/** Value of a maths token/expression: integers, decimals, a/b, ×, ÷, +, −, ^, √, %, brackets. */
export function value(src: string): number {
  const s = src.replace(MINUS, '-').replace(/×/g, '*').replace(/÷/g, '/').replace(/\s+/g, '')
  let i = 0
  const peek = () => s[i]
  const eat = (c: string) => (s[i] === c ? (i++, true) : false)
  function num(): number {
    const m = /^\d+(\.\d+)?/.exec(s.slice(i))
    if (!m) throw new Error(`cannot read "${src}" at ${i}`)
    i += m[0].length
    return Number(m[0])
  }
  function atom(): number {
    if (eat('(')) {
      const v = sum()
      if (!eat(')')) throw new Error(`missing ) in "${src}"`)
      return v
    }
    if (eat('√')) return Math.sqrt(atom())
    if (eat('-')) return -pow()
    return num()
  }
  function pow(): number {
    let v = atom()
    if (eat('%')) v /= 100
    if (eat('^')) v = v ** pow()
    return v
  }
  function prod(): number {
    let v = pow()
    for (;;) {
      if (eat('*')) v *= pow()
      else if (eat('/')) v /= pow()
      else return v
    }
  }
  function sum(): number {
    let v = prod()
    for (;;) {
      if (eat('+')) v += prod()
      else if (peek() === '-') {
        i++
        v -= prod()
      } else return v
    }
  }
  const v = sum()
  if (i !== s.length) throw new Error(`trailing input in "${src}"`)
  return v
}

const tryValue = (s: string): number | null => {
  try {
    const v = value(s)
    return Number.isFinite(v) ? v : null
  } catch {
    return null
  }
}

const near = (a: number, b: number) => Math.abs(a - b) < 1e-9

/** Number shown as an answer string (integers plain, otherwise up to 6 decimals). */
function fmt(v: number): string {
  if (near(v, Math.round(v))) return String(Math.round(v))
  return String(Number(v.toFixed(6)))
}

/** Solve "L = R" where exactly one side contains a single `?` and the rest is arithmetic (linear in ?). */
function solveEquation(expr: string): number | null {
  const parts = expr.split('=')
  if (parts.length !== 2 || (expr.match(/\?/g) ?? []).length !== 1) return null
  const f = (x: number) => {
    const l = tryValue(parts[0].replace('?', `(${x})`))
    const r = tryValue(parts[1].replace('?', `(${x})`))
    return l === null || r === null ? null : l - r
  }
  const f0 = f(0)
  const f1 = f(1)
  if (f0 === null || f1 === null || near(f0, f1)) {
    // maybe ? is a divisor: try small integers
    for (let x = 1; x <= 1000; x++) {
      const v = f(x)
      if (v !== null && near(v, 0)) return x
    }
    return null
  }
  const x = -f0 / (f1 - f0)
  const check = f(x)
  return check !== null && Math.abs(check) < 1e-6 ? x : null
}

/** The number a "value" expression stands for: ★★★ ★ (count), ■■■□□ (shaded fraction), plain maths. */
function targetValue(expr: string): number | null {
  const e = expr.trim()
  if (/★/.test(e)) return (e.match(/★/g) ?? []).length
  if (/[■□]/.test(e)) return (e.match(/■/g) ?? []).length / (e.match(/[■□]/g) ?? []).length
  let m = /^(-?\d+), \?$/.exec(e.replace(MINUS, '-'))
  if (m) return Number(m[1]) + 1
  m = /^\?, (-?\d+)$/.exec(e.replace(MINUS, '-'))
  if (m) return Number(m[1]) - 1
  return tryValue(e)
}

function sequenceNext(expr: string): number | null {
  // "2, 4, 6, ?" / "?, 10, 15" / "3, ?, 7"
  const parts = expr.replace(MINUS, '-').split(',').map((p) => p.trim())
  if (parts.length < 2 || parts.filter((p) => p === '?').length !== 1) return null
  const nums = parts.map((p) => (p === '?' ? null : Number(p)))
  if (nums.some((n) => n !== null && !Number.isFinite(n))) return null
  const known = nums.map((n, i) => [i, n] as const).filter(([, n]) => n !== null) as [number, number][]
  if (known.length < 2) {
    // "x, ?" / "?, x" handled by targetValue
    return null
  }
  const [i0, v0] = known[0]
  const [i1, v1] = known[1]
  const step = (v1 - v0) / (i1 - i0)
  const qi = nums.indexOf(null)
  return v0 + step * (qi - i0)
}

/**
 * The digit a place-value question asks for: ones, tens ("tens" / "tens digit") or hundreds of the whole
 * number shown. `undefined` when the prompt is not about place value, `null` when it is but the
 * number is not a plain whole number (the finder then does not know the answer).
 */
export function placeValue(expression: string, promptEn: string): number | null | undefined {
  const p = promptEn.toLowerCase()
  const place = /\bhundreds\b/.test(p) ? 2 : /\btens\b/.test(p) ? 1 : /\bones\b/.test(p) ? 0 : -1
  if (place < 0 || !/\b(?:how many|digit)\b/.test(p)) return undefined
  const m = /^\d+$/.exec(expression.trim())
  if (!m) return null
  return Math.floor(Number(m[0]) / 10 ** place) % 10
}

/** Answer for a typed or choice question, as the string to type/pick; null when unknown. */
export function solveScalar(q: Q): string | null {
  const e = q.expression.trim()
  const en = (q.prompt?.en ?? '').toLowerCase()
  const choices = q.choices ?? null
  // comparison sign: "a ? b" with choices < = >
  if (choices && choices.length === 3 && choices.includes('<') && choices.includes('>')) {
    const m = /^(.+) \? (.+)$/.exec(e)
    if (m) {
      const a = tryValue(m[1])
      const b = tryValue(m[2])
      if (a !== null && b !== null) return a < b ? '<' : a > b ? '>' : '='
    }
  }
  // biggest / smallest among the choices
  if (choices && /(biggest|largest|greatest|smallest|lowest)/.test(en)) {
    const vals = choices.map((c) => tryValue(c))
    if (vals.every((v) => v !== null)) {
      const want = /(biggest|largest|greatest)/.test(en) ? Math.max(...(vals as number[])) : Math.min(...(vals as number[]))
      return choices[(vals as number[]).findIndex((v) => near(v, want))]
    }
  }
  // place value (world 1): "How many tens / ones / hundreds does this number have?" and "What is the
  // tens digit of 542?" show the bare number; the answer is one digit of it, never the number itself
  const place = placeValue(e, en)
  if (place !== undefined) {
    if (place === null) return null
    return choices ? (choices.find((c) => c.trim() === String(place)) ?? null) : String(place)
  }
  let v: number | null = null
  if (/★/.test(e)) v = (e.match(/★/g) ?? []).length
  else if (/\?/.test(e) && e.includes('=')) v = solveEquation(e)
  else if (/\?/.test(e) && e.includes(',')) v = sequenceNext(e) ?? targetValue(e)
  else if (e && !/[a-z]/i.test(e)) v = tryValue(e)
  if (v === null) return null
  if (choices) {
    const hit = choices.find((c) => {
      const cv = tryValue(c)
      return cv !== null && near(cv, v as number)
    })
    return hit ?? null
  }
  return fmt(v)
}

/** Match answer: for each left index, its right index. */
export function solveMatch(q: Q): number[] | null {
  if (!q.match) return null
  const ctx = q.expression.trim()
  let x: number | null = null
  const mx = /x = (-?\d+)/.exec(ctx.replace(MINUS, '-'))
  if (mx) x = Number(mx[1])
  const ev = (s: string) => {
    let t = s
    if (x !== null) t = t.replace(/(\d)x/g, `$1*(${x})`).replace(/x/g, `(${x})`)
    return tryValue(t)
  }
  const L = q.match.left.map(ev)
  const R = q.match.right.map(ev)
  if (L.some((v) => v === null) || R.some((v) => v === null)) return null
  const out = L.map((l) => R.findIndex((r) => near(r as number, l as number)))
  return out.every((i) => i >= 0) && new Set(out).size === out.length ? out : null
}

/** Order answer: the item indices in the asked order. */
export function solveOrder(q: Q): number[] | null {
  if (!q.order) return null
  const vals = q.order.items.map((s) => tryValue(s))
  if (vals.some((v) => v === null)) return null
  const idx = vals.map((_, i) => i).sort((a, b) => (vals[a] as number) - (vals[b] as number))
  return q.order.direction === 'desc' ? idx.reverse() : idx
}

/** Ticks of a number line (value of tick k = min + k·step). */
export function ticks(q: Q): number[] {
  const nl = q.number_line!
  const min = value(nl.min)
  const max = value(nl.max)
  const step = value(nl.step)
  const out: number[] = []
  for (let k = 0; min + k * step <= max + 1e-9 && k < 100; k++) out.push(min + k * step)
  return out
}

/** Number line answer: the target tick index; null when unknown. */
export function solveNumberLine(q: Q): number | null {
  if (!q.number_line) return null
  const t = targetValue(q.expression)
  if (t === null) return null
  const k = ticks(q).findIndex((v) => near(v, t))
  return k >= 0 ? k : null
}

/** Answer string in the API encoding for any kind (null when unknown). */
export function solve(q: Q): string | null {
  switch (q.kind) {
    case 'match': {
      const m = solveMatch(q)
      return m ? m.join(',') : null
    }
    case 'order': {
      const o = solveOrder(q)
      return o ? o.join(',') : null
    }
    case 'number_line': {
      const k = solveNumberLine(q)
      return k === null ? null : fmt(ticks(q)[k])
    }
    default:
      return solveScalar(q)
  }
}
