import type { InputType } from '@/api/types'

/**
 * Characters allowed in a typed answer: digits, sign, decimal separators, fraction bar, ratio /
 * time colon, coordinate brackets and `;` (cycle 26), spaces. Typing stays lenient whatever the
 * question's `input` type is (the server is the judge); only the on-screen keypad adapts.
 */
export const ANSWER_CHARS = /^[0-9\-.,/:(); ]*$/

export function sanitizeAnswer(raw: string): string {
  return raw
    .replace(/[−–]/g, '-')
    .replace(/[^0-9\-.,/:(); ]/g, '')
    .slice(0, 24)
}

/** Light client-side check so we don't send obviously empty answers. Real validation is server-side. */
export function isSubmittable(raw: string): boolean {
  return /[0-9]/.test(raw.trim())
}

/** Physical keys that type into the answer when focus is elsewhere on the page. */
export const TYPED_KEY = /^[0-9.,\-/:();]$/

const DIGITS = ['1', '2', '3', '4', '5', '6', '7', '8', '9']

export interface KeypadOptions {
  input?: InputType | null
  /** Locale decimal separator ("," or "."). */
  decimal: string
  /** Show the minus key (negative answers are possible). */
  negatives: boolean
}

export interface KeypadLayout {
  /** Keys before the backspace key, in grid order (3 columns). */
  keys: string[]
  /** Columns the backspace key spans so the last row is full (1–3). */
  backSpan: 1 | 2 | 3
}

/** On-screen keypad for a question's `input` type; no `input` → the generic pad (all keys). */
export function keypadLayout({ input, decimal, negatives }: KeypadOptions): KeypadLayout {
  let keys: string[]
  switch (input) {
    case 'integer':
      keys = [...DIGITS, ...(negatives ? ['-'] : []), '0']
      break
    case 'decimal':
      keys = [...DIGITS, ...(negatives ? ['-'] : []), '0', decimal]
      break
    case 'fraction':
      keys = [...DIGITS, ...(negatives ? ['-'] : []), '0', '/']
      break
    case 'ratio':
      keys = [...DIGITS, ':', '0']
      break
    // cycle 26: a clock time `h:mm` (the colon) and a point `(x, y)` (brackets, comma, minus:
    // coordinates can be negative). Euro amounts are `decimal` (both separators accepted).
    case 'time':
      keys = [...DIGITS, ':', '0']
      break
    case 'point':
      keys = [...DIGITS, '-', '0', ',', '(', ')']
      break
    default:
      keys = [...DIGITS, '-', '0', decimal, '/']
  }
  const rest = keys.length % 3
  return { keys, backSpan: rest === 0 ? 3 : ((3 - rest) as 1 | 2) }
}

/** Visible label of a keypad key (a real minus sign instead of the hyphen it types). */
export function keyLabel(k: string): string {
  return k === '-' ? '−' : k
}

const KNOWN_ALGEBRA_SKILLS = ['evaluate_expressions', 'simplify_like_terms', 'one_step_equations', 'two_step_equations', 'equations_negatives_fractions', 'sequences', 'problems_equations']
/**
 * World 7 skills whose typed answers can be negative (docs/API.md, cycle 10). The other algebra
 * skills (one- and two-step equations) have positive whole solutions.
 */
export const SIGNED_ALGEBRA_SKILLS: readonly string[] = ['evaluate_expressions', 'simplify_like_terms', 'equations_negatives_fractions', 'sequences']

/**
 * Worlds 9–11 (cycle 13), world 13 (cycle 27: slopes, vector components, dot products) and world
 * 14 (cycle 28: negative exponents, logarithms below 1, series with negative terms) and world 15
 * (cycle 29: derivative values f′(a), constants of integration, solutions of differential
 * equations; a negative area is diagnosed) and world 16 (cycle 30: determinants, entries, solutions;
 * docs/API.md "Offer `-` for every typed world 16 answer") and worlds 17 and 18 (cycles 46 and 48: solutions of equations, values of x and y): every typed answer may be negative (docs/API.md "Practice sessions").
 */
export const SIGNED_WORLDS: readonly string[] = ['algebra_2', 'trigonometry', 'calculus', 'coordinates', 'exp_log', 'adv_calculus', 'logic_matrices', 'algebra_3', 'function_study']
/**
 * …except world 10's rounded lengths and angles and world 14's amounts that grow or decay. World 15
 * keeps the minus key on every skill, areas and optimal values included (docs/API.md: "Offer `-`
 * and `/` for every world 15 skill" — a negative area is a mistake the checker diagnoses).
 */
