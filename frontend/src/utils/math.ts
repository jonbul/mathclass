/**
 * Tiny math-notation parser for question texts: `3/4` (stacked fraction), `2^3` / `2³` (power)
 * and `√49` / `√(9/16)` (square root). Since cycle 13 also (docs/API.md "Worlds 9–11 notation"):
 * `(x^2 − 9)/(x − 3)` (bracketed numerator over bracketed denominator), `√3/2` (= (√3)/2),
 * `lim x→3` (limit with its approach underneath), `∫_0^2` (definite integral with its limits),
 * `sin` / `cos` / `tan` (spoken as sine…), `f′` (derivative prime, spoken "f prime").
 * Everything else (π, °, θ, `{−5, 3}`, `f(x)`) stays plain text. Rendering lives in
 * components/MathText.vue (pure HTML + classes — no inline styles, no eval: CSP-safe).
 */
import { decimalSeparator } from '@/utils/format'
import type { Locale } from '@/api/types'

export type MathToken =
  | { type: 'text'; text: string }
  | { type: 'frac'; num: string; den: string }
  | { type: 'pow'; base: string; exp: string }
  | { type: 'sqrt'; arg: string }
  | { type: 'bar'; shaded: number; total: number; text: string }
  | { type: 'lim'; v: string; to: string }
  | { type: 'int'; lo: string; hi: string }
  | { type: 'fn'; name: 'sin' | 'cos' | 'tan' }
  | { type: 'prime'; f: string }

const NUM = String.raw`\d+(?:[.,]\d+)?`
/** A parenthesised group without nested parentheses: `(−2)`, `(2/3)`, `(x^2 − 9)`. */
const GROUP = String.raw`\([^()]*\)`
const SIGNED_INT = String.raw`[−-]?\d+`
const SUPERS = '⁰¹²³⁴⁵⁶⁷⁸⁹⁻'
const SUPER_TO_PLAIN: Record<string, string> = {
  '⁰': '0', '¹': '1', '²': '2', '³': '3', '⁴': '4', '⁵': '5', '⁶': '6', '⁷': '7', '⁸': '8', '⁹': '9', '⁻': '−',
}

const PATTERN = new RegExp(
  [
    // definite integral ∫_a^b (limits: whole numbers, maybe negative)
    String.raw`∫_(?<lo>${SIGNED_INT})\^(?<hi>${SIGNED_INT})`,
    // limit: lim x→3, lim x→−1
    String.raw`lim\s*(?<lv>\p{L})\s?→\s?(?<la>[−-]?${NUM}|∞)`,
    // bracketed numerator over bracketed denominator: (x^2 − 9)/(x − 3)
    String.raw`(?<gn>${GROUP})\s?\/\s?(?<gd>${GROUP})`,
    // a symbolic power over a bracket or a whole number: x^(n + 1)/(n + 1), x^n/n (cycle 14)
    String.raw`(?<!\p{L})(?<pn>\p{L}\^(?:\([^()]*\p{L}[^()]*\)|\p{L}(?!\p{L})))\s?\/\s?(?<pd>${GROUP}|\d+(?![\d.,]))`,
    // a root over a whole number: √3/2 means (√3)/2 (the root covers only the number after it)
    String.raw`(?<![\d.,?/])(?<rn>√\d+)\/(?<rd>\d+)(?![\d?/]|[.,]\d)`,
    // square root argument
    String.raw`√\s?(?<sq>${NUM}|\?|${GROUP})`,
    // power base and exponent (caret form); a letter base may follow a coefficient (2x^2). Since
    // cycle 14 the exponent may also be symbolic: one letter (x^n) or a bracketed expression
    // (x^(n − 1), x^(n + 1)) — the brackets are dropped in the superscript.
    String.raw`(?<pb>${NUM}|\?|${GROUP}|(?<!\p{L})\p{L})\^(?<pe>${GROUP}|[−-]?\d+|\?|\p{L}(?!\p{L}))`,
    // power base and exponent (Unicode superscripts)
    String.raw`(?<ub>${NUM}|\?|${GROUP})(?<ue>[${SUPERS}]+)`,
    // numerator, denominator — whole numbers only, not part of a decimal or a longer run
    String.raw`(?<![\d.,?/])(?<fn>\d+|\?)\/(?<fd>\d+|\?)(?![\d?/]|[.,]\d)`,
    // shaded bar — a run of ■ (shaded) and □ (empty) cells
    String.raw`(?<bar>[■□]{2,})`,
    // trigonometric function names, only as functions: a space and the angle follow (`sin θ`,
    // `cos 60°`, `tan x`, `sin(…)`), so words such as Spanish "tan" in prompts stay plain text
    String.raw`(?<!\p{L})(?<trig>sin|cos|tan)(?=\s?(?:[θαβφx]|\d|\())`,
    // derivative prime U+2032 after a function name: f′(x)
    String.raw`(?<!\p{L})(?<pf>\p{L})′`,
  ].join('|'),
  'gu',
)

