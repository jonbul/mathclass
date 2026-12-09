// Independent maths core for the @deep solver (cycle 22): exact rationals (bigint), a parser for
// the practice notation (docs/API.md "Expression notation") into an AST, an exact evaluator into
// polynomials in x, and a floating-point evaluator (roots, sin/cos/tan in degrees).
//
// Written from the notation rules and the maths, NOT from the server's stored answer (the solver
// never sees it). Ported in spirit from backend/src/testmath.rs (fval, item_value, solve_order,
// solve_match, tick_of, solve_linear), extended to every skill.

export class SolverError extends Error {}

export function fail(msg: string): never {
  throw new SolverError(msg)
}

// ------------------------------------------------------------------ rationals

const babs = (a: bigint) => (a < 0n ? -a : a)
function bgcd(a: bigint, b: bigint): bigint {
  a = babs(a)
  b = babs(b)
  while (b) [a, b] = [b, a % b]
  return a
}

export class Q {
  readonly n: bigint
  readonly d: bigint
  constructor(n: bigint | number, d: bigint | number = 1n) {
    let nn = BigInt(n)
    let dd = BigInt(d)
    if (dd === 0n) fail('division by zero')
    if (dd < 0n) {
      nn = -nn
      dd = -dd
    }
    const g = bgcd(nn, dd) || 1n
    this.n = nn / g
    this.d = dd / g
  }
  static of(v: number | bigint | Q): Q {
    if (v instanceof Q) return v
    if (typeof v === 'bigint') return new Q(v)
    if (!Number.isInteger(v)) fail(`not an integer: ${v}`)
    return new Q(BigInt(v))
  }
  static readonly ZERO = new Q(0n)
  static readonly ONE = new Q(1n)
  add(o: Q): Q {
    return new Q(this.n * o.d + o.n * this.d, this.d * o.d)
  }
  sub(o: Q): Q {
    return new Q(this.n * o.d - o.n * this.d, this.d * o.d)
  }
  mul(o: Q): Q {
    return new Q(this.n * o.n, this.d * o.d)
  }
  div(o: Q): Q {
    if (o.n === 0n) fail('division by zero')
    return new Q(this.n * o.d, this.d * o.n)
  }
  neg(): Q {
    return new Q(-this.n, this.d)
  }
  pow(e: number): Q {
    if (!Number.isInteger(e)) fail('non-integer exponent')
    if (e < 0) return Q.ONE.div(this.pow(-e))
    let r: Q = Q.ONE
    for (let i = 0; i < e; i++) r = r.mul(this)
    return r
  }
  cmp(o: Q): number {
    const l = this.n * o.d
    const r = o.n * this.d
    return l < r ? -1 : l > r ? 1 : 0
  }
  eq(o: Q): boolean {
    return this.n === o.n && this.d === o.d
  }
  isZero(): boolean {
    return this.n === 0n
  }
  isInt(): boolean {
    return this.d === 1n
  }
  toNumber(): number {
    return Number(this.n) / Number(this.d)
  }
  /** Exact square root when both parts are perfect squares, else null. */
  sqrt(): Q | null {
    if (this.n < 0n) return null
    const r = (x: bigint) => {
      const s = BigInt(Math.round(Math.sqrt(Number(x))))
      for (const c of [s - 1n, s, s + 1n]) if (c >= 0n && c * c === x) return c
      return null
    }
    const a = r(this.n)
    const b = r(this.d)
    return a === null || b === null ? null : new Q(a, b)
  }
  /** ASCII answer notation: `-5`, `2/3`. */
  toString(): string {
    return this.d === 1n ? `${this.n}` : `${this.n}/${this.d}`
  }
  /** Terminating decimal (`0.75`, `-1.625`, `3`), null if it does not terminate. */
  toDecimal(): string | null {
    let d = this.d
    let k = 0
    while (d % 2n === 0n) {
      d /= 2n
      k++
    }
    let m = 0
    while (d % 5n === 0n) {
      d /= 5n
      m++
    }
    if (d !== 1n) return null
    const places = Math.max(k, m)
    if (places === 0) return `${this.n}`
    const scaled = (babs(this.n) * 10n ** BigInt(places)) / this.d
    const s = scaled.toString().padStart(places + 1, '0')
    const out = `${s.slice(0, -places)}.${s.slice(-places)}`.replace(/\.?0+$/, '')
    return (this.n < 0n ? '-' : '') + out
  }
}

