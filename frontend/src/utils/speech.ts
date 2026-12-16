/**
 * Spoken text for screen readers (cycle 20): maths read aloud and figure descriptions, in any of
 * the five UI languages, independent of the component tree (used by live announcements too).
 *
 *  - `speakMath("3/4 × 2 ≤ π", "en")` → "3 over 4 times 2 is less than or equal to pi"
 *  - `describeFigure(figure, "es")` → the figure's text alternative in Spanish (rect, triangle with
 *    legs / hypotenuse, circle, angles, cuboid, L-shape, graph).
 */
import type { Locale } from '@/api/types'
import { i18n } from '@/i18n'
import { figureLabel, toFigure, type TriangleFigure, type Translate as FigTranslate } from '@/utils/figure'
import { localizeDecimals, parseMath, prettyMinus, spokenToken, SUPER_TO_PLAIN } from '@/utils/math'

type Params = Record<string, string | number>
/** A translator bound to one locale (not the UI one), for text built outside components. */
export function tFor(locale: Locale): (key: string, params?: Params) => string {
  const t = i18n.global.t as unknown as (k: string, p: Params, o: { locale: Locale }) => string
  return (key, params) => t(key, params ?? {}, { locale })
}

// ---------------------------------------------------------------- operators
/** Symbol → `math.*` message. Everything a screen reader may skip or read in the wrong language. */
export const SYMBOL_WORDS: Record<string, string> = {
  '×': 'times',
  '·': 'times',
  '⋅': 'times',
  '÷': 'dividedBy',
  '−': 'minus',
  '+': 'plus',
  '=': 'equals',
  '≠': 'notEqual',
  '≈': 'approx',
  '<': 'less',
  '>': 'greater',
  '≤': 'lessEq',
  '≥': 'greaterEq',
  '±': 'plusMinus',
  'π': 'pi',
  '∞': 'infinity',
  '→': 'then',
  '°': 'degrees',
  // world 13 (cycle 27): u ⊥ v, a line parallel to another
  '⊥': 'perpendicularTo',
  '∥': 'parallelTo',
  // world 16 (cycle 30): logic and sets
  '¬': 'not',
  '∧': 'and',
  '∨': 'or',
  '↔': 'iff',
  '≡': 'equivalent',
  '∪': 'union',
  '∩': 'intersection',
  '∖': 'setMinus',
  '∈': 'elementOf',
  '∉': 'notElementOf',
  '⊂': 'subsetOf',
  '⊆': 'subsetEqOf',
  '∅': 'emptySet',
}
/**
 * The symbols that get their own labelled span in the page (MathTokens). `+ = < > °` are read
 * correctly by every screen reader in every language, so they stay plain text there (fewer
 * stops while reading); `speakMath` still turns them into words.
 */
export const LABELLED_SYMBOLS = new Set(['×', '·', '⋅', '÷', '−', '±', '≤', '≥', '≠', '≈', 'π', '∞', '→', '⊥', '∥', '¬', '∧', '∨', '↔', '≡', '∪', '∩', '∖', '∈', '∉', '⊂', '⊆', '∅'])

/**
 * World 16 notation (cycle 30, docs/API.md "World 16 notation"): a set written out `{1, 3, 5}` is
 * "the set 1, 3, 5" (`{}` the empty set) and `n(A)` is "the number of elements of A", both one
 * labelled group in the page.
 */
const SET_BRACES = /\{([^{}]{0,60})\}/gu
const SET_AT = /\{([^{}]{0,60})\}/uy
const COUNT_OF = /(?<![\p{L}])n\(([^()]{1,24})\)/gu
const COUNT_AT = /n\(([^()]{1,24})\)/uy
function setWord(inner: string, t: (key: string, params?: Params) => string): string {
  const list = inner.trim()
  return list ? t('math.setOf', { list: speakSymbols(list, t).trim() }) : t('math.emptySet')
}

/**
 * World 13 notation (cycle 27, docs/API.md "World 13 notation"): `u · v` with spaces around the
 * dot between vectors is a dot product (spoken "dot"; `a·x` without spaces stays "times"), `|u|`
 * / `|AB|` is a length, and a slope name with ∥ / ⊥ attached (`m∥`, `m⊥`) is "m parallel" /
 * "m perpendicular". The Catalan `l·l` is a letter, never "times".
 */
