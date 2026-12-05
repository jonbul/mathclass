import type { Locale } from '@/api/types'

function safeDate(iso: string | null | undefined): Date | null {
  if (!iso) return null
  const d = new Date(iso)
  return Number.isNaN(d.getTime()) ? null : d
}

function intlLocale(l: Locale): string {
  return l === 'eu' ? 'eu-ES' : l === 'es' ? 'es-ES' : 'en-GB'
}

/** All times are shown on a 24-hour clock (00–23) in every locale. */
const pad = (n: number) => String(n).padStart(2, '0')
/** Basque CLDR data is incomplete in some browsers (e.g. "2026 M12 5"): use the standard numeric yyyy/mm/dd. */
const euDate = (d: Date) => `${d.getFullYear()}/${pad(d.getMonth() + 1)}/${pad(d.getDate())}`
const euTime = (d: Date) => `${pad(d.getHours())}:${pad(d.getMinutes())}`

export function formatDate(iso: string | null | undefined, locale: Locale): string {
  const d = safeDate(iso)
  if (!d) return '—'
  if (locale === 'eu') return euDate(d)
  try {
    return d.toLocaleDateString(intlLocale(locale), { year: 'numeric', month: 'short', day: 'numeric' })
  } catch {
    return d.toISOString().slice(0, 10)
  }
}

export function formatDateTime(iso: string | null | undefined, locale: Locale): string {
  const d = safeDate(iso)
  if (!d) return '—'
  if (locale === 'eu') return `${euDate(d)} ${euTime(d)}`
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
    return d.toISOString().replace('T', ' ').slice(0, 16)
  }
}

export function formatTime(d: Date, locale: Locale): string {
  try {
    return d.toLocaleTimeString(intlLocale(locale), {
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
      hourCycle: 'h23',
    })
  } catch {
    return d.toISOString().slice(11, 19)
  }
}

export function formatPercent(ratio: number, locale: Locale): string {
  try {
    return new Intl.NumberFormat(intlLocale(locale), { style: 'percent', maximumFractionDigits: 0 }).format(
      Number.isFinite(ratio) ? ratio : 0,
    )
  } catch {
    return `${Math.round((ratio || 0) * 100)}%`
  }
}

/** Decimal separator used in answers and the keypad: "3,5" for eu/es, "3.5" for en. */
export function decimalSeparator(locale: Locale): ',' | '.' {
  return locale === 'en' ? '.' : ','
}

/** Show a plain decimal number ("3.5" / "-0,25") with the locale separator; anything else is returned unchanged. */
export function localizeDecimal(value: string, locale: Locale): string {
  const m = /^([-\u2212+]?\d+)[.,](\d+)$/.exec(value.trim())
  return m ? `${m[1]}${decimalSeparator(locale)}${m[2]}` : value
}
