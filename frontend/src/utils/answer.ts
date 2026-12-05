/** Characters allowed in a numeric answer: digits, sign, decimal separators, fraction bar, spaces. */
export const ANSWER_CHARS = /^[0-9\-.,/ ]*$/

export function sanitizeAnswer(raw: string): string {
  return raw.replace(/[^0-9\-.,/ ]/g, '').slice(0, 24)
}

/** Light client-side check so we don't send obviously empty answers. Real validation is server-side. */
export function isSubmittable(raw: string): boolean {
  return /[0-9]/.test(raw.trim())
}
