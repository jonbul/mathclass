// Independent @deep solver for World 16 (cycle 30: sets_venn, logic_truth_tables,
// matrix_operations, matrix_multiplication, determinants_systems). Reads only what the client
// receives (prompt.en, expression, choices, figure, match items) with the notation of
// docs/API.md "World 16 notation" — never the server's code or stored answer. Sets are bit masks,
// statements are evaluated row by row, matrices are exact fractions (Q).

import { Q, fail, parseQ } from './solver-core'

export const LOGICMAT_SKILLS = [
  'sets_venn',
  'logic_truth_tables',
  'matrix_operations',
  'matrix_multiplication',
  'determinants_systems',
]

export type LogicMatQuestion = {
  kind: string
  input?: string
  prompt: { en: string }
  expression: string
  choices?: string[] | null
  figure?: Record<string, any> | null
}

type M = Q[][]

/** What the handler found. */
export type LogicMatSol =
  | { q: Q } // a number
  | { text: string } // a choice written exactly like this (`T`, `{1, 3}`, `2 × 4`, `not_defined`)
  | { regions: string[]; mask: number } // a set expression covering these Venn regions
  | { vars: string[]; column: boolean[] } // a statement with this truth column
  | { matrix: M } // a matrix (typed canonically or picked among matrix choices)

const num = (s: string): Q => parseQ(s) ?? fail(`number ${s}`)

// ------------------------------------------------------------------ sets

/** Evaluates a set expression (`A ∩ (B ∪ C)`, `(A ∪ B)′`) over bit masks. */
function setEval(src: string, env: Record<string, number>, u: number): number {
  const c = [...src.replace(/\s+/g, '')]
  let i = 0
  const post = (): number => {
    let v: number
    if (c[i] === '(') {
      i++
      v = expr()
      if (c[i] !== ')') fail(`bracket in ${src}`)
      i++
    } else {
      const name = c[i++]
      v = name === 'U' ? u : (env[name] ?? fail(`set ${name} in ${src}`))
    }
    while (c[i] === '′') {
      v = u & ~v
      i++
    }
    return v
  }
  const expr = (): number => {
    let v = post()
    while (i < c.length && '∪∩∖'.includes(c[i])) {
      const op = c[i++]
      const r = post()
      v = op === '∪' ? v | r : op === '∩' ? v & r : v & ~r
    }
    return v
  }
  const v = expr()
  if (i !== c.length) fail(`set expression ${src}`)
  return v
}

function setMask(s: string): number {
  const t = s.trim()
  if (t === '∅') return 0
  const m = /^\{(.*)\}$/.exec(t) ?? fail(`set ${s}`)
  return m[1].split(', ').reduce((acc, x) => acc | (1 << Number(x)), 0)
}

function setText(mask: number): string {
  const items: number[] = []
  for (let k = 0; k < 31; k++) if (mask & (1 << k)) items.push(k)
  return items.length ? `{${items.join(', ')}}` : '∅'
}

/** Venn region keys: every subset of the names in order, `""` first. */
function vennKeys(names: string[]): string[] {
  const out: string[] = []
  for (let m = 0; m < 1 << names.length; m++) out.push(names.filter((_, i) => m & (1 << i)).join(''))
  return out
}

/** Bit k of a set's mask = region `keys[k]` inside it. */
function vennEnv(names: string[]): { keys: string[]; env: Record<string, number>; u: number } {
  const keys = vennKeys(names)
  const env: Record<string, number> = {}
  for (const n of names) env[n] = keys.reduce((acc, k, i) => (k.includes(n) ? acc | (1 << i) : acc), 0)
  return { keys, env, u: (1 << keys.length) - 1 }
}

