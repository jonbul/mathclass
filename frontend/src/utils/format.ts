import type { Locale } from '@/api/types'

function safeDate(iso: string | null | undefined): Date | null {
  if (!iso) return null
  const d = new Date(iso)
  return Number.isNaN(d.getTime()) ? null : d
}

const INTL_TAG: Record<Locale, string> = { eu: 'eu-ES', es: 'es-ES', ca: 'ca-ES', gl: 'gl-ES', en: 'en-GB' }

export function intlLocale(l: Locale): string {
  return INTL_TAG[l] ?? 'en-GB'
}

/**
 * Does this browser ship Intl data for the locale? Without it, Intl silently formats in the
 * browser's default language (e.g. English month names on a Galician page), so callers fall
 * back to a locale-neutral numeric format instead.
 */
export function hasIntlLocale(l: Locale): boolean {
  try {
    return Intl.DateTimeFormat.supportedLocalesOf([intlLocale(l)]).length > 0
  } catch {
    return false
  }
}

/** All times are shown on a 24-hour clock (00–23) in every locale. */
const pad = (n: number) => String(n).padStart(2, '0')
const hhmm = (d: Date) => `${pad(d.getHours())}:${pad(d.getMinutes())}`
const hhmmss = (d: Date) => `${hhmm(d)}:${pad(d.getSeconds())}`
/** Basque CLDR data is incomplete in some browsers (e.g. "2026 M12 5"): use the standard numeric yyyy/mm/dd. */
const euDate = (d: Date) => `${d.getFullYear()}/${pad(d.getMonth() + 1)}/${pad(d.getDate())}`
/** Numeric fallback when Intl lacks the locale: yyyy/mm/dd for Basque, dd/mm/yyyy elsewhere (es, ca, gl, en-GB). */
const numericDate = (d: Date, l: Locale) =>
  l === 'eu' ? euDate(d) : `${pad(d.getDate())}/${pad(d.getMonth() + 1)}/${d.getFullYear()}`

export function formatDate(iso: string | null | undefined, locale: Locale): string {
  const d = safeDate(iso)
  if (!d) return '—'
  if (locale === 'eu' || !hasIntlLocale(locale)) return numericDate(d, locale)
  try {
    return d.toLocaleDateString(intlLocale(locale), { year: 'numeric', month: 'short', day: 'numeric' })
  } catch {
    return numericDate(d, locale)
  }
}

export function formatDateTime(iso: string | null | undefined, locale: Locale): string {
  const d = safeDate(iso)
  if (!d) return '—'
  if (locale === 'eu' || !hasIntlLocale(locale)) return `${numericDate(d, locale)} ${hhmm(d)}`
  try {
    return d.toLocaleString(intlLocale(locale), {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    })
  } catch {
    return `${numericDate(d, locale)} ${hhmm(d)}`
  }
}

export function formatTime(d: Date, locale: Locale): string {
  if (!hasIntlLocale(locale)) return hhmmss(d)
  try {
    return d.toLocaleTimeString(intlLocale(locale), {
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
      hourCycle: 'h23',
    })
  } catch {
    return hhmmss(d)
  }
}

export function formatPercent(ratio: number, locale: Locale): string {
  const value = Number.isFinite(ratio) ? ratio : 0
  const fallback = () => {
    const n = Math.round(value * 100)
    // es/ca/gl/eu typography separates the sign; English does not.
    return locale === 'en' ? `${n}%` : `${n} %`
  }
  if (!hasIntlLocale(locale)) return fallback()
  try {
    return new Intl.NumberFormat(intlLocale(locale), { style: 'percent', maximumFractionDigits: 0 }).format(value)
  } catch {
    return fallback()
  }
}

/** Decimal separator used in answers and the keypad: "3,5" for eu/es/ca/gl, "3.5" for en. */
export function decimalSeparator(locale: Locale): ',' | '.' {
  return locale === 'en' ? '.' : ','
}

/** Show a plain decimal number ("3.5" / "-0,25") with the locale separator; anything else is returned unchanged. */
export function localizeDecimal(value: string, locale: Locale): string {
  const m = /^([-−+]?\d+)[.,](\d+)$/.exec(value.trim())
  return m ? `${m[1]}${decimalSeparator(locale)}${m[2]}` : value
}
