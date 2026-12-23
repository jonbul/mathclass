import type { Locale } from '@/api/types'
import { figureLabel, toFigure, type TriangleFigure, type Translate as FigTranslate } from '@/utils/figure'
import { speakMath, tFor, type Params } from '@/utils/speech'

/** Spoken descriptions of question figures (cycle 20), apart from speech.ts so the figure code stays out of the first download. */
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
