/**
 * Tiny math-notation parser for question texts: `3/4` (stacked fraction), `2^3` / `2³` (power)
 * and `√49` / `√(9/16)` (square root). Since cycle 13 also (docs/API.md "Worlds 9–11 notation"):
 * `(x^2 − 9)/(x − 3)` (bracketed numerator over bracketed denominator), `√3/2` (= (√3)/2),
 * `lim x→3` (limit with its approach underneath), `∫_0^2` (definite integral with its limits),
 * `sin` / `cos` / `tan` (spoken as sine…), `f′` (derivative prime, spoken "f prime").
 * Since cycle 28 (world 14): fractional exponents `8^(2/3)` (a small stacked fraction up high),
 * negative ones `2^(−3)` / `2⁻³`, logarithms `log_2 8` / `log₂(8)` / `log_b(x)` / `log 100` / `ln e`
 * (spoken "log base 2 of 8"), subscripts `S_n` / `a₁` / `S_∞`, roots `∛8`, `∜16`.
 * Since cycle 29 (world 15): second derivatives `f″(x)` / `y″`, a prime with its argument (`f′(2)`
 * spoken "f prime of 2"), Leibniz notation `dy/dx`, `d²y/dx²`, `d/dx (…)` (stacked, spoken "d y by
 * d x"), integral limits that are fractions, decimals or letters (`∫_0^(1/2)`, `∫_1^k`, `∫₀²`), the
 * indefinite `∫ (…) dx`, nested roots `√(2(x + 1))` and `e^(kx)`.
 * Since cycle 30 (world 16): matrices `[[1, 2], [3, 4]]` (a bracketed grid, spoken "2 by 2 matrix,
 * row 1: 1, 2; row 2: 3, 4"), `det(A)`, `A⁻¹` / `A^(−1)` (inverse), `Aᵀ` / `A^T` (transpose), set
 * complements `Aᶜ` and `A′` (the prime is a complement in a text with set notation), and the
 * implication `p → q` between propositions (spoken "if p then q"); the other set and logic symbols
 * (∪ ∩ ∖ ∈ ∉ ⊂ ¬ ∧ ∨ ↔ ≡) are plain text with spoken words (utils/speech.ts).
 * Everything else (π, °, θ, `{−5, 3}`, `f(x)`) stays plain text. Rendering lives in
 * components/MathText.vue (pure HTML + classes — no inline styles, no eval: CSP-safe).
 */
import { decimalSeparator } from '@/utils/format'
import type { Locale } from '@/api/types'
import { parseMatrix } from '@/utils/matrix'

export type MathToken =
  | { type: 'text'; text: string }
  | { type: 'frac'; num: string; den: string }
  | { type: 'pow'; base: string; exp: string }
  | { type: 'sqrt'; arg: string; index?: 3 | 4 }
  | { type: 'bar'; shaded: number; total: number; text: string }
  | { type: 'lim'; v: string; to: string; side?: '⁺' | '⁻' }
  /** A definite integral ∫ with its limits; both '' for the indefinite `∫ (…) dx` (cycle 29). */
  | { type: 'int'; lo: string; hi: string }
  /** `det` since cycle 30 (spoken "determinant of"). */
  | { type: 'fn'; name: 'sin' | 'cos' | 'tan' }
  /** World 16 (cycle 30): the determinant `det(A)` / `det A` with its argument (spoken "the determinant of A"). */
  | { type: 'det'; arg: string }
  /** World 16 (cycle 30): an entry `(A + B)₂₁` — row 2, column 1 of the bracket. */
  | { type: 'entry'; m: string; r: string; c: string }
  /** World 16 (cycle 30): `n(A ∩ B)`, the number of elements of a set (in a text with set notation). */
  | { type: 'count'; s: string }
  /** World 16 (cycle 30): a truth value `T` / `F` (in a text with logic), shown with the language's letter. */
  | { type: 'truth'; v: boolean }
  /** World 16 (cycle 30): a matrix `[[1, 2], [3, 4]]`, drawn as a bracketed grid; entries are maths texts. */
  | { type: 'matrix'; rows: string[][] }
  /** World 16 (cycle 30): `A⁻¹` (inv), `Aᵀ` (transpose), `Aᶜ` / `A′` (complement of a set); `mark` = the glyph as written. */
  | { type: 'mop'; m: string; op: 'inv' | 'transpose' | 'complement'; mark: string }
  /** World 16 (cycle 30): the implication `p → q` between two propositions (letters or brackets). */
  | { type: 'impl'; a: string; b: string }
  /** `f′`, `f″` (cycle 29: `order` 2), with the bracket right after it as `arg` (`f′(2)`). */
  | { type: 'prime'; f: string; order?: 2; arg?: string }
  /** Leibniz notation (cycle 29): `dy/dx` (f = 'y', v = 'x'), `d²y/dx²` (order 2), the operator `d/dx` (f = ''). */
  | { type: 'deriv'; f: string; v: string; order: 1 | 2 }
  /** World 14 (cycle 28): `log₂`, `log_2`, `log_b`, plain `log` (base 10) and `ln`; `arg` = its argument (`8`, `x`, `?`, `(1/8)`). */
  | { type: 'log'; name: 'log' | 'ln'; base: string; arg?: string }
  /** World 14 (cycle 28): a subscript after one letter, `S_n`, `S_10`, `a₁`, `S_∞` (series sums, terms). */
  | { type: 'sub'; base: string; sub: string }

const NUM = String.raw`\d+(?:[.,]\d+)?`
/** A parenthesised group without nested parentheses: `(−2)`, `(2/3)`, `(x^2 − 9)`. */
const GROUP = String.raw`\([^()]*\)`
/** A group that may hold one more group inside (a power base such as `(a^(−2))`, cycle 28). */
/** Brackets nested to `depth` levels (regexes cannot count; 8 levels is far beyond any question). */
const nestedGroup = (depth: number): string =>
  depth <= 0 ? String.raw`\([^()]*\)` : String.raw`\((?:[^()]|${nestedGroup(depth - 1)})*\)`
const GROUP2 = nestedGroup(8)
const SUPERS = '⁰¹²³⁴⁵⁶⁷⁸⁹⁻ⁿᵐˣ'
export const SUPER_TO_PLAIN: Record<string, string> = {
  '⁰': '0', '¹': '1', '²': '2', '³': '3', '⁴': '4', '⁵': '5', '⁶': '6', '⁷': '7', '⁸': '8', '⁹': '9', '⁻': '−',
  'ⁿ': 'n', 'ᵐ': 'm', 'ˣ': 'x',
}
const SUBS = '₀₁₂₃₄₅₆₇₈₉ₙ'
const SUB_TO_PLAIN: Record<string, string> = {
  '₀': '0', '₁': '1', '₂': '2', '₃': '3', '₄': '4', '₅': '5', '₆': '6', '₇': '7', '₈': '8', '₉': '9', 'ₙ': 'n', '₋': '−',
}
const fromSupers = (s: string) => [...s].map((c) => SUPER_TO_PLAIN[c] ?? c).join('')
/**
 * An integral limit after `_` or `^` (cycle 29): a number (maybe negative or decimal), one letter
 * (`k`, `a`), `∞`, or a bracket (`(1/2)`, `(−3/2)`); the brackets are dropped when drawn.
 */
