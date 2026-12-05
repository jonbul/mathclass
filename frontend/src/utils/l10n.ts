import type { L10n, Locale } from '@/api/types'

/** Pick the string for `locale` from a localized API object, falling back to en, then anything. */
export function pickL10n(value: Partial<L10n> | null | undefined, locale: Locale): string {
  if (!value) return ''
  return value[locale] || value.en || value.es || value.eu || ''
}