export const UNSIGNED_SKILLS: readonly string[] = ['find_side', 'find_angle', 'sine_cosine_rule', 'growth_decay']

/**
 * Could the answer be negative? World 6 (integers), the signed world-7 skills (an unknown skill of
 * world 7 too, to be safe), worlds 9–11 (but not world 10's rounded lengths and angles), or a
 * signed number in the question, or world 12's `range_spread` (cycle 24). Geometry (world 8) answers are lengths, areas and angles: never
 * negative, so no minus key unless the question shows one.
 */
export function negativesPossible(worldKey: string | undefined, expression: string, skillKey?: string): boolean {
  if (worldKey === 'integers_powers') return true
  // world 12 (cycle 24): a missing smallest value of a range question may be negative
  if (skillKey === 'range_spread') return true
  if (worldKey && SIGNED_WORLDS.includes(worldKey) && !(skillKey && UNSIGNED_SKILLS.includes(skillKey))) return true
  if (worldKey === 'algebra_1' && (skillKey == null || SIGNED_ALGEBRA_SKILLS.includes(skillKey) || !KNOWN_ALGEBRA_SKILLS.includes(skillKey))) return true
  return /(^|[^\d\s)])\s*[−-]\d|\([−-]\d/.test(expression)
}

/** i18n key of the hint under the answer box. */
export function inputHintKey(input: InputType | null | undefined, negatives: boolean, skillKey?: string): string {
  // euro amounts (cycle 26): a decimal with 2 places, either separator
  if (input === 'decimal' && skillKey === 'money_change') return 'practice.hintMoney'
  switch (input) {
    case 'integer':
      return negatives ? 'practice.hintNegative' : 'practice.hintInteger'
    case 'decimal':
      return 'practice.hintDecimal'
    case 'fraction':
      // a fraction that may be negative or whole (cycle 28: world 14 logarithms, exponents, x)
      return negatives ? 'practice.hintFractionSigned' : 'practice.hintFraction'
    case 'ratio':
      return 'practice.hintRatio'
    case 'time':
      return 'practice.hintTime'
    case 'point':
      return 'practice.hintPoint'
    default:
      return 'practice.inputHint'
  }
}

/**
 * The example in the hint under the answer box: `3,5` / `3.5`; for euro amounts (cycle 26,
 * `money_change`) `3,50` / `3.50`.
 */
export function hintExample(input: InputType | null | undefined, decimal: string, skillKey?: string): string {
  return input === 'decimal' && skillKey === 'money_change' ? `3${decimal}50` : `3${decimal}5`
}

/** `inputmode` for the answer box when the on-screen keypad is not shown. */
export function inputMode(input: InputType | null | undefined, negatives: boolean): 'numeric' | 'decimal' | 'text' {
  // a time `h:mm` is digits and a colon: the numeric keypad (the on-screen keypad has the ":" key)
  if (input === 'time') return 'numeric'
  if (input === 'fraction' || input === 'ratio' || input === 'point' || negatives) return 'text'
  if (input === 'integer') return 'numeric'
  return 'decimal'
}

export interface AnswerEdit {
  value: string
  /** Caret position after the edit. */
  caret: number
}

/**
 * Apply a keypad key at the caret: insert `key` replacing the selection [start, end), or delete
 * the selection / the character before the caret for `back`. The result is sanitised without
 * moving the caret to the end.
 */
export function editAnswer(value: string, start: number | null, end: number | null, key: string): AnswerEdit {
  const len = value.length
  let s = Math.max(0, Math.min(start ?? len, len))
  let e = Math.max(s, Math.min(end ?? s, len))
  let raw: string
  let caret: number
  if (key === 'back') {
    if (s === e && s > 0) s -= 1
    raw = value.slice(0, s) + value.slice(e)
    caret = s
  } else {
    raw = value.slice(0, s) + key + value.slice(e)
    caret = s + key.length
  }
  return sanitizeWithCaret(raw, caret)
}

/** Sanitise a typed value keeping the caret after the same characters it followed. */
export function sanitizeWithCaret(raw: string, caret: number | null): AnswerEdit {
  const value = sanitizeAnswer(raw)
  const c = caret == null ? value.length : sanitizeAnswer(raw.slice(0, Math.max(0, caret))).length
  return { value, caret: Math.min(c, value.length) }
}