function setsVenn(q: LogicMatQuestion): LogicMatSol {
  const e = q.expression.trim()
  const fig = q.figure
  if (fig?.type === 'venn') {
    const names: string[] = fig.sets
    const { keys, env, u } = vennEnv(names)
    const shaded: string[] = fig.shaded ?? []
    if (shaded.length) {
      const mask = keys.reduce((acc, k, i) => (shaded.includes(k) ? acc | (1 << i) : acc), 0)
      return { regions: names, mask }
    }
    // `n(A) = 13 → n(A ∖ B) = ?`: the given total minus the printed regions inside it.
    const m = /^n\((.+)\) = (\S+) → n\((.+)\) = \?$/.exec(e) ?? fail(`venn ${e}`)
    const inside = setEval(m[1], env, u)
    const asked = setEval(m[3], env, u)
    const regions: Record<string, string> = fig.regions ?? {}
    const q2 = keys.findIndex((k) => regions[k] === '?')
    if (q2 < 0 || asked !== 1 << q2) fail(`the asked region is not the "?" one: ${e}`)
    let v = num(m[2])
    keys.forEach((k, i) => {
      if (inside & (1 << i) && i !== q2) v = v.sub(num(regions[k] ?? fail(`region ${k}`)))
    })
    return { q: v }
  }
  const [lhs, rhs] = e.split(' → ')
  const asked = rhs.replace(/ = \?$/, '')
  if (lhs.startsWith('n(')) {
    // Inclusion–exclusion, solved as a linear system on the region counts by elimination.
    const facts: Record<string, number> = {}
    for (const f of lhs.split(', ')) {
      const m = /^n\((.+)\) = (\d+)$/.exec(f) ?? fail(`fact ${f}`)
      facts[m[1]] = Number(m[2])
    }
    const names = 'C' in facts ? ['A', 'B', 'C'] : ['A', 'B']
    const { keys, env, u } = vennEnv(names)
    const knownMasks = Object.keys(facts).map((k) => setEval(k, env, u))
    const values = Object.values(facts)
    const target = setEval(asked.slice(2, -1), env, u)
    // Find weights w over the facts with Σ w·mask = target (as region indicator vectors).
    const n = keys.length
    // Write the asked set's region indicator as a combination of the facts' indicators
    // (Gauss–Jordan on [facts | asked], one row per region); its count is the same combination.
    const cols = knownMasks.length
    const aug: number[][] = keys.map((_, r) => [
      ...knownMasks.map((m) => (m & (1 << r) ? 1 : 0)),
      target & (1 << r) ? 1 : 0,
    ])
    let pivotRow = 0
    const pivots: number[] = []
    for (let col = 0; col < cols && pivotRow < n; col++) {
      let p = -1
      for (let r = pivotRow; r < n; r++) if (Math.abs(aug[r][col]) > 1e-9) p = r
      if (p < 0) continue
      ;[aug[p], aug[pivotRow]] = [aug[pivotRow], aug[p]]
      const pv = aug[pivotRow][col]
      for (let j = 0; j <= cols; j++) aug[pivotRow][j] /= pv
      for (let r = 0; r < n; r++)
        if (r !== pivotRow) {
          const f = aug[r][col]
          for (let j = 0; j <= cols; j++) aug[r][j] -= f * aug[pivotRow][j]
        }
      pivots.push(col)
      pivotRow++
    }
    for (let r = pivotRow; r < n; r++) if (Math.abs(aug[r][cols]) > 1e-9) fail(`count not determined: ${e}`)
    let v = 0
    pivots.forEach((col, r) => (v += aug[r][cols] * values[col]))
    return { q: Q.of(Math.round(v)) }
  }
  // Listed sets: `U = {…}, A = {…}, B = {…}`.
  const env: Record<string, number> = {}
  let u = 0
  for (const m of lhs.matchAll(/([A-Z]) = (\{[^}]*\}|∅)/g)) {
    if (m[1] === 'U') u = setMask(m[2])
    else env[m[1]] = setMask(m[2])
  }
  const cnt = /^n\((.+)\)$/.exec(asked)
  if (cnt) {
    let v = setEval(cnt[1], env, u)
    let k = 0
    while (v) {
      k += v & 1
      v >>>= 1
    }
    return { q: Q.of(k) }
  }
  return { text: setText(setEval(asked, env, u)) }
}

