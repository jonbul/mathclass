import type { L10n, Locale } from '@/api/types'

/** Pick the string for `locale` from a localized API object, falling back to es, then en, then anything. */
export function pickL10n(value: Partial<L10n> | null | undefined, locale: Locale): string {
  if (!value) return ''
  return value[locale] || value.es || value.en || value.eu || value.ca || value.gl || ''
}