const INT_LIM = String.raw`[−-]?\d+(?:[.,]\d+)?|\p{L}(?![\p{L}\d])|∞|\([^()]*\)`
const fromSubs = (s: string) => [...s].map((c) => SUB_TO_PLAIN[c] ?? c).join('')
/** A logarithm's base after `_`: a whole number, one letter or a bracket (`log_(1/2)`). */
const LOG_BASE = String.raw`\d+|\p{L}(?!\p{L})|${GROUP}`

/** A matrix `[[…], […]]`: rows in brackets, no brackets inside an entry (cycle 30). */
const MATRIX = String.raw`\[\s*\[[^\[\]]*\](?:\s*,\s*\[[^\[\]]*\])*\s*\]`
/** A proposition of an implication (cycle 30): p, q, r, s (maybe negated) or a bracket with a logic symbol inside. */
const PROP = String.raw`¬?(?:[pqrs](?![\p{L}\d(′_])|\((?:[^()]|\([^()]*\))*[¬∧∨→↔](?:[^()]|\([^()]*\))*\))`
export const IMPLICATION = new RegExp(String.raw`(?<![\p{L}\d=]\s?)(?<ia>${PROP})\s?→\s?(?<ib>${PROP})`, 'u')

const PARTS: string[] = [
    // a matrix (cycle 30, world 16), first: its entries may hold fractions and minus signs
    String.raw`(?<mx>${MATRIX})`,
    // the implication p → q between propositions (cycle 30): spoken "if p then q"
    IMPLICATION.source,
    // inverse and transpose of a matrix A⁻¹, A^(−1), Aᵀ, A^T; complement of a set Aᶜ, A′ (cycle 30)
    String.raw`(?<![\p{L}])(?<mo>\p{Lu})(?<mk>⁻¹|\^\([−-]1\)|\^[−-]1(?!\d)|ᵀ|\^T(?![\p{L}\d])|ᶜ)`,
    // an entry of a matrix expression (cycle 30): (A + B)₂₁, (AB)₁₂, (A⁻¹)₂₁ — row, then column
    String.raw`(?<en>\((?:[^()]|\([^()]*\))*\))(?<er>[₁₂₃₄])(?<ec>[₁₂₃₄])`,
    // SETS: n(A ∪ B), n((A ∪ B)′) — the number of elements (only in a text with set notation)
    String.raw`(?<![\p{L}])n\((?<nc>(?=[\p{Lu}(])(?:[^()]|\((?:[^()]|\([^()]*\))*\))*)\)`,
    // SETS: a set complement A′, (A ∪ B)′ (only with set notation: elsewhere A′ is a prime, cycle 27/29)
    String.raw`(?<![\p{L}])(?<cm>\p{Lu}|\((?:[^()]|\([^()]*\))*\))(?<cmk>′)(?![(″′])`,
    // LOGIC: the truth values T and F (only in a text with logic)
    String.raw`(?<![\p{L}\d])(?<tv>[TF])(?![\p{L}\d′_(₀-₉])`,
    // definite integral ∫_a^b (limits: numbers, maybe negative; since cycle 29 also fractions in
    // brackets, decimals, letters) and ∫₀² (Unicode sub/superscript limits, cycle 29)
    String.raw`∫_(?<lo>${INT_LIM})\^(?<hi>${INT_LIM})`,
    String.raw`∫(?<lou>[₀₁₂₃₄₅₆₇₈₉₋]+)(?<hiu>[${SUPERS}]+)`,
    // the indefinite integral ∫ (…) dx (cycle 29)
    String.raw`(?<ii>∫)(?![_₀₁₂₃₄₅₆₇₈₉₋])`,
    // Leibniz notation (cycle 29): dy/dx, d²y/dx², d^2y/dx^2, the operator d/dx
    String.raw`(?<![\p{L}\d])d(?<d2>²|\^2)?(?<dy>\p{L})?\/d(?<dv>\p{L})(?:²|\^2)?(?![\p{L}\d])`,
    // limit: lim x→3, lim x→−1; since cycle 48 (world 18) lim x→+∞ and one-sided limits lim x→2⁺
    String.raw`lim\s*(?<lv>\p{L})\s?→\s?(?<la>[−-]?${NUM}|[+−-]?∞)(?<ls>[⁺⁻])?`,
    // logarithms (cycle 28, world 14): log_2 8, log₂(8), log_b(x), log 100 (base 10), ln e; a
    // bracket right after the name is its argument
    // (docs/API.md "World 14 notation": `log₂ 8`, `log₂ (1/8)`, `log₂ ?`); the argument after one
    // space — a whole number, one letter, `?` or a bracket — belongs to the logarithm
    String.raw`(?<![\p{L}])(?<lg>log|ln)(?:_(?<lgb>${LOG_BASE})|(?<lgs>[${SUBS}]+))?(?:\s?(?<lga>${GROUP}|${NUM}(?![.,]?\d)|\?)|\s(?<lgl>\p{L}(?![\p{L}(])))`,
    // a logarithm with its base but no simple argument (`log₂ √2`, "the log₂ of"), or `log`/`ln` before a root
    String.raw`(?<![\p{L}])(?<lgn>log|ln)(?:_(?<lgnb>${LOG_BASE})|(?<lgns>[${SUBS}]+)|(?=\s?√))(?![\p{L}\d])`,
    // a subscript after one letter: S_n, S_10, a_1, S_∞, a₁, Sₙ (cycle 28: series and terms)
    String.raw`(?<![\p{L}])(?<sb>\p{L})(?:_(?<sbs>\d+|\p{L}(?!\p{L})|∞)|(?<sbu>[${SUBS}]+))`,
    // bracketed numerator over bracketed denominator: (x^2 − 9)/(x − 3)
    // world 15 quotients (cycle 29, docs/API.md "World 15 notation"): a number or a bracket over a
    // bracket (maybe raised to a power), a bracket over a number, a number over one letter —
    // `7/(x + 2)^2`, `(x^2 + 4x − 1)/(x + 2)^2`, `2/(2x + 1)`, `(2x + 1)/2`, `2/x`. Not after a
    // letter, digit, `)` or `^` (`f(x)/…`, `2(x + 1)/…`, `e^(3x)/3` keep their own reading).
    String.raw`(?<![\p{L}\d.,?/^)])(?<qn>${GROUP2}|\d+)\s?\/\s?(?<qd>${GROUP2}(?:\^(?:\d+|${GROUP}))?)`,
    String.raw`(?<![\p{L}\d.,?/^)])(?<qn2>${GROUP2})\s?\/\s?(?<qd2>\d+)(?![\d.,/^])`,
    String.raw`(?<![\p{L}\d.,?/^)])(?<qn3>\d+)\/(?<qd3>\p{L})(?![\p{L}\d(^_′])`,
    String.raw`(?<gn>${GROUP})\s?\/\s?(?<gd>${GROUP})`,
    // a symbolic power over a bracket or a whole number: x^(n + 1)/(n + 1), x^n/n (cycle 14)
    String.raw`(?<!\p{L})(?<pn>\p{L}\^(?:\([^()]*\p{L}[^()]*\)|\p{L}(?!\p{L})))\s?\/\s?(?<pd>${GROUP}|\d+(?![\d.,]))`,
    // a root over a whole number: √3/2 means (√3)/2 (the root covers only the number after it)
    String.raw`(?<![\d.,?/])(?<rn>√\d+)\/(?<rd>\d+)(?![\d?/]|[.,]\d)`,
    // a root over a whole number / a whole number over a root with a bracket (cycle 30):
    // `√(2x + 1)/2`, `1/√(2x + 1)`, `3/√x` — drawn as a fraction, the root inside
    String.raw`(?<![\p{L}\d.,?/^)])(?<rn2>√${GROUP2})\s?\/\s?(?<rd2>\d+)(?![\d.,/^])`,
    String.raw`(?<![\p{L}\d.,?/^)])(?<rn3>\d+)\s?\/\s?(?<rd3>√(?:${GROUP2}|\d+|\p{L}(?![\p{L}\d])))`,
    // square root argument; cube and fourth roots ∛ ∜ (cycle 28: a^(1/3) written as a root)
    String.raw`(?<rt>[√∛∜])\s?(?<sq>${NUM}|\?|${GROUP2})`,
    // power base and exponent (caret form); a letter base may follow a coefficient (2x^2). Since
    // cycle 14 the exponent may also be symbolic: one letter (x^n) or a bracketed expression
    // (x^(n − 1), x^(n + 1)) — the brackets are dropped in the superscript.
    String.raw`(?<pb>${NUM}|\?|${GROUP2}|(?<!\p{L})\p{L})\^(?<pe>${GROUP}|[−-]?\d+|\?|\p{L}(?!\p{L}))`,
    // power base and exponent (Unicode superscripts)
    String.raw`(?<ub>${NUM}|\?|${GROUP})(?<ue>[${SUPERS}]+)`,
    // numerator, denominator — whole numbers only, not part of a decimal or a longer run
    String.raw`(?<![\d.,?/])(?<fn>\d+|\?)\/(?<fd>\d+|\?)(?![\d?/]|[.,]\d)`,
    // shaded bar — a run of ■ (shaded) and □ (empty) cells
    String.raw`(?<bar>[■□]{2,})`,
    // trigonometric function names, only as functions: a space and the angle follow (`sin θ`,
    // `cos 60°`, `tan x`, `sin(…)`), so words such as Spanish "tan" in prompts stay plain text
    String.raw`(?<!\p{L})(?<trig>sin|cos|tan)(?=\s?(?:[θαβφx]|\d|\())`,
    // the determinant det(A), det A, det [[…]] (cycle 30)
    String.raw`(?<!\p{L})det(?<da>\((?:[^()]|\([^()]*\))*\)|\s\p{Lu}(?![\p{L}]))`,
    // derivative prime U+2032 after a function name: f′(x); since cycle 29 the double prime ″ (or
    // ′′) of a second derivative, and the bracket right after it (its argument: f′(2), f″(x))
    String.raw`(?<!\p{L})(?<pf>\p{L})(?<pm>″|′′|′)(?<pa>${GROUP2})?`,
]
const SETS_ONLY = ['(?<cm>', '(?<nc>']
const LOGIC_ONLY = ['(?<tv>']
/** The pattern for a text with / without set notation and logic (cycle 30): 4 variants, built once each. */
const PATTERNS = new Map<string, RegExp>()
function patternFor(sets: boolean, logic: boolean): RegExp {
  const key = `${sets}${logic}`
  let re = PATTERNS.get(key)
  if (!re) {
    const keep = (p: string) => (sets || !SETS_ONLY.some((g) => p.includes(g))) && (logic || !LOGIC_ONLY.some((g) => p.includes(g)))
    re = new RegExp(PARTS.filter(keep).join('|'), 'gu')
    PATTERNS.set(key, re)
  }
  return re
}
/**
 * Set notation in a text (cycle 30): ∪ ∩ ∖ ∈ ∉ ⊂ ⊆ ∅, braces, or n(A…). There a capital letter or a
 * bracket with a prime, `A′`, `(A ∪ B)′`, is a complement, and `n(A)` the number of elements. A
 * choice that is a set name with a prime alone (`B′`, shaded-region choices) is a complement too.
 */
