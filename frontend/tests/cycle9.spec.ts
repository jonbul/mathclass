/// <reference types="node" />
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { readFileSync, readdirSync } from 'node:fs'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { ApiError } from '@/api/client'
import {
  THEME_COLORS,
  THEME_STORAGE_KEY,
  applyTheme,
  initTheme,
  readStoredTheme,
  resolveTheme,
  resolvedTheme,
  themePref,
  type ThemePref,
} from '@/utils/theme'
import { MAP, MAP_SCENES, nodeX, nodeY, pathHeight, segmentAtY, segmentPoint, worldScene, worldTheme } from '@/utils/worlds'
import { DEEP_MOTIFS, MOTIFS, sceneLayout, slicePath } from '@/utils/scenery'
import { addFriendErrorKey, REQUEST_ACTION_OVERRIDES } from '@/utils/friends'
import { errorKey } from '@/utils/errors'
import ThemeSwitcher from '@/components/ThemeSwitcher.vue'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'
import LearnView from '@/views/LearnView.vue'
import FriendsView from '@/views/FriendsView.vue'
import ProfileView from '@/views/ProfileView.vue'
import AppHeader from '@/components/AppHeader.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { flush, routeFetch, user, type Route } from './helpers'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')

/** matchMedia mock: `dark` answers (prefers-color-scheme: dark); listeners can be fired. */
function mockMedia(dark: boolean) {
  const listeners: (() => void)[] = []
  const state = { dark }
  vi.stubGlobal(
    'matchMedia',
    vi.fn((q: string) => ({
      get matches() {
        return q.includes('prefers-color-scheme: dark') ? state.dark : false
      },
      media: q,
      onchange: null,
      addEventListener: (_: string, cb: () => void) => listeners.push(cb),
      removeEventListener: () => undefined,
      addListener: (cb: () => void) => listeners.push(cb),
      removeListener: () => undefined,
      dispatchEvent: () => false,
    })),
  )
  return {
    set(d: boolean) {
      state.dark = d
      listeners.forEach((cb) => cb())
    },
  }
}

function resetTheme() {
  localStorage.clear()
  delete document.documentElement.dataset.theme
  themePref.value = 'system'
  resolvedTheme.value = 'light'
}

beforeEach(() => {
  resetTheme()
  applyLocale('en')
  mockMedia(false)
})
afterEach(() => {
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
  document.head.innerHTML = ''
})

// ---------------------------------------------------------------- theme resolution
describe('theme resolution', () => {
  it('system follows prefers-color-scheme; light and dark are fixed', () => {
    expect(resolveTheme('system', false)).toBe('light')
    expect(resolveTheme('system', true)).toBe('dark')
    for (const sys of [false, true]) {
      expect(resolveTheme('light', sys)).toBe('light')
      expect(resolveTheme('dark', sys)).toBe('dark')
    }
  })

  it('reads the stored preference; anything else is system', () => {
    expect(readStoredTheme()).toBe('system')
    localStorage.setItem(THEME_STORAGE_KEY, 'dark')
    expect(readStoredTheme()).toBe('dark')
    localStorage.setItem(THEME_STORAGE_KEY, 'purple')
    expect(readStoredTheme()).toBe('system')
  })

  it('applyTheme stores the choice, sets <html data-theme> and the theme-color metas', () => {
    document.head.innerHTML =
      '<meta name="theme-color" media="(prefers-color-scheme: light)" content="x"><meta name="theme-color" media="(prefers-color-scheme: dark)" content="y">'
    applyTheme('dark')
    expect(localStorage.getItem(THEME_STORAGE_KEY)).toBe('dark')
    expect(document.documentElement.dataset.theme).toBe('dark')
    expect(themePref.value).toBe('dark')
    const metas = [...document.querySelectorAll('meta[name="theme-color"]')].map((m) => m.getAttribute('content'))
    expect(metas).toEqual([THEME_COLORS.dark, THEME_COLORS.dark])
    applyTheme('light')
    expect(document.documentElement.dataset.theme).toBe('light')
    expect(document.querySelector('meta[name="theme-color"]')?.getAttribute('content')).toBe(THEME_COLORS.light)
    // "system" is the default: nothing stored
    applyTheme('system')
    expect(localStorage.getItem(THEME_STORAGE_KEY)).toBeNull()
    expect(document.documentElement.dataset.theme).toBe('light')
  })

  it('system follows the OS live; a fixed choice ignores OS changes', () => {
    const media = mockMedia(false)
    initTheme()
    expect(document.documentElement.dataset.theme).toBe('light')
    media.set(true)
    expect(document.documentElement.dataset.theme).toBe('dark')
    applyTheme('light')
    media.set(false)
    media.set(true)
    expect(document.documentElement.dataset.theme).toBe('light')
  })

  it('keeps working when storage is unavailable', () => {
    const spy = vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
      throw new Error('denied')
    })
    expect(() => applyTheme('dark')).not.toThrow()
    expect(document.documentElement.dataset.theme).toBe('dark')
    spy.mockRestore()
  })
})