/** Parse a plain number string exactly: `12`, `−5`, `-5`, `0.75`, `3,5`, `3/4`, `−7/2`. */
export function parseQ(raw: string): Q | null {
  const s = raw.trim().replace(/−/g, '-').replace(',', '.')
  let m = /^(-?)(\d+)\/(\d+)$/.exec(s)
  if (m) {
    if (m[3] === '0') return null
    const q = new Q(BigInt(m[2]), BigInt(m[3]))
    return m[1] ? q.neg() : q
  }
  m = /^(-?)(\d+)(?:\.(\d+))?$/.exec(s)
  if (m) {
    const frac = m[3] ?? ''
    const q = new Q(BigInt(m[2] + frac), 10n ** BigInt(frac.length))
    return m[1] ? q.neg() : q
  }
  return null
}

// ------------------------------------------------------------------ polynomials in x

export class Poly {
  /** Coefficients, ascending powers, no trailing zeros. */
  readonly c: Q[]
  constructor(c: Q[]) {
    const a = c.slice()
    while (a.length && a[a.length - 1].isZero()) a.pop()
    this.c = a
  }
  static const(q: Q): Poly {
    return new Poly([q])
  }
  static readonly X = new Poly([Q.ZERO, Q.ONE])
  get deg(): number {
    return this.c.length - 1
  }
  coef(i: number): Q {
    return this.c[i] ?? Q.ZERO
  }
  isConst(): boolean {
    return this.c.length <= 1
  }
  constValue(): Q {
    if (!this.isConst()) fail('expected a number, got a polynomial in x')
    return this.coef(0)
  }
  add(o: Poly): Poly {
    const n = Math.max(this.c.length, o.c.length)
    return new Poly(Array.from({ length: n }, (_, i) => this.coef(i).add(o.coef(i))))
  }
  neg(): Poly {
    return new Poly(this.c.map((q) => q.neg()))
  }
  sub(o: Poly): Poly {
    return this.add(o.neg())
  }
  mul(o: Poly): Poly {
    if (!this.c.length || !o.c.length) return new Poly([])
    const r: Q[] = Array.from({ length: this.c.length + o.c.length - 1 }, () => Q.ZERO)
    this.c.forEach((a, i) => o.c.forEach((b, j) => (r[i + j] = r[i + j].add(a.mul(b)))))
    return new Poly(r)
  }
  scale(q: Q): Poly {
    return new Poly(this.c.map((a) => a.mul(q)))
  }
  pow(e: number): Poly {
    if (!Number.isInteger(e) || e < 0) fail(`bad polynomial exponent ${e}`)
    let r = Poly.const(Q.ONE)
    for (let i = 0; i < e; i++) r = r.mul(this)
    return r
  }
  at(x: Q): Q {
    let r = Q.ZERO
    for (let i = this.c.length - 1; i >= 0; i--) r = r.mul(x).add(this.c[i])
    return r
  }
  compose(inner: Poly): Poly {
    let r = new Poly([])
    for (let i = this.c.length - 1; i >= 0; i--) r = r.mul(inner).add(Poly.const(this.c[i]))
    return r
  }
  derivative(): Poly {
    return new Poly(this.c.slice(1).map((q, i) => q.mul(Q.of(i + 1))))
  }
  antiderivative(): Poly {
    return new Poly([Q.ZERO, ...this.c.map((q, i) => q.div(Q.of(i + 1)))])
  }
  /** Divide by (x − a), requiring a zero remainder. */
  divRoot(a: Q): Poly {
    const n = this.c.length - 1
    if (n < 1) fail('cannot divide a constant by (x − a)')
    const out: Q[] = Array.from({ length: n }, () => Q.ZERO)
    let carry = Q.ZERO
    for (let i = n; i >= 1; i--) {
      carry = this.c[i].add(carry.mul(a))
      out[i - 1] = carry
    }
    if (!this.c[0].add(carry.mul(a)).isZero()) fail('(x − a) is not a factor')
    return new Poly(out)
  }
  eq(o: Poly): boolean {
    return this.c.length === o.c.length && this.c.every((q, i) => q.eq(o.c[i]))
  }
  key(): string {
    return this.c.map((q) => q.toString()).join(',')
  }
  /** Rational roots of a degree 1 or 2 polynomial (sorted ascending, distinct). */
  roots(): Q[] {
    if (this.deg === 1) return [this.coef(0).neg().div(this.coef(1))]
    if (this.deg === 2) {
      const [c, b, a] = [this.coef(0), this.coef(1), this.coef(2)]
      const disc = b.mul(b).sub(Q.of(4).mul(a).mul(c))
      const s = disc.sqrt()
      if (!s) fail('irrational roots')
      const two_a = Q.of(2).mul(a)
      const r = [b.neg().sub(s).div(two_a), b.neg().add(s).div(two_a)].sort((p, q) => p.cmp(q))
      return r[0].eq(r[1]) ? [r[0]] : r
    }
    fail(`roots of a degree ${this.deg} polynomial`)
  }
}

