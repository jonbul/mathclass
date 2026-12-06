/**
 * Tiny math-notation parser for question texts: `3/4` (stacked fraction), `2^3` / `2³` (power)
 * and `√49` / `√(9/16)` (square root). Everything else stays plain text. Rendering lives in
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

const NUM = String.raw`\d+(?:[.,]\d+)?`
/** A parenthesised group without nested parentheses: `(−2)`, `(2/3)`. */
const GROUP = String.raw`\([^()]*\)`
const SUPERS = '⁰¹²³⁴⁵⁶⁷⁸⁹⁻'
const SUPER_TO_PLAIN: Record<string, string> = {
  '⁰': '0', '¹': '1', '²': '2', '³': '3', '⁴': '4', '⁵': '5', '⁶': '6', '⁷': '7', '⁸': '8', '⁹': '9', '⁻': '−',
}

const PATTERN = new RegExp(
  [
    // 1: square root argument
    String.raw`√\s?(${NUM}|\?|${GROUP})`,
    // 2: power base, 3: exponent (caret form); a letter base may follow a coefficient (2x^2)
    String.raw`(${NUM}|\?|${GROUP}|(?<!\p{L})\p{L})\^(\(?[−-]?\d+\)?|\?)`,
    // 4: power base, 5: exponent (Unicode superscripts)
    String.raw`(${NUM}|\?|${GROUP})([${SUPERS}]+)`,
    // 6: numerator, 7: denominator — whole numbers only, not part of a decimal or a longer run
    String.raw`(?<![\d.,?/])(\d+|\?)\/(\d+|\?)(?![\d?/]|[.,]\d)`,
    // 8: shaded bar — a run of ■ (shaded) and □ (empty) cells
    String.raw`([■□]{2,})`,
  ].join('|'),
  'gu',
)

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
    pushText(text.slice(last, at))
    if (m[1] !== undefined) out.push({ type: 'sqrt', arg: m[1] })
    else if (m[2] !== undefined) out.push({ type: 'pow', base: m[2], exp: m[3].replace(/^\((.*)\)$/, '$1').replace('-', '−') })
    else if (m[4] !== undefined)
      out.push({ type: 'pow', base: m[4], exp: [...m[5]].map((c) => SUPER_TO_PLAIN[c]).join('') })
    else if (m[8] !== undefined) {
      const cells = [...m[8]]
      out.push({ type: 'bar', shaded: cells.filter((c) => c === '■').length, total: cells.length, text: m[8] })
    } else out.push({ type: 'frac', num: m[6], den: m[7] })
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
      return t('math.over', { a: tk.num, b: tk.den })
    case 'pow':
      return t('math.power', { base: spokenMath(tk.base, t), exp: tk.exp })
    case 'sqrt':
      return t('math.sqrt', { x: spokenMath(tk.arg.replace(/^\((.*)\)$/, '$1'), t) })
    case 'bar':
      return t(tk.shaded === 1 ? 'math.barOne' : 'math.bar', { n: String(tk.total), k: String(tk.shaded) })
  }
}