// ------------------------------------------------------------------ logic

function stmtEval(src: string, val: Record<string, boolean>): boolean {
  const c = [...src.replace(/\s+/g, '')]
  let i = 0
  const un = (): boolean => {
    const ch = c[i]
    if (ch === '¬') {
      i++
      return !un()
    }
    if (ch === '(') {
      i++
      const v = ex()
      if (c[i] !== ')') fail(`bracket in ${src}`)
      i++
      return v
    }
    i++
    if (!(ch in val)) fail(`letter ${ch} in ${src}`)
    return val[ch]
  }
  const ex = (): boolean => {
    const a = un()
    if (i < c.length && '∧∨→↔'.includes(c[i])) {
      const op = c[i++]
      const b = un()
      return op === '∧' ? a && b : op === '∨' ? a || b : op === '→' ? !a || b : a === b
    }
    return a
  }
  const v = ex()
  if (i !== c.length) fail(`statement ${src}`)
  return v
}

const lettersOf = (s: string) => [...new Set([...s].filter((c) => 'pqr'.includes(c)))].sort()

/** Rows TT…, TF…, …, FF… (first letter slowest). */
function column(s: string, vars: string[]): boolean[] {
  const k = vars.length
  const out: boolean[] = []
  for (let r = 0; r < 1 << k; r++) {
    const val: Record<string, boolean> = {}
    vars.forEach((v, i) => (val[v] = ((r >> (k - 1 - i)) & 1) === 0))
    out.push(stmtEval(s, val))
  }
  return out
}

function logic(q: LogicMatQuestion): LogicMatSol {
  const e = q.expression.trim()
  if (e.endsWith(' ≡ ?')) {
    const f = e.slice(0, -4)
    const vars = lettersOf(f)
    return { vars, column: column(f, vars) }
  }
  const colon = e.indexOf(': ')
  if (colon >= 0) {
    const val: Record<string, boolean> = {}
    for (const part of e.slice(0, colon).split(', ')) {
      const [l, r] = part.split(' = ')
      if (r !== 'T' && r !== 'F') fail(`truth value ${r}`)
      val[l] = r === 'T'
    }
    return { text: stmtEval(e.slice(colon + 2), val) ? 'T' : 'F' }
  }
  const vars = lettersOf(e)
  const rows = /\((\d) rows\)/.exec(q.prompt.en)?.[1]
  if (rows && Number(rows) !== 1 << vars.length) fail(`rows ${rows} for ${e}`)
  return { q: Q.of(column(e, vars).filter(Boolean).length) }
}

// ------------------------------------------------------------------ matrices

export function parseMatrix(s: string): M {
  const t = s.trim()
  if (!t.startsWith('[[') || !t.endsWith(']]')) fail(`matrix ${s}`)
  return t
    .slice(2, -2)
    .split('], [')
    .map((r) => r.split(', ').map(num))
}

function matrices(defs: string): Record<string, M> {
  const out: Record<string, M> = {}
  for (const m of defs.matchAll(/([A-Z]) = (\[\[.*?\]\])(?=, [A-Z] = |$)/g)) out[m[1]] = parseMatrix(m[2])
  return out
}

function mul(a: M, b: M): M {
  if (a[0].length !== b.length) fail('sizes do not match')
  return a.map((row) => b[0].map((_, j) => row.reduce((acc, x, k) => acc.add(x.mul(b[k][j])), Q.ZERO)))
}

const transpose = (a: M): M => a[0].map((_, j) => a.map((r) => r[j]))