// ------------------------------------------------------------------ parser

export type Ast =
  | { t: 'num'; v: string }
  | { t: 'var'; name: string }
  | { t: 'neg'; a: Ast }
  | { t: 'bin'; op: '+' | '-' | '*' | '/' | '^'; a: Ast; b: Ast }
  | { t: 'sqrt'; a: Ast }
  | { t: 'pct'; a: Ast }
  | { t: 'deg'; a: Ast }
  | { t: 'call'; name: string; a: Ast }
  | { t: 'trig'; fn: 'sin' | 'cos' | 'tan'; a: Ast }

type Tok = { k: 'num' | 'id' | 'op'; v: string }

function tokenize(src: string): Tok[] {
  const out: Tok[] = []
  const s = [...src]
  let i = 0
  while (i < s.length) {
    const ch = s[i]
    if (/\s/.test(ch)) {
      i++
      continue
    }
    if (/\d/.test(ch)) {
      let j = i
      while (j < s.length && /\d/.test(s[j])) j++
      if (s[j] === '.' && /\d/.test(s[j + 1] ?? '')) {
        j++
        while (j < s.length && /\d/.test(s[j])) j++
      }
      out.push({ k: 'num', v: s.slice(i, j).join('') })
      i = j
      continue
    }
    const rest = s.slice(i, i + 3).join('')
    if (rest === 'sin' || rest === 'cos' || rest === 'tan') {
      out.push({ k: 'id', v: rest })
      i += 3
      continue
    }
    if (ch === 'f' || ch === 'g') {
      if (s[i + 1] === '′') {
        out.push({ k: 'id', v: ch + '′' })
        i += 2
      } else {
        out.push({ k: 'id', v: ch })
        i++
      }
      continue
    }
    if (ch === 'x' || ch === 'y' || ch === '?' || ch === 'π' || ch === 'θ') {
      out.push({ k: 'id', v: ch })
      i++
      continue
    }
    if ('+-−×÷/·^()%°√'.includes(ch)) {
      out.push({ k: 'op', v: ch === '−' ? '-' : ch === '·' ? '×' : ch })
      i++
      continue
    }
    fail(`unexpected character ${JSON.stringify(ch)} in ${JSON.stringify(src)}`)
  }
  return out
}

/** Parse one expression of the practice notation (no `=`, `,` or `→`). */
export function parse(src: string): Ast {
  const toks = tokenize(src)
  let p = 0
  const peek = () => toks[p]
  const isOp = (v: string) => peek()?.k === 'op' && peek()!.v === v
  const eat = (v: string) => {
    if (!isOp(v)) fail(`expected ${v} in ${JSON.stringify(src)}`)
    p++
  }
  // Tokens that may start an implicitly multiplied factor (`2x`, `3(x + 1)`, `(x + 1)(x + 2)`).
  const startsJuxt = () => {
    const t = peek()
    if (!t) return false
    if (t.k === 'id') return true
    return t.k === 'op' && (t.v === '(' || t.v === '√')
  }

  function expr(): Ast {
    let a: Ast
    if (isOp('-')) {
      p++
      a = { t: 'neg', a: term() }
    } else {
      if (isOp('+')) p++
      a = term()
    }
    while (isOp('+') || isOp('-')) {
      const op = peek()!.v as '+' | '-'
      p++
      a = { t: 'bin', op, a, b: term() }
    }
    return a
  }
  function term(): Ast {
    let a = power()
    for (;;) {
      if (isOp('×') || isOp('÷') || isOp('/')) {
        const op = peek()!.v === '×' ? '*' : '/'
        p++
        a = { t: 'bin', op, a, b: power() }
      } else if (startsJuxt()) {
        a = { t: 'bin', op: '*', a, b: power() }
      } else return a
    }
  }
  function power(): Ast {
    if (isOp('-')) {
      p++
      return { t: 'neg', a: power() }
    }
    const base = postfix()
    if (isOp('^')) {
      p++
      let e: Ast
      if (isOp('-')) {
        p++
        e = { t: 'neg', a: postfix() }
      } else e = postfix()
      return { t: 'bin', op: '^', a: base, b: e }
    }
    return base
  }
  function postfix(): Ast {
    let a = atom()
    for (;;) {
      if (isOp('%')) {
        p++
        a = { t: 'pct', a }
      } else if (isOp('°')) {
        p++
        a = { t: 'deg', a }
      } else return a
    }
  }
  function atom(): Ast {
    const t = peek()
    if (!t) fail(`unexpected end of ${JSON.stringify(src)}`)
    if (t.k === 'num') {
      p++
      return { t: 'num', v: t.v }
    }
    if (t.k === 'op' && t.v === '(') {
      p++
      const e = expr()
      eat(')')
      return e
    }
    if (t.k === 'op' && t.v === '√') {
      p++
      return { t: 'sqrt', a: atom() }
    }
    if (t.k === 'id') {
      p++
      if (t.v === 'sin' || t.v === 'cos' || t.v === 'tan') return { t: 'trig', fn: t.v, a: postfix() }
      if (t.v === 'f' || t.v === 'g' || t.v === 'f′') {
        eat('(')
        const e = expr()
        eat(')')
        return { t: 'call', name: t.v, a: e }
      }
      return { t: 'var', name: t.v }
    }
    fail(`unexpected ${JSON.stringify(t.v)} in ${JSON.stringify(src)}`)
  }
  const e = expr()
  if (p !== toks.length) fail(`trailing ${JSON.stringify(toks[p].v)} in ${JSON.stringify(src)}`)
  return e
}

