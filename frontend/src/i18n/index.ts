import { createI18n } from 'vue-i18n'
import en, { type MessageSchema } from './locales/en'
import es from './locales/es'
import eu from './locales/eu'
import ca from './locales/ca'
import gl from './locales/gl'
import { LOCALES, type Locale } from '@/api/types'

const STORAGE_KEY = 'mc_locale'
/** Set when the visitor picks a language by hand while logged out; that choice wins over the account's on login. */
const EXPLICIT_KEY = 'mc_locale_explicit'

export function isLocale(v: unknown): v is Locale {
  return typeof v === 'string' && (LOCALES as string[]).includes(v)
}

/** localStorage → browser languages (base tag: `ca-ES-valencia` → ca, `gl-ES` → gl) → Basque by default. */
export function detectLocale(): Locale {
  try {
    const stored = localStorage.getItem(STORAGE_KEY)
    if (isLocale(stored)) return stored
  } catch {
    /* storage unavailable */
  }
  const langs = typeof navigator !== 'undefined' ? navigator.languages ?? [navigator.language] : []
  for (const l of langs) {
    const base = (l || '').toLowerCase().split('-')[0]
    if (isLocale(base)) return base
  }
  return 'eu'
}

export const i18n = createI18n<[MessageSchema], Locale, false>({
  legacy: false,
  locale: detectLocale(),
  fallbackLocale: 'en',
  messages: { en, es, eu, ca, gl },
  missingWarn: false,
  fallbackWarn: false,
})

export function currentLocale(): Locale {
  return i18n.global.locale.value as Locale
}

/** Apply a locale to the UI (no server call). */
export function applyLocale(l: Locale) {
  i18n.global.locale.value = l
  try {
    localStorage.setItem(STORAGE_KEY, l)
  } catch {
    /* ignore */
  }
  if (typeof document !== 'undefined') document.documentElement.lang = l
}

/** Remember that the language was chosen by hand on this device before logging in. */
export function markExplicitLocale() {
  try {
    localStorage.setItem(EXPLICIT_KEY, '1')
  } catch {
    /* ignore */
  }
}

export function hasExplicitLocale(): boolean {
  try {
    return localStorage.getItem(EXPLICIT_KEY) === '1'
  } catch {
    return false
  }
}

export function clearExplicitLocale() {
  try {
    localStorage.removeItem(EXPLICIT_KEY)
  } catch {
    /* ignore */
  }
}