const LENGTH_BARS = /\|([\p{L}\d(), −-]{1,12})\|/gu
const LENGTH_AT = /\|([\p{L}\d(), −-]{1,12})\|/uy
const isCatalanL = (text: string, i: number) => text[i] === '·' && /l/i.test(text[i - 1] ?? '') && /l/i.test(text[i + 1] ?? '')
/** Word for the symbol at text[i] (with its context), or null for ordinary text. */
function symbolWord(text: string, i: number, t: (key: string, params?: Params) => string): string | null {
  const c = text[i]
  if (isCatalanL(text, i)) return null
  if (c === '·' && /[\p{L})]\s$/u.test(text.slice(0, i)) && /^\s[\p{L}(]/u.test(text.slice(i + 1))) return t('math.dot')
  if ((c === '∥' || c === '⊥') && /\p{L}$/u.test(text.slice(0, i))) return t(c === '∥' ? 'math.parallel' : 'math.perpendicular')
  return LABELLED_SYMBOLS.has(c) ? t(`math.${SYMBOL_WORDS[c]}`) : null
}

const SYMBOL_RE = new RegExp(`[${Object.keys(SYMBOL_WORDS).join('').replace(/[-\\\]^]/g, '\\$&')}]`, 'g')

/** Plain text with every operator symbol spoken as a word. A hyphen counts only as a minus sign. */
const SUPER_DIGITS: Record<string, string> = SUPER_TO_PLAIN

