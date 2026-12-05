import { createI18n } from 'vue-i18n'
import en, { type MessageSchema } from './locales/en'
import es from './locales/es'
import eu from './locales/eu'
import { LOCALES, type Locale } from '@/api/types'

const STORAGE_KEY = 'mc_locale'

export function isLocale(v: unknown): v is Locale {
  return typeof v === 'string' && (LOCALES as string[]).includes(v)
}

/** localStorage → browser languages → Basque by default. */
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
  messages: { en, es, eu },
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