/** `A + B`, `2A − 3B`, `−3A`, `Aᵀ`, `AB`, `BA`. */
function matExpr(e: string, env: Record<string, M>): M {
  if (e === 'Aᵀ') return transpose(env.A)
  if (e === 'AB') return mul(env.A, env.B)
  if (e === 'BA') return mul(env.B, env.A)
  let out: M | null = null
  let sign = 1
  for (const tok of e.split(' ')) {
    if (tok === '+') sign = 1
    else if (tok === '−') sign = -1
    else {
      const m = /^(−?\d*)([AB])$/.exec(tok) ?? fail(`term ${tok}`)
      const k = (m[1] === '' ? Q.ONE : m[1] === '−' ? Q.ONE.neg() : num(m[1])).mul(Q.of(sign))
      const x = env[m[2]] ?? fail(`matrix ${m[2]}`)
      const scaled = x.map((r) => r.map((v) => v.mul(k)))
      out = out ? out.map((r, i) => r.map((v, j) => v.add(scaled[i][j]))) : scaled
      sign = 1
    }
  }
  return out ?? fail(`matrix expression ${e}`)
}

function det(m: M): Q {
  if (m.length === 2) return m[0][0].mul(m[1][1]).sub(m[0][1].mul(m[1][0]))
  // Gaussian elimination (not cofactors).
  const a = m.map((r) => [...r])
  let d = Q.ONE
  for (let c = 0; c < a.length; c++) {
    const p = a.findIndex((r, i) => i >= c && !r[c].eq(Q.ZERO))
    if (p < 0) return Q.ZERO
    if (p !== c) {
      ;[a[p], a[c]] = [a[c], a[p]]
      d = d.neg()
    }
    d = d.mul(a[c][c])
    for (let r = c + 1; r < a.length; r++) {
      const f = a[r][c].div(a[c][c])
      a[r] = a[r].map((v, j) => v.sub(f.mul(a[c][j])))
    }
  }
  return d
}

function inverse(a: M): M {
  const d = det(a)
  if (d.eq(Q.ZERO)) fail('singular matrix')
  return [
    [a[1][1].div(d), a[0][1].neg().div(d)],
    [a[1][0].neg().div(d), a[0][0].div(d)],
  ]
}

const sub = (s: string): [number, number] => {
  const d = [...s].map((c) => c.codePointAt(0)! - 0x2080)
  if (d.length !== 2) fail(`subscript ${s}`)
  return [d[0] - 1, d[1] - 1]
}

function matrixSkill(skill: string, q: LogicMatQuestion): LogicMatSol {
  const e = q.expression.trim()
  const [lhs, rhs] = e.split(' → ')
  const asked = (rhs ?? fail(`no → in ${e}`)).replace(/ = \?$/, '')
  const size = /^A: (\d+) × (\d+), B: (\d+) × (\d+)$/.exec(lhs)
  if (size) return { text: size[2] === size[3] ? `${size[1]} × ${size[4]}` : 'not_defined' }
  if (skill === 'determinants_systems' && !lhs.includes('[')) {
    // `2x + y = 5, x − 3y = −1`: elimination.
    const eqs = lhs.split(', ').map((eq) => {
      const m = /^(−?\d*)x ([+−]) (\d*)y = (−?\d+)$/.exec(eq) ?? fail(`equation ${eq}`)
      const a = m[1] === '' ? Q.ONE : m[1] === '−' ? Q.ONE.neg() : num(m[1])
      const b = (m[3] === '' ? Q.ONE : num(m[3])).mul(Q.of(m[2] === '−' ? -1 : 1))
      return [a, b, num(m[4])]
    })
    const [[a1, b1, c1], [a2, b2, c2]] = eqs
    const y = c2.sub(a2.mul(c1).div(a1)).div(b2.sub(a2.mul(b1).div(a1)))
    const x = c1.sub(b1.mul(y)).div(a1)
    return { q: asked === 'x' ? x : y }
  }
  const k = /^A = \[\[k, (.+)\]\]$/.exec(lhs)
  if (k) {
    const [b, c, d] = k[1].split(/\], \[|, /).map(num)
    return { q: b.mul(c).div(d) }
  }
  const env = matrices(lhs)
  if (asked === 'det(A)') return { q: det(env.A) }
  if (asked === 'A⁻¹') return { matrix: inverse(env.A) }
  const inv = /^\(A⁻¹\)(\S\S)$/.exec(asked)
  if (inv) {
    const [i, j] = sub(inv[1])
    return { q: inverse(env.A)[i][j] }
  }
  const entry = /^\((.+)\)(\S\S)$/.exec(asked)
  if (entry) {
    const [i, j] = sub(entry[2])
    return { q: matExpr(entry[1], env)[i][j] }
  }
  return { matrix: matExpr(asked, env) }
}