// ------------------------------------------------------------------ exact evaluation

export type Env = {
  /** Variable values (x unset = the polynomial variable). */
  vars?: Record<string, Q | Poly>
  funcs?: Record<string, Poly>
}

export function evalPoly(ast: Ast, env: Env = {}): Poly {
  const rec = (a: Ast): Poly => {
    switch (a.t) {
      case 'num':
        return Poly.const(parseQ(a.v) ?? fail(`bad number ${a.v}`))
      case 'var': {
        const v = env.vars?.[a.name]
        if (v !== undefined) return v instanceof Poly ? v : Poly.const(v)
        if (a.name === 'x') return Poly.X
        return fail(`unknown variable ${a.name}`)
      }
      case 'neg':
        return rec(a.a).neg()
      case 'bin': {
        const l = rec(a.a)
        const r = rec(a.b)
        switch (a.op) {
          case '+':
            return l.add(r)
          case '-':
            return l.sub(r)
          case '*':
            return l.mul(r)
          case '/':
            return l.scale(Q.ONE.div(r.constValue()))
          case '^': {
            const e = r.constValue()
            if (!e.isInt()) fail('fractional exponent')
            const n = Number(e.n)
            if (n < 0) return Poly.const(l.constValue().pow(n))
            if (n > 64) fail('exponent too large')
            return l.pow(n)
          }
        }
        return fail('bad operator')
      }
      case 'sqrt':
        return Poly.const(rec(a.a).constValue().sqrt() ?? fail('irrational square root'))
      case 'pct':
        return rec(a.a).scale(new Q(1n, 100n))
      case 'call': {
        const f = env.funcs?.[a.name] ?? fail(`unknown function ${a.name}`)
        return f.compose(rec(a.a))
      }
      case 'deg':
      case 'trig':
        return fail('trigonometry is not exact')
    }
  }
  return rec(ast)
}

export const exact = (src: string, env: Env = {}): Q => evalPoly(parse(src), env).constValue()
export const poly = (src: string, env: Env = {}): Poly => evalPoly(parse(src), env)

// ------------------------------------------------------------------ floating-point evaluation

const RAD = Math.PI / 180

export function evalFloat(ast: Ast, vars: Record<string, number> = {}): number {
  const rec = (a: Ast): number => {
    switch (a.t) {
      case 'num':
        return Number(a.v)
      case 'var':
        if (a.name === 'π') return Math.PI
        if (a.name in vars) return vars[a.name]
        return fail(`unknown variable ${a.name}`)
      case 'neg':
        return -rec(a.a)
      case 'bin': {
        const l = rec(a.a)
        const r = rec(a.b)
        return a.op === '+' ? l + r : a.op === '-' ? l - r : a.op === '*' ? l * r : a.op === '/' ? l / r : l ** r
      }
      case 'sqrt':
        return Math.sqrt(rec(a.a))
      case 'pct':
        return rec(a.a) / 100
      case 'deg':
        return rec(a.a)
      case 'trig': {
        const v = rec(a.a) * RAD
        const r = a.fn === 'sin' ? Math.sin(v) : a.fn === 'cos' ? Math.cos(v) : Math.tan(v)
        return Math.abs(r) < 1e-12 ? 0 : r
      }
      case 'call':
        return fail('function calls are not supported in float mode')
    }
  }
  return rec(ast)
}