export function speakSymbols(text: string, t: (key: string, params?: Params) => string): string {
  return text
    // a letter with Unicode superscripts: x², a⁻², aⁿ, aᵐ (cycle 28)
    .replace(/(\p{L})([⁰¹²³⁴⁵⁶⁷⁸⁹⁻ⁿᵐˣ]+)/gu, (_m, base: string, sup: string) => {
      const exp = [...sup].map((c) => SUPER_DIGITS[c]).join('')
      if (exp === '2') return t('math.squared', { base })
      if (exp === '3') return t('math.cubed', { base })
      return t('math.power', { base, exp: exp.replace('−', `${t('math.minus')} `) })
    })
    // a coefficient and its letter are two words: "−2x" → "minus 2 x"
    .replace(/(\d)(\p{L})/gu, '$1 $2')
    // the differential after an integral (cycle 29): "dx" → "d x", so it is not read as one word
    .replace(/(?<![\p{L}])d([xty])(?![\p{L}])/gu, 'd $1')
    .replace(/(^|[\s(=])-(?=[\s\d(])/g, '$1−')
    // world 16 (cycle 30): {1, 3, 5} = the set 1, 3, 5; n(A) = the number of elements of A
    .replace(SET_BRACES, (_m, inner: string) => ` ${setWord(inner, t)} `)
    .replace(COUNT_OF, (_m, inner: string) => ` ${t('math.countOf', { s: speakSymbols(inner, t).trim() })} `)
    // world 13 (cycle 27): |u| = the length of u (spoken before the symbols, its inside too)
    .replace(LENGTH_BARS, (_m, inner: string) => ` ${t('math.lengthOf', { v: inner })} `)
    .replace(SYMBOL_RE, (c, i: number, all: string) => {
      if (c === '·' && isCatalanL(all, i)) return c
      const w = symbolWord(all, i, t) ?? t(`math.${SYMBOL_WORDS[c]}`)
      return ` ${w} `
    })
    .replace(/\s+/g, ' ')
    .replace(/\(\s+/g, '(')
    .replace(/\s+\)/g, ')')
    .replace(/\s+([,.;:])/g, '$1')
}

export interface SymbolSegment {
  text: string
  /** Spoken word for a labelled symbol; absent for ordinary text. */
  word?: string
  /** A prime mark (′ ″): drawn with the prime font so it never looks like an acute accent. */
  prime?: boolean
}

/** Prime marks: derivative / transformed-point primes. */
export const PRIME_CHARS = /[′″]/

/** Split text into ordinary runs and labelled symbols (for `<span role="img" aria-label>`). */
export function symbolSegments(text: string, t: (key: string, params?: Params) => string): SymbolSegment[] {
  const out: SymbolSegment[] = []
  let buf = ''
  for (let i = 0; i < text.length; i++) {
    const c = text[i]
    // world 13 (cycle 27): `|u|` is one labelled group, "the length of u"
    if (c === '|') {
      LENGTH_AT.lastIndex = i
      const m = LENGTH_AT.exec(text)
      if (m) {
        if (buf) out.push({ text: buf })
        buf = ''
        out.push({ text: m[0], word: t('math.lengthOf', { v: m[1] }) })
        i += m[0].length - 1
        continue
      }
    }
    // world 16 (cycle 30): `{1, 3, 5}` and `n(A)` are one labelled group each
    if (c === '{' || (c === 'n' && text[i + 1] === '(' && !/\p{L}/u.test(text[i - 1] ?? ''))) {
      const re = c === '{' ? SET_AT : COUNT_AT
      re.lastIndex = i
      const m = re.exec(text)
      if (m) {
        if (buf) out.push({ text: buf })
        buf = ''
        out.push({ text: m[0], word: c === '{' ? setWord(m[1], t) : t('math.countOf', { s: speakSymbols(m[1], t).trim() }) })
        i += m[0].length - 1
        continue
      }
    }
    const word = PRIME_CHARS.test(c) ? null : symbolWord(text, i, t)
    if (PRIME_CHARS.test(c)) {
      if (buf) out.push({ text: buf })
      buf = ''
      out.push({ text: c, prime: true })
    } else if (word) {
      if (buf) out.push({ text: buf })
      buf = ''
      out.push({ text: c, word })
    } else buf += c
  }
  if (buf) out.push({ text: buf })
  return out
}

/** A maths expression (or a sentence with maths in it) as words, in `locale`. */
export function speakMath(expr: string, locale: Locale): string {
  const t = tFor(locale)
  const plain = (s: string) => speakSymbols(s, t)
  const text = prettyMinus(localizeDecimals(expr ?? '', locale))
  return tidySpoken(parseMath(text)
    .map((tk) => spokenToken(tk, (k, p) => t(k, p), plain))
    .join(' '))
}

/** Collapse spaces, drop spaces inside brackets and before punctuation, and a trailing comma. */
export function tidySpoken(s: string): string {
  return s
    .replace(/\s+/g, ' ')
    .replace(/\(\s+/g, '(')
    .replace(/\s+\)/g, ')')
    .replace(/\s+([,.;:])/g, '$1')
    .replace(/,+(?=[,.;:!?])/g, '')
    .replace(/[\s,]+$/, '')
    .trim()
}

const RELATION_WORD: Record<string, string> = { '<': 'relLess', '>': 'relGreater', '=': 'relEqual' }

/**
 * An answer as words for announcements. A comparison answer (`<`, `>`, `=`) is the symbol and
 * its name — "The correct answer is >, greater than" — never "is is greater than".
 */
export function speakAnswer(answer: string, locale: Locale): string {
  const a = (answer ?? '').trim()
  if (RELATION_WORD[a]) return `${a}, ${tFor(locale)(`math.${RELATION_WORD[a]}`)}`
  return speakMath(a, locale)
}

// ---------------------------------------------------------------- figures
const isUnknownLabel = (s: string) => /^\s*(\?|\p{L})\s*$/u.test(s)
/** Legs touching the right-angle vertex, then the hypotenuse opposite it. */
const RIGHT_SIDES: Record<'A' | 'B' | 'C', ['AB' | 'BC' | 'CA', 'AB' | 'BC' | 'CA', 'AB' | 'BC' | 'CA']> = {
  A: ['AB', 'CA', 'BC'],
  B: ['AB', 'BC', 'CA'],
  C: ['BC', 'CA', 'AB'],
}

function rightTriangleSentence(f: TriangleFigure, t: (key: string, params?: Params) => string, locale: Locale): string {
  const [a, b, c] = RIGHT_SIDES[f.right_angle!]
  const val = (side: 'AB' | 'BC' | 'CA') => {
    const s = f.labels?.[side]
    if (!s) return side
    return isUnknownLabel(s) ? t('figure.unknownValue', { v: s }) : speakMath(s, locale)
  }
  return t('figure.legsHyp', { a: val(a), b: val(b), c: val(c) })
}

/** Message keys whose parameters are already spoken text (never re-parsed as maths). */
const PROSE_KEYS = new Set(['figure.label'])
/** Parameters that are words (vertex / side names, chart categories and titles), never maths. */
const PROSE_PARAMS = new Set(['side', 'p', 'name', 'names', 'glyph', 'mark', 'size'])

/**
 * Text alternative of a question figure in `locale` ('' for a missing or broken figure): the
 * shape, its labelled measures and marks; a right triangle also names its legs and hypotenuse
 * ("… The legs are 3 cm and 4 cm; the hypotenuse is marked ?"). Measures and functions are
 * spoken as words ("130°" → "130 degrees", "x² − 4x" → "x to the power of 2 minus 4x"); only the
 * values are read as maths, never the sentence around them.
 */
export function describeFigure(raw: unknown, locale: Locale): string {
  const t = tFor(locale)
  const spokenT: FigTranslate = (key, params) => {
    if (!params || PROSE_KEYS.has(key)) return t(key, params)
    const out: Params = {}
    // names and titles (chart categories, cycle 24) are words, never re-read as maths
    for (const [k, v] of Object.entries(params)) out[k] = typeof v === 'string' && !PROSE_PARAMS.has(k) ? speakMath(v, locale) : v
    return t(key, out)
  }
  const base = figureLabel(raw, spokenT, locale)
  const f = toFigure(raw)
  if (!base || !f) return ''
  const full = f.type === 'triangle' && f.right_angle ? `${base} ${rightTriangleSentence(f, t, locale)}` : base
  // Basque suffixes after a spoken number word join it: "120 gradu-ko" → "120 graduko"
  return locale === 'eu' ? full.replace(/(gradu)-(\p{L})/gu, '$1$2') : full
}
