/**
 * Cycle 42 — only the language in use is downloaded: loading, switching (last pick wins, a failed
 * download keeps the current language and tells the player), the start of the app, login, and the
 * build files (no texts in the main file, every language precached for offline use).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { readFileSync } from 'node:fs'
import LangToast from '@/components/LangToast.vue'
import { precacheAssets } from '../pwa/vite-plugin'
import { routeFetch, user } from './helpers'

type I18n = typeof import('@/i18n')
type Loaders = NonNullable<Parameters<I18n['loadLocale']>[1]>

/** A fresh i18n module (nothing loaded yet) with the language stored on the device. */
async function fresh(stored = 'eu'): Promise<I18n> {
  vi.resetModules()
  localStorage.setItem('mc_locale', stored)
  return import('@/i18n')
}
/** Loaders under test control: `fail` never arrive; `hold` arrive when released. */
function loaders(o: { fail?: string[]; hold?: string[] } = {}) {
  const asked: string[] = []
  const release: Record<string, () => void> = {}
  const one = (l: string) => async () => {
    asked.push(l)
    if (o.hold?.includes(l)) await new Promise<void>((r) => (release[l] = r))
    if (o.fail?.includes(l)) throw new TypeError('Failed to fetch dynamically imported module')
    return { default: { app: { name: `app-${l}` } } }
  }
  const map = Object.fromEntries(['eu', 'es', 'ca', 'gl', 'en'].map((l) => [l, one(l)])) as unknown as Loaders
  return { map, asked, release }
}
const name = (m: I18n) => m.i18n.global.t('app.name')