export const SET_CONTEXT = /[∪∩∖∈∉⊂⊆⊄∅{}]|(?<!\p{L})n\(\p{Lu}|^\s*\p{Lu}′\s*$/u
/**
 * Logic in a text (cycle 30, docs/API.md "World 16 notation"): a connective, `p = T`, the row order
 * `(p, q) = …`, or a list of truth values alone (`T, F, F, T`, a truth-table column). Only there
 * are `T` and `F` truth values (no set or matrix is ever called T or F).
 */
export const LOGIC_CONTEXT = /[¬∧∨↔≡]|(?<![\p{L}])[pqr]\s=\s[TF](?![\p{L}])|\(p, q(?:, r)?\)\s=|^\s*[TF](?:\s*,\s*[TF])*\s*$|(?<![\p{L}])[pqr]\s→\s[pqr(¬]/u

const unwrapGroup = (s: string) => s.replace(/^\((.*)\)$/, '$1')

/**
 * A fractional exponent (cycle 28, world 14: `8^(2/3)`, `16^(−1/2)`, `x^(1/2)`): [numerator,
 * denominator] (the sign stays with the numerator), drawn as a small stacked fraction; else null.
 */
export function expFraction(exp: string): [string, string] | null {
  const m = /^\s*([−-]?\s?(?:\d+|\p{L}))\s?\/\s?(\d+|\p{L})\s*$/u.exec(exp)
  return m ? [m[1].replace('-', '−').replace(/\s/g, ''), m[2]] : null
}

/** `ctx.sets` / `ctx.logic`: parse as set / logic notation even without its marks in the text itself (cycle 30). */
export function parseMath(text: string, ctx: { sets?: boolean; logic?: boolean } = {}): MathToken[] {
  const out: MathToken[] = []
  let last = 0
  const pushText = (s: string) => {
    if (!s) return
    const prev = out[out.length - 1]
    if (prev?.type === 'text') prev.text += s
    else out.push({ type: 'text', text: s })
  }
  for (const m of text.matchAll(patternFor(!!ctx.sets || SET_CONTEXT.test(text), !!ctx.logic || LOGIC_CONTEXT.test(text)))) {
    const at = m.index ?? 0
    const g = m.groups ?? {}
    pushText(text.slice(last, at))
    if (g.mx !== undefined) {
      const rows = parseMatrix(g.mx)
      if (rows) out.push({ type: 'matrix', rows })
      else pushText(g.mx)
    } else if (g.ia !== undefined) out.push({ type: 'impl', a: g.ia, b: g.ib })
    else if (g.mo !== undefined) {
      const op = g.mk === 'ᶜ' ? 'complement' : /T|ᵀ/.test(g.mk) ? 'transpose' : 'inv'
      out.push({ type: 'mop', m: g.mo, op, mark: op === 'inv' ? '⁻¹' : op === 'transpose' ? 'ᵀ' : 'ᶜ' })
    } else if (g.en !== undefined) out.push({ type: 'entry', m: g.en, r: fromSubs(g.er), c: fromSubs(g.ec) })
    else if (g.nc !== undefined) out.push({ type: 'count', s: g.nc })
    else if (g.cm !== undefined) out.push({ type: 'mop', m: g.cm, op: 'complement', mark: '′' })
    else if (g.tv !== undefined) out.push({ type: 'truth', v: g.tv === 'T' })
    else if (g.lo !== undefined) out.push({ type: 'int', lo: unwrapGroup(g.lo).replace('-', '−'), hi: unwrapGroup(g.hi).replace('-', '−') })
    else if (g.lou !== undefined) out.push({ type: 'int', lo: fromSubs(g.lou), hi: fromSupers(g.hiu) })
    else if (g.ii !== undefined) out.push({ type: 'int', lo: '', hi: '' })
    else if (g.dv !== undefined) out.push({ type: 'deriv', f: g.dy ?? '', v: g.dv, order: g.d2 ? 2 : 1 })
    else if (g.lv !== undefined) out.push({ type: 'lim', v: g.lv, to: g.la.replace('-', '−'), ...(g.ls ? { side: g.ls as '⁺' | '⁻' } : {}) })
    else if (g.qn !== undefined) {
      // a bracket alone loses its brackets when stacked; a bracket with a power keeps them
      const pure = (x: string) => /^\(/.test(x) && !/\^/.test(x.slice(x.lastIndexOf(')')))
      out.push({ type: 'frac', num: unwrapGroup(g.qn), den: pure(g.qd) ? unwrapGroup(g.qd) : g.qd })
    } else if (g.qn2 !== undefined) out.push({ type: 'frac', num: unwrapGroup(g.qn2), den: g.qd2 })
    else if (g.qn3 !== undefined) out.push({ type: 'frac', num: g.qn3, den: g.qd3 })
    else if (g.gn !== undefined) out.push({ type: 'frac', num: unwrapGroup(g.gn), den: unwrapGroup(g.gd) })
    else if (g.pn !== undefined) out.push({ type: 'frac', num: g.pn, den: unwrapGroup(g.pd) })
    else if (g.rn !== undefined) out.push({ type: 'frac', num: g.rn, den: g.rd })
    else if (g.rn2 !== undefined) out.push({ type: 'frac', num: g.rn2, den: g.rd2 })
    else if (g.rn3 !== undefined) out.push({ type: 'frac', num: g.rn3, den: g.rd3 })
    else if (g.lg !== undefined || g.lgn !== undefined) {
      const sub = g.lgb ?? g.lgnb
      const subU = g.lgs ?? g.lgns
      const base = sub !== undefined ? unwrapGroup(sub) : subU !== undefined ? fromSubs(subU) : ''
      out.push({ type: 'log', name: (g.lg ?? g.lgn) as 'log' | 'ln', base, ...((g.lga ?? g.lgl) !== undefined ? { arg: g.lga ?? g.lgl } : {}) })
    } else if (g.sb !== undefined) out.push({ type: 'sub', base: g.sb, sub: g.sbs ?? fromSubs(g.sbu) })
    else if (g.sq !== undefined) {
      const index = g.rt === '∛' ? 3 : g.rt === '∜' ? 4 : undefined
      out.push(index ? { type: 'sqrt', arg: g.sq, index } : { type: 'sqrt', arg: g.sq })
    }
    else if (g.pb !== undefined) out.push({ type: 'pow', base: g.pb, exp: g.pe.replace(/^\((.*)\)$/, '$1').replace('-', '−') })
    else if (g.ub !== undefined) out.push({ type: 'pow', base: g.ub, exp: [...g.ue].map((c) => SUPER_TO_PLAIN[c]).join('') })
    else if (g.bar !== undefined) {
      const cells = [...g.bar]
      out.push({ type: 'bar', shaded: cells.filter((c) => c === '■').length, total: cells.length, text: g.bar })
    } else if (g.trig !== undefined) out.push({ type: 'fn', name: g.trig as 'sin' | 'cos' | 'tan' })
    else if (g.da !== undefined) out.push({ type: 'det', arg: g.da.trim() })
    else if (g.pf !== undefined) {
      out.push({ type: 'prime', f: g.pf, ...(g.pm === '′' ? {} : { order: 2 as const }), ...(g.pa !== undefined ? { arg: g.pa } : {}) })
    }
    else out.push({ type: 'frac', num: g.fn, den: g.fd })
    last = at + m[0].length
  }
  pushText(text.slice(last))
  return out
}

/** Does the text contain anything worth rendering specially? */
export function hasMath(text: string): boolean {
  return parseMath(text).some((t) => t.type !== 'text')
}

/** Show decimals inside a text with the locale separator ("0.75" ↔ "0,75"). Lists like "3, 4" are left alone. */
export function localizeDecimals(text: string, locale: Locale): string {
  const sep = decimalSeparator(locale)
  // A number is digits, one separator, digits. "3,5,7" and "1.2.3" are lists / versions, not decimals.
  return text.replace(/(?<![\d.,])(\d+)[.,](\d+)(?![.,]\d)/g, `$1${sep}$2`)
}

/**
 * Percent sign in the locale's typography: "10%" stays in English, becomes "10 %" in es/ca/gl and
 * "% 10" in Basque (no-break space, so the sign never wraps away from its number). Idempotent.
 */
export function localizePercent(text: string, locale: Locale): string {
  // A number already written "% N" (Basque form) is never touched again: "% 30 % 10" stays as it is,
  // and localizing twice gives the same text as once.
  return text.replace(/(?<!%[ \u00a0]?[−-]?)(?<![\d.,])([−-]?\d+(?:[.,]\d+)?)[ \u00a0]?%/g, (_m, n: string) =>
    locale === 'en' ? `${n}%` : locale === 'eu' ? `%\u00a0${n}` : `${n}\u00a0%`,
  )
}

/** Typographic minus for a signed number ("-4" → "−4"); subtraction "a - b" with spaces is kept. */
export function prettyMinus(text: string): string {
  return text.replace(/(^|[\s(=])-(?=\d)/g, '$1−')
}

/**
 * Units that stay with their number (cycle 31): "30 min" must never break between "30" and "min"
 * on a narrow screen ("8:05 + 30" / "min"). Symbols and the words used in the five languages.
 */
const UNIT =
  '(?:min|h|s|ms|km|m|dm|cm|mm|kg|g|mg|l|L|dl|cl|ml|km/h|m/s|°C|°F|€|\\$|£|cent|cents|céntimos|cèntims|cèntimos|zentimo|euros?|minutos|minuts|minutu|horas|hores|ordu|segundos|segons|segundu)'
const NUMBER_UNIT = new RegExp(`(\\d)[ \\t]+(?=${UNIT}(?![\\p{L}\\d]))`, 'gu')
/** Join a number and its unit with a no-break space (the break happens elsewhere in the line). */
export function bindUnits(text: string): string {
  return text.replace(NUMBER_UNIT, '$1\u00a0')
}

export type Translate = (key: string, params: Record<string, string>) => string

/** Screen-reader wording of a text ("3/4 + 1" → "3 over 4 + 1"), via the `math.*` messages. */
export function spokenMath(text: string, t: Translate, plain: (s: string) => string = (s) => s): string {
  return joinSpoken(parseMath(text).map((tk) => spokenToken(tk, t, plain)))
}

/** Join spoken pieces, keeping a space between a number and a word ("2" + "x squared"). */
export function joinSpoken(parts: string[]): string {
  let out = ''
  for (const p of parts) {
    if (out && p && /[\p{L}\p{N}]$/u.test(out) && /^[\p{L}\p{N}]/u.test(p)) out += ' '
    out += p
  }
  return out
}

/** More than one term ("x^2 − 4", "x + 3"): spoken with explicit grouping (cycle 20 audit). */
export function isCompound(part: string): boolean {
  return /\S\s*[+\-−×÷·]\s*\S/.test(part.replace(/^\s*[−-]/, ''))
}

/** Spoken form of one token; `plain` rewrites the plain-text parts (cycle 20: operator words). */
export function spokenToken(tk: MathToken, t: Translate, plain: (s: string) => string = (s) => s): string {
  switch (tk.type) {
    case 'text':
      return plain(tk.text)
    case 'frac': {
      const a = spokenMath(tk.num, t, plain).trim()
      const b = spokenMath(tk.den, t, plain).trim()
      // "(x^2 − 4)/(x − 2)": say where the numerator and the denominator start and end
      if (isCompound(tk.num) || isCompound(tk.den)) return t('math.fraction', { a, b })
      // "√3/2": the root covers only the 3 — "square root of 3, over 2"
      return t('math.over', { a: /^√/.test(tk.num.trim()) ? `${a},` : a, b })
    }
    case 'pow': {
      const base = spokenMath(tk.base, t, plain)
      if (tk.exp.trim() === '2') return t('math.squared', { base })
      if (tk.exp.trim() === '3') return t('math.cubed', { base })
      // a fractional exponent (cycle 28) is read as a fraction: "8 to the power of 1 over 3"
      return t('math.power', { base, exp: spokenMath(tk.exp, t, plain).trim() })
    }
    case 'sqrt': {
      const x = spokenMath(tk.arg.replace(/^\((.*)\)$/, '$1'), t, plain)
      return t(tk.index === 3 ? 'math.cbrt' : tk.index === 4 ? 'math.root4' : 'math.sqrt', { x })
    }
    case 'log': {
      // "log base 2 of 8" (cycle 28); plain `log` = base 10, `ln` = natural logarithm. With the
      // argument in one message: Basque puts it first ("8-ren 2 oinarriko logaritmoa").
      const b = spokenMath(tk.base, t, plain).trim()
      const key = tk.name === 'ln' ? 'math.ln' : tk.base ? 'math.logBase' : 'math.log'
      if (tk.arg === undefined) return t(key, { b })
      return t(`${key}Of`, { b, x: spokenMath(unwrapGroup(tk.arg), t, plain).trim() })
    }
    case 'sub':
      return t('math.sub', { base: tk.base, s: plain(tk.sub).trim() })
    case 'bar':
      return t(tk.shaded === 1 ? 'math.barOne' : 'math.bar', { n: String(tk.total), k: String(tk.shaded) })
    case 'lim':
      return t(tk.side ? (tk.side === '⁺' ? 'math.limitRight' : 'math.limitLeft') : 'math.limit', { v: tk.v, a: plain(tk.to).trim() })
    case 'int':
      // the indefinite ∫ (cycle 29): "integral of"; limits may be fractions ("from 0 to 1 over 2")
      if (!tk.lo && !tk.hi) return t('math.integralOf', {})
      return t('math.integral', { a: spokenMath(tk.lo, t, plain).trim(), b: spokenMath(tk.hi, t, plain).trim() })
    case 'fn':
      return t(`math.${tk.name}`, {})
    case 'matrix': {
      // "2 by 2 matrix, row 1: 1, 2; row 2: 3 over 4, 0" (cycle 30)
      const rows = tk.rows.map((r, i) => t('math.matrixRow', { n: String(i + 1), entries: r.map((c) => spokenMath(c, t, plain).trim()).join(', ') }))
      return t('math.matrix', { r: String(tk.rows.length), c: String(tk.rows[0]?.length ?? 0), rows: rows.join('; ') })
    }
    case 'mop':
      return t(tk.op === 'inv' ? 'math.inverse' : tk.op === 'transpose' ? 'math.transpose' : 'math.complement', { m: spokenMath(unwrapGroup(tk.m), t, plain).trim() })
    case 'det':
      return t('math.detOf', { m: spokenMath(unwrapGroup(tk.arg), t, plain).trim() })
    case 'entry':
      return t('math.entry', { m: spokenMath(unwrapGroup(tk.m), t, plain).trim(), r: tk.r, c: tk.c })
    case 'count':
      return t('math.countOf', { s: joinSpoken(parseMath(tk.s, { sets: true }).map((x) => spokenToken(x, t, plain))).trim() })
    case 'truth':
      return t(tk.v ? 'math.true' : 'math.false', {})
    case 'impl':
      return t('math.implies', { a: spokenMath(unwrapGroup(tk.a), t, plain).trim(), b: spokenMath(unwrapGroup(tk.b), t, plain).trim() })
    case 'prime': {
      // "f prime", "f double prime" (cycle 29); with its argument "f prime of 2"
      const key = tk.order === 2 ? 'math.prime2' : 'math.prime'
      if (tk.arg === undefined) return t(key, { f: tk.f })
      return t(`${key}Of`, { f: tk.f, x: spokenMath(unwrapGroup(tk.arg), t, plain).trim() })
    }
    case 'deriv':
      // "d y by d x", "d squared y by d x squared", the operator "d by d x of" (cycle 29)
      return t(`math.deriv${tk.f ? '' : 'Op'}${tk.order === 2 ? '2' : ''}`, { f: tk.f, v: tk.v })
  }
}

// ---------------------------------------------------------------------------------------------
// Unbreakable equations (cycle 17, suggestion #8): an equation / expression is one unit that never
// wraps inside; lines may only break between separate equations or between words of a sentence.

/** A run of tokens; `unit` runs are rendered as one `white-space: nowrap` span. */
export interface MathGroup {
  unit: boolean
  tokens: MathToken[]
  /** Rough width in character cells (for long units, which get their own scroll box). */
  width: number
}

/** Operators between two operands of an equation. */
const OPS = new Set([
  '=', '+', '−', '-', '×', '÷', '·', '<', '>', '≤', '≥', '≈', '≠', '→', '⇒', '±',
  // sets and logic (cycle 32): `A ∩ B = …` and `p ∧ q` stay one run in a sentence
  '∪', '∩', '∖', '∈', '∉', '⊂', '⊆', '⊄', '∧', '∨', '↔', '≡', '⇔',
])
/** Words that may follow an operand without an operator: units, `dx`. */
const SUFFIX = /^(?:mm|cm|km|m|kg|g|cm²|m²|cm³|m³|°|€|%|dx|dt)[.,;:!?)\]]*$/u
/** Function names and units that are allowed letter runs inside an operand. */
const NAMES = /sin|cos|tan|lim|log|ln|dx|dt|mm|cm|km|kg/gu
/** Spaces where a line may break (no-break spaces stay glued). */
const BREAKABLE_WS = /([^\S\u00a0\u202f]+)/u

type Part = MathToken
type Word = { parts: Part[]; text: string; math: boolean; prefix: boolean }
type Piece = { ws: string } | { word: Word }

function classify(w: Word): 'op' | 'operand' | 'prefix' | 'suffix' | 'prose' {
  if (w.prefix) return 'prefix'
  if (w.math) return 'operand'
  if (OPS.has(w.text)) return 'op'
  if (SUFFIX.test(w.text)) return 'suffix'
  const bare = w.text.replace(NAMES, '')
  if (/\p{L}{2,}/u.test(bare)) return 'prose'
  return /[\p{L}\p{N}?√π∞∅]/u.test(w.text) ? 'operand' : 'prose'
}

const depthOf = (s: string) => (s.match(/[([{]/g)?.length ?? 0) - (s.match(/[)\]}]/g)?.length ?? 0)

/**
 * Width of one character in cells (a digit of the number font = 1): a space, a point and a comma
 * are narrow, the euro sign is wide. Measured, not guessed — cycle 26 QA saw "= ?" clipped at 390px
 * when every character counted the same.
 */
export function charCells(c: string): number {
  if (/\s/.test(c)) return 0.5
  if (c === '.' || c === ',') return 0.5
  if (c === '€') return 1.65
  return 1
}

/** Width of a token list in character cells (a stacked fraction counts its wider half). */
export function tokensWidth(tokens: MathToken[]): number {
  let w = 0
  for (const tk of tokens) {
    switch (tk.type) {
      case 'text':
        for (const c of tk.text) w += charCells(c)
        break
      case 'frac':
        w += 0.8 * Math.max(textWidth(tk.num), textWidth(tk.den)) + 0.4
        break
      case 'pow':
        // a stacked fractional exponent (cycle 28) is as wide as its wider half
        w += textWidth(tk.base) + 0.6 * (expFraction(tk.exp) ? Math.max(...expFraction(tk.exp)!.map((p) => p.length)) + 0.6 : tk.exp.length)
        break
      case 'sqrt':
        w += 1 + (tk.index ? 0.4 : 0) + textWidth(tk.arg.replace(/^\((.*)\)$/, '$1'))
        break
      case 'log':
        // "log" in the letter font is wider than three digits; the base is a small subscript
        // (+ the gap before an argument without brackets)
        w += (tk.name === 'ln' ? 1.8 : 2.6) + 0.6 * tk.base.length + 0.2 + (tk.arg !== undefined ? textWidth(tk.arg) + (tk.arg.startsWith('(') ? 0 : 0.35) : 0)
        break
      case 'sub':
        w += textWidth(tk.base) + 0.6 * tk.sub.length + 0.1
        break
      case 'bar':
        // a filled / empty square is wider than a digit cell (cycle 31: 12 squares must fit at 320 px)
        w += tk.text.length * 1.4
        break
      case 'lim':
        // `x→+∞` and `x→−2⁺` (cycle 48) are wider than the word above them
        w += /∞/.test(tk.to) || tk.side ? 5.2 : 3
        break
      case 'int':
        // the tall sign, and the limits beside it at about 0.6 size (cycle 29: `1/2`, `−3`, `k`)
        w += 1.2 + (tk.lo || tk.hi ? 0.4 + 0.6 * Math.max(tk.lo.length, tk.hi.length) : 0)
        break
      case 'fn':
        w += 3
        break
      case 'matrix':
        w += matrixWidth(tk.rows)
        break
      case 'mop':
        w += textWidth(tk.m) + 0.6
        break
      case 'det':
        w += 2.4 + textWidth(tk.arg)
        break
      case 'entry':
        w += textWidth(tk.m) + 1.2
        break
      case 'count':
        w += 3 + textWidth(tk.s)
        break
      case 'truth':
        w += 1
        break
      case 'impl':
        w += textWidth(tk.a) + textWidth(tk.b) + 2
        break
      case 'prime':
        // the letter and its prime(s), then its argument `(x)` (cycle 29)
        w += 1.3 + (tk.order === 2 ? 0.35 : 0) + (tk.arg !== undefined ? textWidth(tk.arg) : 0)
        break
      case 'deriv':
        // stacked like a fraction: `d²y` over `dx²` (cycle 29)
        w += 0.8 * (2 + (tk.order === 2 ? 0.6 : 0) + (tk.f ? 1 : 0)) + 0.6
        break
    }
  }
  return w
}

/**
 * Grid for a set of choices (cycle 28): `short` (as many 120px+ columns as fit), `wide` (cells of at
 * least 210px) or `long` (one per row). Measured in Chromium: the choice font shrinks to half size
 * at most, then the text would scroll (and be clipped by the button), so the cell must be wide
 * enough for the widest choice at half size (cells × 0.64em × 13.5px ≤ cell − 30px): 116px cells
 * hold up to 12 cells, 210px cells up to 21; at 16+ cells a full row is used.
 */
export type ChoicesLayout = 'short' | 'wide' | 'long'
export function choicesLayout(choices: string[]): ChoicesLayout {
  // a matrix with 3+ columns (cycle 30) is wide and tall: a row of its own, never squeezed
  if (choices.some((c) => parseMath(c).some((tk) => tk.type === 'matrix' && tk.rows[0].length >= 3))) return 'long'
  const w = Math.max(0, ...choices.map((c) => layoutExpression(c).width))
  if (w > 16) return 'long'
  if (w > 8) return 'wide'
  return 'short'
}

/**
 * Layout of a match question's items on a phone (cycle 32): `pairs` (two columns, left and right
 * side by side) or `stacked` (one item per row: the left items, then the right ones) when an item
 * is too wide for half a screen: a set such as `{1, 2, 4, 5, 6, 8, 9, 10}` or a 3-column matrix.
 */
export const MATCH_STACK_WIDTH = 11
/** …but a stacked fraction cannot shrink or wrap, so it needs some room to spare (cycle 48 QA). */
export const MATCH_STACK_FRAC_WIDTH = 6.5
export function matchLayout(items: string[]): 'pairs' | 'stacked' {
  // a matrix with 3+ columns, or a 2 × 2 with wide entries (−12, 1/2…), does not fit half a 320px screen
  if (items.some((c) => parseMath(c).some((tk) => tk.type === 'matrix' && (tk.rows[0].length >= 3 || matrixWidth(tk.rows) > 9)))) return 'stacked'
  const limit = (c: string) => (parseMath(c).some((tk) => tk.type === 'frac') ? MATCH_STACK_FRAC_WIDTH : MATCH_STACK_WIDTH)
  return items.some((c) => textWidth(c) > limit(c)) ? 'stacked' : 'pairs'
}

/**
 * Width of a drawn matrix in character cells (cycle 30): every column as wide as its widest entry
 * (a fraction entry counts its wider half, like a stacked fraction) plus the cell padding (0.7 em
 * ≈ 1.1 cells), and the two brackets with their gaps (1.2 cells each).
 */
export function matrixWidth(rows: string[][]): number {
  const cols = rows[0]?.length ?? 0
  let w = 2.4
  for (let c = 0; c < cols; c++) w += Math.max(...rows.map((r) => textWidth(r[c] ?? ''))) + 1.1
  return w
}

/** Width of a math text in character cells. */
export function textWidth(text: string): number {
  return tokensWidth(parseMath(text))
}

function pushTok(out: MathToken[], tk: MathToken) {
  const prev = out[out.length - 1]
  if (tk.type === 'text' && prev?.type === 'text') prev.text += tk.text
  else out.push(tk.type === 'text' ? { ...tk } : tk)
}

/**
 * Split parsed prose into groups: every equation or expression inside a sentence (operands joined
 * by operators, `sin θ`, `220 €`, a bracket that is still open…) becomes one `unit` group, which
 * the renderer keeps on one line. Breaks stay possible between words and between two equations
 * (`x = 2, y = 3` → two units).
 */
export function groupUnits(tokens: MathToken[]): MathGroup[] {
  // 1. words and breakable whitespace
  const pieces: Piece[] = []
  let cur: Word | null = null
  const flush = () => {
    if (cur) pieces.push({ word: cur })
    cur = null
  }
  const addPart = (p: Part) => {
    cur ??= { parts: [], text: '', math: false, prefix: true }
    cur.parts.push(p)
    if (p.type === 'text') {
      cur.text += p.text
      cur.prefix = false
    } else {
      cur.math = true
      // a logarithm without a bracket (`log₂ 8`) is a prefix of its argument, like `sin`; so is the
      // operator d/dx (cycle 29)
      if (p.type !== 'fn' && p.type !== 'lim' && p.type !== 'int' && !(p.type === 'log' && p.arg === undefined) && !(p.type === 'deriv' && !p.f)) cur.prefix = false
    }
  }
  for (const tk of tokens) {
    if (tk.type !== 'text') {
      addPart(tk)
      continue
    }
    for (const s of tk.text.split(BREAKABLE_WS)) {
      if (!s) continue
      if (/^[^\S\u00a0\u202f]+$/u.test(s)) {
        flush()
        pieces.push({ ws: s })
      } else addPart({ type: 'text', text: s })
    }
  }
  flush()

  // 2. runs of words that form one equation
  const kinds = pieces.map((p) => ('word' in p ? classify(p.word) : null))
  const inUnit = new Array<boolean>(pieces.length).fill(false)
  const wordIdx = pieces.map((p, i) => ('word' in p ? i : -1)).filter((i) => i >= 0)
  let k = 0
  while (k < wordIdx.length) {
    const startKind = kinds[wordIdx[k]]
    if (startKind !== 'operand' && startKind !== 'prefix') {
      k++
      continue
    }
    const run = [wordIdx[k]]
    let need = startKind === 'prefix'
    let depth = depthOf((pieces[wordIdx[k]] as { word: Word }).word.text)
    let lastGood = 0 // index in run of the last word that completes the equation
    let j = k + 1
    for (; j < wordIdx.length; j++) {
      const kind = kinds[wordIdx[j]]
      if (need) {
        if (kind !== 'operand' && kind !== 'prefix') break
        need = kind === 'prefix'
      } else if (kind === 'op') need = true
      else if (kind === 'suffix') {
        /* 36 cm, 220 €, … dx */
      } else if (kind === 'operand' && depth > 0) {
        /* inside a bracket: (1, 3) */
      } else break
      run.push(wordIdx[j])
      depth += depthOf((pieces[wordIdx[j]] as { word: Word }).word.text)
      if (!need) lastGood = run.length - 1
    }
    const words = run.slice(0, lastGood + 1)
    const single = words.length === 1 ? (pieces[words[0]] as { word: Word }).word : null
    // One word needs a unit only when it glues text to drawn maths ("2x+3/4").
    if (!single || (single.math && single.parts.length > 1)) {
      for (let i = words[0]; i <= words[words.length - 1]; i++) inUnit[i] = true
    }
    k = wordIdx.indexOf(words[words.length - 1]) + 1
  }

  // 3. groups
  const groups: MathGroup[] = []
  pieces.forEach((p, i) => {
    const unit = inUnit[i]
    let g = groups[groups.length - 1]
    if (!g || g.unit !== unit) {
      g = { unit, tokens: [], width: 0 }
      groups.push(g)
    }
    if ('ws' in p) pushTok(g.tokens, { type: 'text', text: p.ws })
    else p.word.parts.forEach((part) => pushTok(g.tokens, part))
  })
  for (const g of groups) if (g.unit) g.width = tokensWidth(g.tokens)
  return groups
}

/** One line of a displayed expression; `lhs`/`rhs` are set when the line is aligned on its `=`. */
export interface ExprLine {
  text: string
  lhs?: string
  rhs?: string
}

export interface ExprLayout {
  /** Two or more given equations: one per line, aligned on `=`. */
  stacked: boolean
  /** Units: whole lines when stacked; otherwise pieces that may wrap between them (never inside). */
  lines: ExprLine[]
  /** Width of the widest line (stacked: widest left side + widest right side), in character cells. */
  width: number
  /** Counting objects (a row of ★ / emoji): rows of tidy groups (5 each, two groups = 10 per row). */
  counting?: string[][]
}

/** A glyph used as a counting object: stars, dots, hearts, any emoji / pictograph. */
const COUNT_GLYPH = /^(?:[\u2605\u2606\u25CF\u25CB\u2665\u2764]|\p{Extended_Pictographic})\uFE0F?$/u
const COUNT_GROUP = 5
const COUNT_ROW = 2

/**
 * Counting objects: an expression made only of one repeated glyph (stars, apples…) and spaces,
 * at least six of them. Returns rows of groups — the author's own groups (split on spaces) or
 * chunks of 5 — two groups (10 objects) per row, so a child counts without scrolling.
 * null for everything else (normal maths expressions).
 */
export function countingRows(text: string): string[][] | null {
  const glyphs = Array.from(text.replace(/\s+/g, ''))
  if (glyphs.length < 6 || !glyphs.every((g) => COUNT_GLYPH.test(g) || g === '\uFE0F')) return null
  const objs: string[] = []
  for (const g of glyphs) {
    if (g === '\uFE0F') objs[objs.length - 1] += g
    else objs.push(g)
  }
  if (new Set(objs).size !== 1 || objs.length < 6) return null
  const spaced = text.trim().split(/\s+/)
  const groups =
    spaced.length > 1 && spaced.every((x) => Array.from(x).length <= COUNT_GROUP * 2)
      ? spaced
      : Array.from({ length: Math.ceil(objs.length / COUNT_GROUP) }, (_, i) => objs.slice(i * COUNT_GROUP, (i + 1) * COUNT_GROUP).join(''))
  const rows: string[][] = []
  for (let i = 0; i < groups.length; i += COUNT_ROW) rows.push(groups.slice(i, i + COUNT_ROW))
  return rows
}

/** Split at a separator outside brackets / braces. */
function splitTop(text: string, sep: string): string[] {
  const out: string[] = []
  let depth = 0
  let start = 0
  for (let i = 0; i < text.length; i++) {
    const c = text[i]
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth = Math.max(0, depth - 1)
    else if (depth === 0 && text.startsWith(sep, i)) {
      out.push(text.slice(start, i))
      start = i + sep.length
      i += sep.length - 1
    }
  }
  out.push(text.slice(start))
  return out
}

/**
 * Where a line that cannot be made to fit may break (cycle 31): at the top-level operators
 * ` + `, ` − `, ` × `, ` ÷ `, ` = `, ` → ` (the operator starts the next piece) and after `, `; never
 * inside brackets, a number with its unit (no-break space), or a run of bar squares.
 */
export function splitAtOperators(text: string): string[] {
  const out: string[] = []
  let depth = 0
  let start = 0
  for (let i = 0; i < text.length; i++) {
    const c = text[i]
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth = Math.max(0, depth - 1)
    else if (depth === 0 && i > start) {
      if (c === ',' && text[i + 1] === ' ') {
        out.push(text.slice(start, i + 1))
        start = i + 2
        i++
      } else if (c === ' ' && /^[+−\-×÷=→] /.test(text.slice(i + 1, i + 3))) {
        out.push(text.slice(start, i))
        start = i + 1
      }
    }
  }
  out.push(text.slice(start))
  return out.filter((x) => x.length > 0)
}

/**
 * Split one long brace list into `parts` pieces after ", " (cycle 32): `U = {1, 2, 3, 4, 5, 6}` →
 * `U = {1, 2, 3,` / `4, 5, 6}`. Every piece keeps whole elements (a number is never cut, a pair
 * `(1, 2)` or a nested set stays whole), the `{` stays with the first element and the `}` with the
 * last, and the pieces hold about the same number of elements. Text outside the braces stays with
 * the first / last piece. A text without a list of at least two elements comes back whole.
 */
export function splitBraceList(text: string, parts: number): string[] {
  const open = text.indexOf('{')
  if (open < 0 || parts < 2) return [text]
  let depth = 0
  let close = -1
  const elements: string[] = []
  let start = open + 1
  for (let i = open; i < text.length; i++) {
    const c = text[i]
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) {
      depth--
      if (depth === 0) {
        close = i
        break
      }
    } else if (depth === 1 && c === ',' && text[i + 1] === ' ') {
      elements.push(text.slice(start, i))
      start = i + 2
      i++
    }
  }
  if (close < 0) return [text]
  elements.push(text.slice(start, close))
  const n = Math.min(parts, elements.length)
  if (n < 2) return [text]
  const head = text.slice(0, open + 1)
  const tail = text.slice(close)
  const out: string[] = []
  let at = 0
  for (let k = 0; k < n; k++) {
    const take = Math.ceil((elements.length - at) / (n - k))
    const chunk = elements.slice(at, at + take).join(', ')
    at += take
    out.push(`${k === 0 ? head : ''}${chunk}${k === n - 1 ? tail : ','}`)
  }
  return out
}

/** How many elements the longest brace list of a text has (0 when there is none). */
export function braceElements(text: string): number {
  return text.includes('{') ? splitBraceList(text, 1000).length : 0
}

/**
 * Lay out an expression line (`question.expression`, lesson expressions): `x + y = 10, x − y = 4
 * → x = ?` becomes three aligned lines; `f(x) = x^2 − 3x → f(−2) = ?` two units that sit side by
 * side when there is room and stack when there isn't; everything else one unit.
 */
export function layoutExpression(text: string): ExprLayout {
  const counting = countingRows(text)
  if (counting) return { stacked: false, lines: [{ text }], width: 6, counting }
  // an implication p → q (cycle 30) is maths inside a line, never the "→ asked" separator
  const IMPL_MARK = '\u0001'
  const masked = text.replace(new RegExp(IMPLICATION.source, 'gu'), (m) => m.replace('→', IMPL_MARK))
  const arrow = splitTop(masked, ' → ').map((p) => p.split(IMPL_MARK).join('→'))
  // logic (cycle 30): `p = T, q = F: (p ∧ ¬q) → q` — the values, then the statement on its own line
  const colon = arrow.length === 1 ? splitTop(text, ': ') : []
  if (colon.length === 2 && LOGIC_CONTEXT.test(text)) {
    const lines: ExprLine[] = [{ text: `${colon[0]}:` }, { text: colon[1] }]
    return { stacked: false, lines, width: Math.max(...lines.map((l) => textWidth(l.text))) }
  }
  const given = arrow[0]
  const asked = arrow.length > 1 ? arrow.slice(1).join(' → ') : null
  const parts = splitTop(given, ', ')
  // the two conditions of every region with amounts (cycle 49) share a line
  if (parts.length > 2 && parts[0] === 'x ≥ 0' && parts[1] === 'y ≥ 0') parts.splice(0, 2, 'x ≥ 0, y ≥ 0')
  const equations = parts.filter((p) => p.includes(' = ')).length
  if (parts.length >= 2 && equations >= 2) {
    const lines: ExprLine[] = [...parts, ...(asked !== null ? [`→ ${asked}`] : [])].map((t) => {
      const at = t.indexOf(' = ')
      return at < 0 ? { text: t } : { text: t, lhs: t.slice(0, at), rhs: t.slice(at + 3) }
    })
    const aligned = lines.filter((l) => l.lhs !== undefined)
    const lw = Math.max(0, ...aligned.map((l) => textWidth(l.lhs!)))
    const rw = Math.max(0, ...aligned.map((l) => textWidth(l.rhs!)))
    const full = Math.max(0, ...lines.filter((l) => l.lhs === undefined).map((l) => textWidth(l.text)))
    return { stacked: true, lines, width: Math.max(lw + rw + 2, full) }
  }
  // Cycle 30: a long given part also breaks after each top-level ", " (`P(x) = …, 0 < x < 10`), so the
  // domain / condition clause wraps to its own line instead of being clipped; the comma stays put.
  // Short lists stay whole (`(1, 3), (3, 7)`): they fit, and read better together.
  const condition = parts.slice(1).some((t) => /[<>≤≥∈]/.test(t))
  // A list of four or more terms (`19, 25, 31, 37, 43, ?`) wraps from a lower width: its last terms
  // (and the `?` the answer depends on) must never sit hidden under the scroll fade (cycle 31, 320 px).
  const split = parts.length > 1 && (condition || textWidth(given) > 16 || (parts.length >= 4 && textWidth(given) > 10))
  const givenUnits = (split ? parts : [given]).map((t, i) => ({ text: split && i < parts.length - 1 ? `${t},` : t }))
  const lines: ExprLine[] = [...givenUnits, ...(asked !== null ? [{ text: `→ ${asked}` }] : [])]
  return { stacked: false, lines, width: Math.max(...lines.map((l) => textWidth(l.text))) }
}

/** CSS class that sizes an expression to its container (`m-w-6` … `m-w-48`, even steps). */
export function widthClass(width: number): string {
  const w = Math.min(48, Math.max(6, Math.ceil(width / 2) * 2))
  return `m-w-${w}`
}