const unwrapGroup = (s: string) => s.replace(/^\((.*)\)$/, '$1')

export function parseMath(text: string): MathToken[] {
  const out: MathToken[] = []
  let last = 0
  const pushText = (s: string) => {
    if (!s) return
    const prev = out[out.length - 1]
    if (prev?.type === 'text') prev.text += s
    else out.push({ type: 'text', text: s })
  }
  for (const m of text.matchAll(PATTERN)) {
    const at = m.index ?? 0
    const g = m.groups ?? {}
    pushText(text.slice(last, at))
    if (g.lo !== undefined) out.push({ type: 'int', lo: g.lo.replace('-', '−'), hi: g.hi.replace('-', '−') })
    else if (g.lv !== undefined) out.push({ type: 'lim', v: g.lv, to: g.la.replace('-', '−') })
    else if (g.gn !== undefined) out.push({ type: 'frac', num: unwrapGroup(g.gn), den: unwrapGroup(g.gd) })
    else if (g.pn !== undefined) out.push({ type: 'frac', num: g.pn, den: unwrapGroup(g.pd) })
    else if (g.rn !== undefined) out.push({ type: 'frac', num: g.rn, den: g.rd })
    else if (g.sq !== undefined) out.push({ type: 'sqrt', arg: g.sq })
    else if (g.pb !== undefined) out.push({ type: 'pow', base: g.pb, exp: g.pe.replace(/^\((.*)\)$/, '$1').replace('-', '−') })
    else if (g.ub !== undefined) out.push({ type: 'pow', base: g.ub, exp: [...g.ue].map((c) => SUPER_TO_PLAIN[c]).join('') })
    else if (g.bar !== undefined) {
      const cells = [...g.bar]
      out.push({ type: 'bar', shaded: cells.filter((c) => c === '■').length, total: cells.length, text: g.bar })
    } else if (g.trig !== undefined) out.push({ type: 'fn', name: g.trig as 'sin' | 'cos' | 'tan' })
    else if (g.pf !== undefined) out.push({ type: 'prime', f: g.pf })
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
  return text.replace(/(\d)[.,](?=\d)/g, `$1${sep}`)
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

export type Translate = (key: string, params: Record<string, string>) => string

/** Screen-reader wording of a text ("3/4 + 1" → "3 over 4 + 1"), via the `math.*` messages. */
export function spokenMath(text: string, t: Translate): string {
  return parseMath(text)
    .map((tk) => spokenToken(tk, t))
    .join('')
}

export function spokenToken(tk: MathToken, t: Translate): string {
  switch (tk.type) {
    case 'text':
      return tk.text
    case 'frac':
      return t('math.over', { a: spokenMath(tk.num, t), b: spokenMath(tk.den, t) })
    case 'pow':
      return t('math.power', { base: spokenMath(tk.base, t), exp: tk.exp })
    case 'sqrt':
      return t('math.sqrt', { x: spokenMath(tk.arg.replace(/^\((.*)\)$/, '$1'), t) })
    case 'bar':
      return t(tk.shaded === 1 ? 'math.barOne' : 'math.bar', { n: String(tk.total), k: String(tk.shaded) })
    case 'lim':
      return t('math.limit', { v: tk.v, a: tk.to })
    case 'int':
      return t('math.integral', { a: tk.lo, b: tk.hi })
    case 'fn':
      return t(`math.${tk.name}`, {})
    case 'prime':
      return t('math.prime', { f: tk.f })
  }
}