beforeEach(() => localStorage.clear())
afterEach(() => {
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

describe('loading the start language', () => {
  it('downloads the stored language only, not the English fallback', async () => {
    const m = await fresh('gl')
    const { map, asked } = loaders()
    await m.loadStartLocale(map)
    expect(asked).toEqual(['gl'])
    expect(m.currentLocale()).toBe('gl')
    expect(name(m)).toBe('app-gl')
  })

  it('uses another language it can get when the stored one fails, and keeps the saved choice', async () => {
    const m = await fresh('gl')
    await m.loadStartLocale(loaders({ fail: ['gl', 'eu'] }).map)
    expect(m.currentLocale()).toBe('es')
    expect(name(m)).toBe('app-es')
    expect(localStorage.getItem('mc_locale')).toBe('gl')
  })

  it('rejects when no language can be loaded', async () => {
    const m = await fresh()
    await expect(m.loadStartLocale(loaders({ fail: ['eu', 'es', 'ca', 'gl', 'en'] }).map)).rejects.toThrow()
  })

  it("does not undo an account language applied while it was loading", async () => {
    const m = await fresh('eu')
    const { map, release } = loaders({ hold: ['eu'] })
    const start = m.loadStartLocale(map)
    await m.switchLocale('ca', map)
    release.eu()
    await start
    expect(m.currentLocale()).toBe('ca')
  })
})

describe('switching language', () => {
  it('shows the new language only once its texts are here', async () => {
    const m = await fresh('eu')
    const { map, release, asked } = loaders({ hold: ['es'] })
    await m.loadStartLocale(map)
    const done = m.switchLocale('es', map)
    await flushPromises()
    expect(m.isLoadingLocale()).toBe(true)
    expect(name(m)).toBe('app-eu')
    release.es()
    expect(await done).toBe(true)
    expect(name(m)).toBe('app-es')
    expect(m.isLoadingLocale()).toBe(false)
    expect(document.documentElement.lang).toBe('es')
    expect(localStorage.getItem('mc_locale')).toBe('es')
    await m.switchLocale('eu', map)
    expect(asked).toEqual(['eu', 'es']) // each file once
  })

  it('a failed download keeps the current language and says so; a later switch clears it', async () => {
    const m = await fresh('eu')
    await m.loadStartLocale(loaders().map)
    expect(await m.switchLocale('en', loaders({ fail: ['en'] }).map)).toBe(false)
    expect(m.currentLocale()).toBe('eu')
    expect(localStorage.getItem('mc_locale')).toBe('eu')
    expect(m.localeFailed.value).toBe(true)
    expect(await m.switchLocale('en', loaders().map)).toBe(true)
    expect(m.localeFailed.value).toBe(false)
  })

  it('two quick picks: the last one wins whatever arrives first', async () => {
    const m = await fresh('eu')
    const { map, release } = loaders({ hold: ['ca'] })
    await m.loadStartLocale(map)
    const slow = m.switchLocale('ca', map)
    await flushPromises()
    await m.switchLocale('gl', map)
    release.ca()
    expect(await slow).toBe(false)
    expect(m.currentLocale()).toBe('gl')
    expect(m.localeFailed.value).toBe(false)
  })
})

describe('the account language', () => {
  it('login: the account language is loaded before the user is signed in', async () => {
    const m = await fresh('eu')
    await m.loadLocale('eu')
    const { useAuthStore } = await import('@/stores/auth')
    const pinia = await import('pinia')
    pinia.setActivePinia(pinia.createPinia())
    routeFetch([{ method: 'POST', path: '/auth/login', body: { user: user({ locale: 'en' }) } }])
    expect(m.isLocaleLoaded('en')).toBe(false)
    await useAuthStore().login('ana', 'secret123')
    expect(m.isLocaleLoaded('en')).toBe(true)
    expect(m.currentLocale()).toBe('en')
    expect(m.i18n.global.t('lang.label')).toBe('Language')
  })
})

describe('LangToast', () => {
  it('tells the player in the current language and can be closed', async () => {
    const { applyLocale, i18n, localeFailed } = await import('@/i18n')
    const { LOCALES } = await import('@/api/types')
    const { loadLocale } = await import('@/i18n')
    await Promise.all(LOCALES.map((l) => loadLocale(l)))
    applyLocale('es')
    setActivePinia(createPinia())
    const w = mount((await import('@/components/LangToast.vue')).default as typeof LangToast, { global: { plugins: [i18n] } })
    expect(w.find('[data-testid="lang-toast"]').exists()).toBe(false)
    localeFailed.value = true
    await flushPromises()
    expect(w.get('[role="status"]').text()).toContain('No se ha podido descargar el idioma')
    await w.get('[data-testid="lang-toast-close"]').trigger('click')
    expect(localeFailed.value).toBe(false)
    expect(w.find('[data-testid="lang-toast"]').exists()).toBe(false)
  })

  it('stays under the header, so it never covers the open language menu', () => {
    const z = (p: string, sel: string) => {
      const css = readFileSync(new URL(p, import.meta.url), 'utf8')
      return Number(new RegExp(`\\${sel} \\{[^}]*z-index: (\\d+)`).exec(css)?.[1])
    }
    const header = z('../src/components/AppHeader.vue', '.header')
    expect(header).toBeGreaterThan(0)
    expect(z('../src/components/LangToast.vue', '.lang-wrap')).toBeLessThan(header)
  })
})

describe('build and offline', () => {
  const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
  it('no source file imports a language statically', () => {
    const files = import.meta.glob('../src/**/*.{ts,vue}', { query: '?raw', import: 'default', eager: true }) as Record<string, string>
    expect(Object.keys(files).length).toBeGreaterThan(100)
    const bad = Object.entries(files).filter(([f, s]) => !f.includes('/i18n/locales/') && /^import (?!type).*i18n\/locales|^import (?!type).*from '\.\/locales/m.test(s))
    expect(bad.map(([f]) => f)).toEqual([])
  })
  it('every language file is precached with the build, so each works offline', () => {
    const files = ['assets/eu-1.js', 'assets/es-1.js', 'assets/ca-1.js', 'assets/gl-1.js', 'assets/en-1.js']
    expect(precacheAssets(files)).toHaveLength(5)
  })
  it('a language that fails to load does not reload the page', () => {
    expect(read('../src/pwa/recovery.ts')).toMatch(/if \(isLoadingLocale\(\)\) return/)
  })
})