// ---------------------------------------------------------------- account sync
describe('theme on the account', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('the account value wins on login (over the device choice)', async () => {
    applyTheme('dark')
    const calls = routeFetch([{ method: 'POST', path: '/auth/login', body: { user: user({ theme: 'light' }) } }])
    await useAuthStore().login('ana', 'secret123')
    expect(themePref.value).toBe('light')
    expect(document.documentElement.dataset.theme).toBe('light')
    expect(localStorage.getItem(THEME_STORAGE_KEY)).toBe('light')
    expect(calls.some((c) => c.method === 'PATCH')).toBe(false)
  })

  it('also when the language was picked by hand before login', async () => {
    routeFetch([
      { method: 'POST', path: '/auth/login', body: { user: user({ theme: 'dark', locale: 'en' }) } },
      { method: 'PATCH', path: '/me', body: { user: user({ theme: 'dark', locale: 'es' }) } },
    ])
    const auth = useAuthStore()
    await auth.setLocale('es')
    await auth.login('ana', 'secret123')
    expect(themePref.value).toBe('dark')
  })

  it('restoring the session adopts the account theme; older APIs without it keep the device one', async () => {
    routeFetch([{ path: '/auth/me', body: { user: user({ theme: 'dark' }) } }])
    await useAuthStore().init()
    expect(document.documentElement.dataset.theme).toBe('dark')

    setActivePinia(createPinia())
    applyTheme('light')
    routeFetch([{ path: '/auth/me', body: { user: user() } }])
    await useAuthStore().init()
    expect(themePref.value).toBe('light')
  })

  it('changing the theme while logged in PATCHes /me {theme}', async () => {
    const calls = routeFetch([{ method: 'PATCH', path: '/me', body: { user: user({ theme: 'dark' }) } }])
    const auth = useAuthStore()
    auth.setUser(user({ theme: 'system' }) as never)
    await auth.setTheme('dark')
    expect(calls).toEqual([{ method: 'PATCH', path: '/me', body: { theme: 'dark' } }])
    expect(auth.user?.theme).toBe('dark')
    expect(document.documentElement.dataset.theme).toBe('dark')
    // same value again: no request
    await auth.setTheme('dark')
    expect(calls).toHaveLength(1)
  })

  it('logged out: only this device; a failing PATCH keeps the choice; no PATCH before the forced password change', async () => {
    let calls = routeFetch([])
    const auth = useAuthStore()
    await auth.setTheme('dark')
    expect(calls).toHaveLength(0)
    expect(localStorage.getItem(THEME_STORAGE_KEY)).toBe('dark')

    calls = routeFetch([{ method: 'PATCH', path: '/me', status: 500, body: { error: 'internal', message: 'x' } }])
    auth.setUser(user({ theme: 'dark' }) as never)
    await auth.setTheme('light')
    expect(calls).toHaveLength(1)
    expect(themePref.value).toBe('light')

    calls = routeFetch([])
    auth.setUser(user({ theme: 'light', must_change_password: true }) as never)
    await auth.setTheme('dark')
    expect(calls).toHaveLength(0)
    expect(themePref.value).toBe('dark')
  })

  it('a new account keeps the theme chosen on this device', async () => {
    applyTheme('dark')
    const calls = routeFetch([
      { method: 'POST', path: '/auth/register', body: { user: user({ theme: 'system' }) } },
      { method: 'PATCH', path: '/me', body: { user: user({ theme: 'dark' }) } },
    ])
    await useAuthStore().register('ana@example.com', 'ana', 'secret123', { group: '14plus', parent_consent: false })
    expect(calls.find((c) => c.method === 'PATCH')?.body).toEqual({ theme: 'dark' })
    expect(themePref.value).toBe('dark')
  })
})