export const fval = (src: string, vars: Record<string, number> = {}): number => evalFloat(parse(src), vars)

/** `a ≈ b` relative to their size. */
export function close(a: number, b: number, tol = 1e-9): boolean {
  return Math.abs(a - b) <= tol * Math.max(1, Math.abs(a), Math.abs(b))
}

// ------------------------------------------------------------------ equations

/** Split `lhs = rhs` (exactly one `=`). */
export function sides(eq: string): [string, string] {
  const parts = eq.split('=')
  if (parts.length !== 2) fail(`not an equation: ${JSON.stringify(eq)}`)
  return [parts[0].trim(), parts[1].trim()]
}

/**
 * The value of `?` that makes the identity `lhs = rhs` true for every x (polynomials compared
 * coefficient by coefficient). Linear in `?` first; otherwise (an exponent `2^?`, a denominator
 * `8/?`) whole numbers are searched. Fails if no value or several values fit.
 */
export function solveUnknown(eq: string, env: Env = {}): Q {
  const [l, r] = sides(eq)
  const la = parse(l)
  const ra = parse(r)
  const diff = (q: Q): Poly | null => {
    try {
      const e: Env = { ...env, vars: { ...env.vars, '?': q } }
      return evalPoly(la, e).sub(evalPoly(ra, e))
    } catch (err) {
      if (err instanceof SolverError) return null
      throw err
    }
  }
  const p0 = diff(Q.ZERO)
  const p1 = diff(Q.ONE)
  if (p0 && p1) {
    const slope = p1.sub(p0)
    const k = slope.c.findIndex((q) => !q.isZero())
    if (k >= 0) {
      const cand = p0.coef(k).neg().div(slope.coef(k))
      const check = diff(cand)
      if (check && check.c.length === 0) return cand
    }
  }
  const found: Q[] = []
  for (let i = -200; i <= 2000; i++) {
    const d = diff(Q.of(i))
    if (d && d.c.length === 0) found.push(Q.of(i))
  }
  if (found.length !== 1) fail(`${found.length} solutions for ? in ${JSON.stringify(eq)}`)
  return found[0]
}

/** Solve a polynomial equation in x (`3(x − 2) = 12`, `x^2 − 5x + 6 = 0`): its rational roots. */
export function solveX(eq: string, env: Env = {}): Q[] {
  const [l, r] = sides(eq)
  const p = poly(l, env).sub(poly(r, env))
  return p.roots()
}

/** Coefficients `[a, b, c]` of a linear equation `a·x + b·y = c` (any arrangement). */
export function linear2(eq: string): [Q, Q, Q] {
  const [l, r] = sides(eq)
  const f = (x: Q, y: Q) => exact(l, { vars: { x, y } }).sub(exact(r, { vars: { x, y } }))
  const c0 = f(Q.ZERO, Q.ZERO)
  const a = f(Q.ONE, Q.ZERO).sub(c0)
  const b = f(Q.ZERO, Q.ONE).sub(c0)
  // check linearity at another point
  if (!f(Q.of(3), Q.of(-2)).eq(c0.add(a.mul(Q.of(3))).sub(b.mul(Q.of(2))))) fail('not linear')
  return [a, b, c0.neg()]
}

// ------------------------------------------------------------------ interactive helpers

/** Indices in ascending order of `values` (desc: descending); fails on ties. */
export function solveOrder(values: number[], desc: boolean): number[] {
  const idx = values.map((_, i) => i).sort((a, b) => values[a] - values[b])
  for (let i = 1; i < idx.length; i++)
    if (close(values[idx[i]], values[idx[i - 1]])) fail('tie in an order question')
  return desc ? idx.reverse() : idx
}

/** For each left key, the index of the only right item with the same key. */
export function solveMatch(left: string[], right: string[]): number[] {
  const used = new Set<number>()
  return left.map((k) => {
    const hits = right.flatMap((r, i) => (r === k ? [i] : []))
    if (hits.length !== 1) fail(`match: ${hits.length} partners for ${k}`)
    if (used.has(hits[0])) fail('match: partner used twice')
    used.add(hits[0])
    return hits[0]
  })
}

/** A float as a comparison key (9 significant decimals). */
export const fkey = (v: number): string => (Math.abs(v) < 1e-12 ? '0' : v.toPrecision(9))
