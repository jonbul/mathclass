import { ref } from 'vue'

/**
 * Colour theme (cycle 9). `system` follows `prefers-color-scheme`.
 *
 * The very first paint is handled by `public/theme-init.js` (a tiny classic script loaded in <head>,
 * before the stylesheet: CSP `script-src 'self'` allows it, no inline script). It reads the same
 * localStorage key and sets `<html data-theme="light|dark">`. This module keeps that attribute,
 * the stored preference and the `theme-color` meta in sync once the app runs.
 */
export type ThemePref = 'system' | 'light' | 'dark'
export type ResolvedTheme = 'light' | 'dark'

export const THEME_PREFS: ThemePref[] = ['system', 'light', 'dark']
export const THEME_STORAGE_KEY = 'mc_theme'

/** Browser bar / Android status bar colour per resolved theme (= the header colour). */
export const THEME_COLORS: Record<ResolvedTheme, string> = { light: '#5b3df5', dark: '#2a1f78' }

export function isThemePref(v: unknown): v is ThemePref {
  return typeof v === 'string' && (THEME_PREFS as string[]).includes(v)
}

export function systemPrefersDark(): boolean {
  try {
    return typeof window !== 'undefined' && !!window.matchMedia?.('(prefers-color-scheme: dark)').matches
  } catch {
    return false
  }
}

export function resolveTheme(pref: ThemePref, systemDark: boolean): ResolvedTheme {
  if (pref === 'light' || pref === 'dark') return pref
  return systemDark ? 'dark' : 'light'
}

export function readStoredTheme(): ThemePref {
  try {
    const v = localStorage.getItem(THEME_STORAGE_KEY)
    return isThemePref(v) ? v : 'system'
  } catch {
    return 'system'
  }
}

/** The preference in use on this device (reactive, for the switchers). */
export const themePref = ref<ThemePref>(readStoredTheme())
/** What is actually shown. */
export const resolvedTheme = ref<ResolvedTheme>(resolveTheme(themePref.value, systemPrefersDark()))

/** Set `data-theme` on <html>, `color-scheme`-dependent bits and the theme-color metas. */
export function paintTheme(theme: ResolvedTheme, doc: Document = document) {
  const html = doc.documentElement
  html.dataset.theme = theme
  // One meta per scheme (media) for browsers without JS state; an explicit choice must win over
  // the media query, so both metas get the resolved colour.
  const metas = doc.querySelectorAll<HTMLMetaElement>('meta[name="theme-color"]')
  metas.forEach((m) => m.setAttribute('content', THEME_COLORS[theme]))
}

/** Apply a preference on this device: remember it and repaint (no server call). */
export function applyTheme(pref: ThemePref) {
  themePref.value = pref
  try {
    if (pref === 'system') localStorage.removeItem(THEME_STORAGE_KEY)
    else localStorage.setItem(THEME_STORAGE_KEY, pref)
  } catch {
    /* storage unavailable: the choice lasts for this page only */
  }
  resolvedTheme.value = resolveTheme(pref, systemPrefersDark())
  if (typeof document !== 'undefined') paintTheme(resolvedTheme.value)
}

let watching = false
/** Follow OS changes while the preference is `system`. Call once at startup. */
export function watchSystemTheme() {
  if (watching || typeof window === 'undefined' || !window.matchMedia) return
  watching = true
  const mq = window.matchMedia('(prefers-color-scheme: dark)')
  const onChange = () => {
    if (themePref.value === 'system') applyTheme('system')
  }
  if (typeof mq.addEventListener === 'function') mq.addEventListener('change', onChange)
  else if (typeof mq.addListener === 'function') mq.addListener(onChange)
}

/** Startup: re-read the stored preference and make sure the page shows it. */
export function initTheme() {
  applyTheme(readStoredTheme())
  watchSystemTheme()
}