// ---------------------------------------------------------------- switchers
function makeRouter() {
  const Dummy = defineComponent({ template: '<div />' })
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/learn', name: 'learn', component: LearnView },
      { path: '/profile', name: 'profile', component: ProfileView },
      { path: '/friends', name: 'friends', component: FriendsView },
      { path: '/practice/:skillId', name: 'practice', component: Dummy },
      { path: '/lesson/:skillId', name: 'lesson', component: Dummy },
      { path: '/:p(.*)*', component: Dummy },
    ],
  })
}
async function mountAt(path: string, routes: Route[], component: unknown, u: Record<string, unknown> | null = {}) {
  const calls = routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = makeRouter()
  router.push(path)
  await router.isReady()
  const auth = useAuthStore()
  if (u) auth.setUser(user(u) as never)
  const wrapper = mount(component as never, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, calls, auth }
}

describe('theme switcher', () => {
  it('header menu: System / Light / Dark as menuitemradio; picking one applies and saves it', async () => {
    const { wrapper, calls } = await mountAt(
      '/',
      [
        { method: 'PATCH', path: '/me', body: { user: user({ theme: 'dark' }) } },
        { path: '/badges', body: [] },
      ],
      AppHeader,
      { theme: 'system' },
    )
    const toggle = wrapper.find('[data-testid="theme-toggle"]')
    expect(toggle.attributes('aria-haspopup')).toBe('menu')
    expect(toggle.text()).toContain('Appearance: Same as device')
    await toggle.trigger('click')
    const items = wrapper.findAll('[role="menuitemradio"].theme-item')
    expect(items.map((i) => i.text())).toEqual(['Same as device', 'Light', 'Dark'])
    expect(items.map((i) => i.attributes('aria-checked'))).toEqual(['true', 'false', 'false'])
    await items[2].trigger('click')
    await flushPromises()
    expect(document.documentElement.dataset.theme).toBe('dark')
    expect(calls.find((c) => c.method === 'PATCH')).toEqual({ method: 'PATCH', path: '/me', body: { theme: 'dark' } })
    expect(wrapper.find('.theme-menu').exists()).toBe(false)
    expect(document.activeElement).toBe(toggle.element)
    expect(wrapper.html()).not.toContain('style=')
    wrapper.unmount()
  })

  it('header menu works with the keyboard and Escape closes it', async () => {
    const { wrapper } = await mountAt('/', [], ThemeSwitcher, null)
    const toggle = wrapper.find('.theme-toggle')
    await toggle.trigger('keydown', { key: 'ArrowDown' })
    await flush()
    expect(document.activeElement?.getAttribute('data-theme-pref')).toBe('system')
    await wrapper.find('.theme-menu').trigger('keydown', { key: 'ArrowDown' })
    expect(document.activeElement?.getAttribute('data-theme-pref')).toBe('light')
    await wrapper.find('.theme-menu').trigger('keydown', { key: 'Escape' })
    expect(wrapper.find('.theme-menu').exists()).toBe(false)
    wrapper.unmount()
  })

  it('profile shows an Appearance radio group in sync with the header', async () => {
    const { wrapper, calls } = await mountAt(
      '/profile',
      [
        { path: '/me/stats', body: { xp: 10, level: 1, streak_days: 0, stars_total: 0, skills_completed: 0, sessions_played: 0, accuracy: 0 } },
        { path: '/badges', body: [] },
        { method: 'PATCH', path: '/me', body: { user: user({ theme: 'light' }) } },
      ],
      defineComponent({ template: '<RouterView />' }),
    )
    const card = wrapper.find('[data-testid="appearance"]')
    expect(card.find('h2').text()).toBe('Appearance')
    const radios = card.findAll('input[type="radio"]')
    expect(radios).toHaveLength(3)
    expect((radios[0].element as HTMLInputElement).checked).toBe(true)
    await radios[1].setValue(true)
    await flushPromises()
    expect(themePref.value).toBe('light')
    expect(calls.find((c) => c.method === 'PATCH')?.body).toEqual({ theme: 'light' })
    expect(card.find('legend').text()).toBe('Appearance')
    // profile tiles use classes, not inline colours (only the progress bar width is set via CSSOM)
    expect(wrapper.findAll('[style]').filter((e) => !e.classes().includes('fill'))).toHaveLength(0)
    expect(wrapper.find('.tile-streak').classes()).toContain('tile')
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- no flash
describe('no flash of the wrong theme', () => {
  const indexHtml = read('../index.html')
  const script = read('../public/theme-init.js')
  const run = () => new Function(script)()

  it('index.html loads a classic external script in <head> before anything else paints', () => {
    const head = indexHtml.slice(indexHtml.indexOf('<head>'), indexHtml.indexOf('</head>'))
    const tag = head.match(/<script[^>]*src="\/theme-init\.js"[^>]*><\/script>/)
    expect(tag).not.toBeNull()
    // blocking: not a module, not deferred/async
    expect(tag![0]).not.toMatch(/type=|defer|async/)
    // before any stylesheet or module script
    const pos = head.indexOf(tag![0])
    for (const other of [head.indexOf('<link rel="stylesheet"'), head.indexOf('type="module"')]) {
      if (other >= 0) expect(pos).toBeLessThan(other)
    }
    // CSP: no inline script anywhere
    expect(indexHtml).not.toMatch(/<script>(?!<)/)
    expect(indexHtml).not.toMatch(/<script(?![^>]*\bsrc=)[^>]*>/)
    // one theme-color per scheme
    expect(indexHtml).toContain('<meta name="theme-color" media="(prefers-color-scheme: light)" content="#5b3df5" />')
    expect(indexHtml).toContain(`<meta name="theme-color" media="(prefers-color-scheme: dark)" content="${THEME_COLORS.dark}" />`)
    expect(indexHtml).toContain('<meta name="color-scheme" content="light dark" />')
  })

  it('the CSP allows it (same-origin script) and nginx serves it uncached like the HTML shell', () => {
    const headers = read('../security-headers.conf')
    expect(headers).toMatch(/script-src 'self'[;"]/)
    expect(read('../nginx.conf')).toMatch(/location \/ \{[^}]*no-cache/)
  })

  it.each([
    ['dark', false, 'dark'],
    ['dark', true, 'dark'],
    ['light', true, 'light'],
    [null, true, 'dark'],
    [null, false, 'light'],
    ['bogus', true, 'dark'],
  ] as const)('stored %s, OS dark %s → %s, same as resolveTheme()', (stored, osDark, expected) => {
    mockMedia(osDark)
    document.head.innerHTML = '<meta name="theme-color" content="x">'
    if (stored) localStorage.setItem(THEME_STORAGE_KEY, stored)
    run()
    expect(document.documentElement.getAttribute('data-theme')).toBe(expected)
    expect(document.querySelector('meta[name="theme-color"]')?.getAttribute('content')).toBe(THEME_COLORS[expected])
    const pref: ThemePref = stored === 'dark' || stored === 'light' ? stored : 'system'
    expect(resolveTheme(pref, osDark)).toBe(expected)
  })

  it('survives blocked storage and missing matchMedia', () => {
    vi.stubGlobal('matchMedia', undefined)
    const spy = vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
      throw new Error('denied')
    })
    expect(run).not.toThrow()
    expect(document.documentElement.getAttribute('data-theme')).toBe('light')
    spy.mockRestore()
  })

  it('dark rules in components are scoped correctly (Vue drops what follows :global(...))', () => {
    for (const dir of ['../src/components/', '../src/views/']) {
      for (const f of readdirSync(new URL(dir, import.meta.url)).filter((x) => x.endsWith('.vue'))) {
        const src = read(dir + f)
        // `:global(X) .y` compiles to `X` alone: `:global([data-theme=dark]) .a { display: none }` hid the whole page
        expect(src, f).not.toMatch(/:global\([^)]*\)\s*[.#\w[]/)
      }
    }
  })

  it('the offline page (Android) and the status bar follow a dark system theme', () => {
    expect(read('../capacitor-www/offline.css')).toMatch(/@media \(prefers-color-scheme: dark\)/)
    expect(read('../capacitor-www/offline.html')).toContain('media="(prefers-color-scheme: dark)"')
    expect(read('../android/app/src/main/res/values-night/colors.xml')).toContain('<color name="colorPrimaryDark">')
  })
})

// ---------------------------------------------------------------- themed world maps
const KEYS = ['numbers', 'addition_subtraction', 'multiplication_division', 'fractions_decimals', 'percent_ratio', 'integers_powers']

describe('map scene per world', () => {
  it('each of the six worlds is its own place; unknown worlds get the generic map', () => {
    expect(KEYS.map(worldScene)).toEqual(['meadow', 'river', 'orchard', 'bakery', 'market', 'mountain'])
    expect(worldScene('future_world')).toBe('generic')
    expect(worldScene('')).toBe('generic')
    expect(worldScene('constructor')).toBe('generic')
    expect(worldScene('toString')).toBe('generic')
    // colours keep their own fallback by position
    expect(worldTheme('future_world', 2).name).toBe('orange')
    expect(new Set(MAP_SCENES).size).toBe(19)
  })

  it('layout is deterministic, fills every step and stays inside the scene', () => {
    for (const scene of MAP_SCENES) {
      const a = sceneLayout(scene, 6)
      expect(sceneLayout(scene, 6)).toEqual(a)
      expect(a.width).toBe(MAP.SCENE_W)
      expect(a.height).toBe(pathHeight(6))
      expect(a.pads).toHaveLength(6)
      expect(a.decor.length).toBeGreaterThanOrEqual(scene === 'mountain' ? 14 : 24)
      for (const d of a.decor) {
        expect(d.x).toBeGreaterThanOrEqual(0)
        expect(d.x).toBeLessThanOrEqual(MAP.SCENE_W)
        expect(d.y).toBeGreaterThan(-60)
        expect(d.y).toBeLessThan(a.height + 60)
      }
      const allowed = new Set([...MOTIFS[scene], ...(scene === 'mountain' ? DEEP_MOTIFS : [])])
      for (const d of a.decor) expect(allowed.has(d.kind), `${scene}: ${d.kind}`).toBe(true)
      // a variety of motifs, not one stamp
      expect(new Set(a.decor.map((d) => d.kind)).size).toBeGreaterThanOrEqual(3)
    }
    expect(sceneLayout('meadow', 0).pads).toEqual([])
  })

  it('pads sit under the nodes (scene space = column + 150px)', () => {
    const { pads } = sceneLayout('meadow', 4)
    pads.forEach((p, i) => {
      expect(p.x).toBe(nodeX(i) + 150)
      expect(p.y).toBe(nodeY(i) + 34)
    })
  })

  it('river: a river between every two steps, each with a bridge exactly on the path', () => {
    const { rivers } = sceneLayout('river', 6)
    expect(rivers).toHaveLength(5)
    rivers.forEach((r, i) => {
      const p = segmentAtY(i, r.y)
      expect(Math.abs(p.y - r.y)).toBeLessThan(0.01)
      expect(r.bridge.x).toBe(Math.round(p.x + 150))
      // between the label of node i and node i+1
      expect(r.y).toBeGreaterThan(nodeY(i) + 95)
      expect(r.y + r.h).toBeLessThan(nodeY(i + 1) + 10)
    })
    expect(sceneLayout('meadow', 6).rivers).toEqual([])
  })

  it('bezier helpers: ends at the nodes, monotonic in y', () => {
    expect(segmentPoint(0, 0)).toMatchObject({ x: nodeX(0), y: nodeY(0) })
    expect(segmentPoint(0, 1)).toMatchObject({ x: nodeX(1), y: nodeY(1) })
    let last = -Infinity
    for (let t = 0; t <= 1; t += 0.05) {
      const y = segmentPoint(2, t).y
      expect(y).toBeGreaterThanOrEqual(last)
      last = y
    }
  })

  it('mountain: sea level splits mountains (above) from sea life (below)', () => {
    const L = sceneLayout('mountain', 6)
    expect(L.seaY).toBeGreaterThan(0)
    for (const d of L.decor) {
      expect(Math.abs(d.y - L.seaY!)).toBeGreaterThan(30)
      if (d.y > L.seaY!) expect(DEEP_MOTIFS).toContain(d.kind)
      else expect(MOTIFS.mountain).toContain(d.kind)
    }
    expect(sceneLayout('meadow', 6).seaY).toBeNull()
  })

  it('pizza slices are proper wedges', () => {
    expect(slicePath(0, 4, 10)).toBe('M 0 0 L 0.0 -10.0 A 10 10 0 0 1 10.0 0.0 Z')
  })

  it.each([...MAP_SCENES])('%s: scenery and banner are decorative SVG (aria-hidden), without inline styles', (scene) => {
    const s = mount(WorldScenery, { props: { scene, count: 6 } })
    const svg = s.find('svg')
    expect(svg.attributes('aria-hidden')).toBe('true')
    expect(svg.attributes('focusable')).toBe('false')
    expect(svg.classes()).toContain(`sc-${scene}`)
    expect(svg.findAll('g').length).toBeGreaterThan(10)
    expect(s.html()).not.toContain('style=')
    expect(s.findAll('a, button, [tabindex]')).toHaveLength(0)
    const b = mount(WorldBanner, { props: { scene } })
    expect(b.find('svg').attributes('aria-hidden')).toBe('true')
    expect(b.find('svg').classes()).toContain(`bn-${scene}`)
    expect(b.html()).not.toContain('style=')
    s.unmount()
    b.unmount()
  })

  it('stays light: a 6-step world draws under 600 SVG elements', () => {
    for (const scene of MAP_SCENES) {
      const s = mount(WorldScenery, { props: { scene, count: 6 } })
      expect(s.element.querySelectorAll('*').length, scene).toBeLessThan(600)
      s.unmount()
    }
  })

  it('motion is opt-in: animations only inside prefers-reduced-motion: no-preference', () => {
    const src = read('../src/components/WorldScenery.vue')
    const css = src.slice(src.indexOf('<style'))
    const media = css.indexOf('@media (prefers-reduced-motion: no-preference)')
    expect(media).toBeGreaterThan(0)
    const before = css.slice(0, media)
    expect(before).not.toMatch(/animation:/)
    // no heavy effects
    expect(src).not.toMatch(/<filter|filter:|feGaussianBlur|backdrop-filter/)
  })
})

const l10n = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
function curriculum(keys: string[]) {
  return {
    worlds: keys.map((key, wi) => ({
      id: wi + 1,
      key,
      order: wi + 1,
      title: l10n(`World ${key}`),
      description: l10n(''),
      unlocked: wi < 2,
      skills: [0, 1, 2, 3, 4].map((si) => ({
        id: wi * 10 + si + 1,
        key: `${key}_${si}`,
        order: si + 1,
        title: l10n(`S${si}`),
        description: l10n(''),
        unlocked: wi < 2 && si < 2,
        stars: si === 0 ? 3 : 0,
        best_score: 0,
        best_time_ms: si === 0 ? 61000 : null,
      })),
    })),
  }
}

describe('LearnView: illustrated maps', () => {
  it('renders each world with its scene, banner and scenery; all decorations are hidden from AT; no inline styles', async () => {
    const keys = [...KEYS, 'future_world']
    const { wrapper } = await mountAt('/learn', [{ path: '/curriculum', body: curriculum(keys) }], defineComponent({ template: '<RouterView />' }))
    const worlds = wrapper.findAll('section.world')
    expect(worlds).toHaveLength(7)
    const expected = ['meadow', 'river', 'orchard', 'bakery', 'market', 'mountain', 'generic']
    worlds.forEach((w, i) => {
      expect(w.attributes('data-scene')).toBe(expected[i])
      expect(w.classes()).toContain(`scene-${expected[i]}`)
      expect(w.find('[data-testid="world-banner"]').exists()).toBe(true)
      expect(w.find('[data-testid="scenery"]').exists()).toBe(true)
      // every drawing in a world is decorative
      for (const svg of w.findAll('svg')) expect(svg.attributes('aria-hidden'), expected[i]).toBe('true')
    })
    // node positions come from classes (CSP style-src 'self'), not inline styles
    expect(wrapper.html()).not.toContain('style=')
    const wraps = worlds[0].findAll('.node-wrap')
    expect(wraps.map((x) => x.classes().find((c) => c.startsWith('col-')))).toEqual(['col-0', 'col-1', 'col-2', 'col-3', 'col-0'])
    // labels and accessible names unchanged
    const first = worlds[0].find('a.node')
    expect(first.attributes('aria-label')).toContain('S0')
    expect(worlds[0].find('.node-label').attributes('aria-hidden')).toBe('true')
    // path svg keeps its size via attributes
    const path = worlds[0].find('.path-svg')
    expect(path.attributes('height')).toBe(String(pathHeight(5)))
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- cycle-8 leftovers
const friend = (username: string) => ({
  username,
  level: 3,
  xp: 450,
  weekly_xp: 80,
  streak_days: 2,
  stars_total: 17,
  badges_count: 5,
  last_active_date: '2026-12-05',
  since: '2026-11-01T10:00:00Z',
})
const friendsRoutes = (): Route[] => [
  { path: '/friends', body: [friend('zoe')] },
  {
    path: '/friends/requests',
    body: {
      incoming: [{ id: 12, username: 'Bob', level: 4, created_at: '2026-12-05T10:00:00Z' }],
      outgoing: [{ id: 13, username: 'cid', created_at: '2026-12-04T10:00:00Z' }],
    },
  },
]
const App = defineComponent({ template: '<RouterView />' })

describe('friends: cycle-8 leftovers', () => {
  it('too_many_pending (429) has its own message; rate_limited keeps "wait"', () => {
    expect(addFriendErrorKey(new ApiError('too_many_pending', 429))).toBe('errors.too_many_pending')
    expect(addFriendErrorKey(new ApiError('rate_limited', 429))).toBe('friends.tooMany')
    expect(errorKey(new ApiError('not_found', 404), REQUEST_ACTION_OVERRIDES)).toBe('friends.requestGone')
  })

  it('sending a 21st request says to cancel one', async () => {
    const { wrapper } = await mountAt(
      '/friends',
      [...friendsRoutes(), { method: 'POST', path: '/friends/requests', status: 429, body: { error: 'too_many_pending', message: 'x' } }],
      App,
    )
    await wrapper.find('#fr-username').setValue('somebody')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    expect(wrapper.find('#fr-add-error').text()).toBe('You already have 20 sent requests waiting. Cancel one to send another.')
    wrapper.unmount()
  })

  it.each([
    ['decline', 'POST', '/friends/requests/12/decline'],
    ['cancel', 'DELETE', '/friends/requests/13'],
    ['accept', 'POST', '/friends/requests/12/accept'],
  ])('a stale request (404 on %s) says it is no longer available', async (action, method, path) => {
    const { wrapper } = await mountAt('/friends', [...friendsRoutes(), { method, path, status: 404, body: { error: 'not_found', message: 'x' } }], App)
    await wrapper.find(`[data-action="${action}"]`).trigger('click')
    await flushPromises()
    expect(wrapper.find('.alert[role="alert"]').text()).toContain('This request is no longer available.')
    wrapper.unmount()
  })

  it('removing a friend that is already gone keeps the generic wording', async () => {
    const { wrapper } = await mountAt(
      '/friends',
      [...friendsRoutes(), { method: 'DELETE', path: '/friends/zoe', status: 404, body: { error: 'not_found', message: 'x' } }],
      App,
    )
    await wrapper.find('[data-action="remove"]').trigger('click')
    await flushPromises()
    await wrapper.find('dialog .btn-red').trigger('click')
    await flushPromises()
    const alert = wrapper.find('.alert[role="alert"]')
    expect(alert.text()).toContain('Not found.')
    expect(alert.text()).not.toContain('no longer available')
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- i18n
describe('cycle 9 strings', () => {
  it('exist in all five languages and are translated', () => {
    const all = [en, es, eu, ca, gl]
    for (const loc of all) {
      for (const v of [loc.theme.label, loc.theme.system, loc.theme.light, loc.theme.dark, loc.theme.hint, loc.profile.appearanceTitle, loc.errors.too_many_pending, loc.friends.requestGone]) {
        expect(v.trim()).not.toBe('')
      }
    }
    expect(new Set(all.map((l) => l.errors.too_many_pending)).size).toBe(5)
    expect(new Set(all.map((l) => l.friends.requestGone)).size).toBe(5)
    expect(new Set(all.map((l) => l.theme.system)).size).toBe(5)
    expect(new Set(all.map((l) => l.theme.dark)).size).toBe(5)
    expect(en.errors.too_many_pending).toBe('You already have 20 sent requests waiting. Cancel one to send another.')
    expect(en.friends.requestGone).toBe('This request is no longer available.')
    for (const loc of all) expect(loc.errors.too_many_pending).toContain('20')
  })
})
