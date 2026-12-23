import { ref, shallowReactive } from 'vue'
import { createI18n } from 'vue-i18n'
import type { MessageSchema } from './locales/en'
import { LOCALES, type Locale } from '@/api/types'

/**
 * Languages (cycle 42): each one is its own build file, so a visit downloads only the language in
 * use. main.ts waits for it before mounting (no flash of keys); the others load when picked
 * (`switchLocale`) or when a printable sheet needs one (`loadLocale`). English is not loaded as a
 * fallback: every language has every key (tests/i18n.spec.ts). The service worker precaches all of
 * them with the other build files, so they also work offline (cycle 41).
 */
const LOADERS: Record<Locale, () => Promise<{ default: MessageSchema }>> = {
  eu: () => import('./locales/eu'),
  es: () => import('./locales/es'),
  ca: () => import('./locales/ca'),
  gl: () => import('./locales/gl'),
  en: () => import('./locales/en'),
}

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
  messages: {} as Record<Locale, MessageSchema>,
  missingWarn: false,
  fallbackWarn: false,
})

export function currentLocale(): Locale {
  return i18n.global.locale.value as Locale
}

const loaded = shallowReactive(new Set<Locale>())
/** Its texts are here: `applyLocale` may show it. Reactive. */
export const isLocaleLoaded = (l: Locale) => loaded.has(l)

let loading = 0
/** A language file is on its way: its failure is handled here, not by the reload of pwa/recovery.ts. */
export const isLoadingLocale = () => loading > 0

/**
 * Chrome and Firefox remember a failed `import()` until the page is reloaded: the same address fails
 * again without asking the server. A new #fragment is a new module address for the same file, so
 * picking the language again really tries again. They name the file in the error; Safari does not, but
 * it asks again by itself.
 */
const failedFile = new Map<Locale, { url: string; tries: number }>()
function noteFailure(l: Locale, e: unknown) {
  const url = /https?:\/\/[^\s#]+/.exec(e instanceof Error ? e.message : '')?.[0]
  if (url?.startsWith(`${location.origin}/`)) failedFile.set(l, { url, tries: (failedFile.get(l)?.tries ?? 0) + 1 })
}
function fetchTexts(l: Locale, loaders: typeof LOADERS): Promise<{ default: MessageSchema }> {
  const failed = failedFile.get(l)
  return failed ? import(/* @vite-ignore */ `${failed.url}#${failed.tries}`) : loaders[l]()
}

/** Download a language's texts (once). Rejects when the file cannot be loaded. */
export async function loadLocale(l: Locale, loaders = LOADERS): Promise<void> {
  if (loaded.has(l)) return
  loading++
  try {
    const m = await fetchTexts(l, loaders)
    i18n.global.setLocaleMessage(l, m.default)
    loaded.add(l)
  } catch (e) {
    noteFailure(l, e)
    throw e
  } finally {
    loading--
  }
}

/** The last language asked for could not be downloaded: LangToast.vue tells the player. */
export const localeFailed = ref(false)

/** Only the last language asked for wins, whatever order the downloads end in. */
let wanted = 0

/** Apply a loaded locale to the UI (no server call). */
export function applyLocale(l: Locale) {
  wanted++
  localeFailed.value = false
  i18n.global.locale.value = l
  try {
    localStorage.setItem(STORAGE_KEY, l)
  } catch {
    /* ignore */
  }
  if (typeof document !== 'undefined') document.documentElement.lang = l
}

/**
 * Load a language and apply it. False when it was not applied: the download failed (the current
 * language stays and the player is told) or another one was picked meanwhile.
 */
export async function switchLocale(l: Locale, loaders = LOADERS): Promise<boolean> {
  const mine = ++wanted
  localeFailed.value = false
  try {
    await loadLocale(l, loaders)
  } catch {
    if (mine === wanted) localeFailed.value = true
    return false
  }
  if (mine !== wanted) return false
  applyLocale(l)
  return true
}

/**
 * Before mounting: the texts of the detected language. If that file cannot be loaded, any language
 * that can (e.g. one the service worker kept) beats a page of keys; the saved choice is not
 * changed. Rejects when there is none.
 */
export async function loadStartLocale(loaders = LOADERS): Promise<void> {
  const first = currentLocale()
  for (const l of [first, ...LOCALES.filter((x) => x !== first)]) {
    try {
      await loadLocale(l, loaders)
    } catch {
      continue
    }
    // an account's language may have been applied meanwhile (session restore)
    if (!loaded.has(currentLocale())) i18n.global.locale.value = l
    return
  }
  throw new Error('no language could be loaded')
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