// ------------------------------------------------------------------ entry points

export function solveLogicMat(skill: string, q: LogicMatQuestion): LogicMatSol {
  switch (skill) {
    case 'sets_venn':
      return setsVenn(q)
    case 'logic_truth_tables':
      return logic(q)
    default:
      return matrixSkill(skill, q)
  }
}

const sameMatrix = (a: M, b: M) =>
  a.length === b.length && a.every((r, i) => r.length === b[i].length && r.every((v, j) => v.eq(b[i][j])))

/** Whether a choice is the right one. */
export function logicMatMatches(sol: LogicMatSol, choice: string): boolean {
  const c = choice.trim()
  if ('q' in sol) return parseQ(c)?.eq(sol.q) ?? false
  if ('text' in sol) return c === sol.text
  if ('regions' in sol) {
    const { env, u } = vennEnv(sol.regions)
    return setEval(c, env, u) === sol.mask
  }
  if ('vars' in sol) {
    if (lettersOf(c).some((l) => !sol.vars.includes(l))) return false
    return column(c, sol.vars).every((v, i) => v === sol.column[i])
  }
  return c.startsWith('[[') && sameMatrix(parseMatrix(c), sol.matrix)
}

/** Canonical matrix answer `[[1, -2], [3/5, 4]]`. */
export function matrixText(m: M): string {
  return `[${m.map((r) => `[${r.map((v) => v.toString()).join(', ')}]`).join(', ')}]`
}

/** Typed answer text. */
export function logicMatTyped(sol: LogicMatSol, input: string | undefined): string {
  if ('q' in sol) return sol.q.toString()
  if ('matrix' in sol) {
    if (input !== 'matrix') fail(`a matrix answer for input ${input}`)
    return matrixText(sol.matrix)
  }
  fail('a text answer for a typed question')
}

/** A wrong typed matrix answer of the right size (first entry + 7). */
export function logicMatWrongTyped(input: string | undefined, right: string): string | null {
  if (input !== 'matrix') return null
  const m = parseMatrix(right)
  m[0][0] = m[0][0].add(Q.of(7))
  return matrixText(m)
}

/** Comparison key of a match item. */
export function logicMatItemKey(skill: string, q: LogicMatQuestion, item: string, left: boolean): string {
  const s = item.trim()
  switch (skill) {
    case 'sets_venn': {
      if (!left) return String(setMask(s))
      const env: Record<string, number> = {}
      let u = 0
      for (const m of q.expression.matchAll(/([A-Z]) = (\{[^}]*\}|∅)/g)) {
        if (m[1] === 'U') u = setMask(m[2])
        else env[m[1]] = setMask(m[2])
      }
      return String(setEval(s, env, u))
    }
    case 'logic_truth_tables': {
      if (q.expression !== '(p, q) = (T, T), (T, F), (F, T), (F, F)') fail(`row order ${q.expression}`)
      if (!left) return s
      return column(s, ['p', 'q'])
        .map((b) => (b ? 'T' : 'F'))
        .join(', ')
    }
    case 'determinants_systems':
      return (left ? det(parseMatrix(s)) : num(s)).toString()
    default: {
      if (!left) return num(s).toString()
      const env = matrices(q.expression)
      const m = /^\((.+)\)(\S\S)$/.exec(s) ?? fail(`entry ${s}`)
      const [i, j] = sub(m[2])
      return matExpr(m[1], env)[i][j].toString()
    }
  }
}
