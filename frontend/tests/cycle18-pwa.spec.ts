/**
 * Cycle 18: installable web app (PWA) — manifest, service worker (evaluated from the shipped
 * source), kill switch, offline page, update toast, install button rules, nginx headers, privacy.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { applyLocale, i18n } from '@/i18n'
import {
  _resetSwState,
  applyUpdate,
  dismissUpdate,
  initServiceWorker,
  swAction,
  unregisterAll,
  updateReady,
  watchRegistration,
  UPDATE_CHECK_MS,
  SW_URL,
} from '@/pwa/register'
import { currentInstallMode, installed, installEvent, installMode, isIosSafari, isStandalone, listenForInstall, promptInstall } from '@/pwa/install'
import UpdateToast from '@/components/UpdateToast.vue'
import InstallAppCard from '@/components/InstallAppCard.vue'
import PrivacyView from '@/views/PrivacyView.vue'
import { MESSAGES as WEB_MESSAGES, pickLang, pickTheme, render } from '../pwa/offline.js'
import { MESSAGES as APP_MESSAGES } from '../capacitor-www/offline.js'
import { BUILD_MARKER, STATIC_FILES as PLUGIN_STATIC, buildVersion, precacheAssets, renderSw } from '../pwa/vite-plugin'
import offlineHtml from '../pwa/offline.html?raw'
import nginxConf from '../nginx.conf?raw'
import headersConf from '../security-headers.conf?raw'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { mockMatchMedia } from './helpers'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const readBin = (p: string) => readFileSync(new URL(p, import.meta.url))
const LOCALES = { en, es, eu, ca, gl }
const ORIGIN = 'https://mc.test'

// ---------------------------------------------------------------- service worker harness
type Req = { url: string; method: string; mode?: string }
type SwApi = {
  strategyFor: (r: Req, origin: string) => string
  cachesToDelete: (keys: string[], current: string) => string[]
  isCacheable: (r: unknown) => boolean
  precacheList: (b: { version: string; assets: string[] }) => string[]
  networkFirstNavigation: (r: unknown, f: (r: unknown) => Promise<Response>, m: (r: unknown) => Promise<Response | undefined>) => Promise<Response>
  cacheFirst: (r: unknown, f: (r: unknown) => Promise<Response>, m: (r: unknown) => Promise<Response | undefined>, p: (r: unknown, res: Response) => void) => Promise<Response>
  networkFirst: (r: unknown, f: (r: unknown) => Promise<Response>, m: (r: unknown) => Promise<Response | undefined>) => Promise<Response>
  CACHE_NAME: string
  STATIC_FILES: string[]
  OFFLINE_URL: string
  BUILD: { version: string; assets: string[] }
}

class FakeScope {
  listeners: Record<string, ((e: unknown) => void)[]> = {}
  location = { origin: ORIGIN }
  skipWaiting = vi.fn(() => Promise.resolve())
  clients = { claim: vi.fn(() => Promise.resolve()), matchAll: vi.fn(() => Promise.resolve([])) }
  registration = { unregister: vi.fn(() => Promise.resolve(true)) }
  addEventListener(t: string, f: (e: unknown) => void) {
    ;(this.listeners[t] ||= []).push(f)
  }
  /** Fire an extendable event; resolves once every waitUntil promise has settled. */
  async fire(t: string, e: Record<string, unknown> = {}) {
    const waits: Promise<unknown>[] = []
    const ev = { waitUntil: (p: Promise<unknown>) => waits.push(p), ...e }
    for (const f of this.listeners[t] || []) f(ev)
    await Promise.all(waits)
    return ev
  }
}

const key = (r: unknown) => new URL(typeof r === 'string' ? r : (r as { url: string }).url, ORIGIN).pathname

class FakeCache {
  store = new Map<string, Response>()
  added: string[] = []
  async addAll(reqs: { url: string }[]) {
    for (const r of reqs) {
      this.added.push(key(r))
      this.store.set(key(r), new Response('x'))
    }
  }
  async match(r: unknown) {
    return this.store.get(key(r))
  }
  async put(r: unknown, res: Response) {
    this.store.set(key(r), res)
  }
}

function fakeCaches(initial: string[] = []) {
  const map = new Map<string, FakeCache>(initial.map((k) => [k, new FakeCache()]))
  return {
    map,
    open: vi.fn(async (k: string) => {
      if (!map.has(k)) map.set(k, new FakeCache())
      return map.get(k)!
    }),
    keys: vi.fn(async () => [...map.keys()]),
    delete: vi.fn(async (k: string) => map.delete(k)),
  }
}

const FakeRequest = function (this: { url: string; init: unknown }, u: string, init: unknown) {
  this.url = ORIGIN + u
  this.init = init
} as unknown as typeof Request

function loadSw(src = read('../pwa/sw.js'), env: { self?: FakeScope; caches?: unknown; fetch?: unknown } = {}): SwApi {
  const names = 'strategyFor, cachesToDelete, isCacheable, precacheList, networkFirstNavigation, cacheFirst, networkFirst, CACHE_NAME, STATIC_FILES, OFFLINE_URL, BUILD'
  const fn = new Function('self', 'ServiceWorkerGlobalScope', 'caches', 'fetch', 'Request', `${src}\n;return { ${names} }`)
  return fn(env.self ?? {}, FakeScope, env.caches, env.fetch ?? (() => Promise.reject(new Error('no fetch'))), FakeRequest)
}

function loadKill(env: { self: FakeScope; caches: unknown }) {
  new Function('self', 'caches', read('../pwa/sw-kill.js'))(env.self, env.caches)
}

const req = (path: string, over: Partial<Req> = {}): Req => ({ url: ORIGIN + path, method: 'GET', mode: 'cors', ...over })

// ---------------------------------------------------------------- manifest + icons
describe('web app manifest', () => {
  const m = JSON.parse(read('../public/manifest.webmanifest'))
  const pngSize = (p: string) => {
    const b = readBin(`../public${p}`)
    expect(b.subarray(1, 4).toString()).toBe('PNG')
    return `${b.readUInt32BE(16)}x${b.readUInt32BE(20)}`
  }

  it('has the required fields', () => {
    expect(m.name).toBe('MathClass')
    expect(m.short_name).toBe('MathClass')
    expect(m.start_url).toBe('/learn')
    expect(m.scope).toBe('/')
    expect(m.display).toBe('standalone')
    expect(m.theme_color).toBe('#5b3df5')
    expect(m.background_color).toMatch(/^#[0-9a-f]{6}$/i)
    // dark colours for browsers that understand them (same as the dark header / theme-init.js)
    expect(m.user_preferences.color_scheme_dark.theme_color).toBe('#2a1f78')
  })

  it('lists 192 and 512 icons, plain and maskable, that exist with the declared size', () => {
    const icons = m.icons as { src: string; sizes: string; type: string; purpose: string }[]
    for (const purpose of ['any', 'maskable'])
      for (const size of ['192x192', '512x512']) {
        const icon = icons.find((i) => i.purpose === purpose && i.sizes === size)
        expect(icon, `${purpose} ${size}`).toBeTruthy()
        expect(icon!.type).toBe('image/png')
        expect(icon!.src.startsWith('/icons/')).toBe(true)
        expect(pngSize(icon!.src)).toBe(size)
      }
    expect(pngSize('/icons/apple-touch-icon.png')).toBe('180x180')
  })

  it('icons are rendered from the original Android artwork', () => {
    const script = read('../scripts/pwa-icons.mjs')
    expect(script).toContain("android-assets/icon.svg")
    expect(script).not.toMatch(/https?:\/\//)
  })

  it('index.html links the manifest and the apple touch icon (same origin)', () => {
    const html = read('../index.html')
    expect(html).toContain('<link rel="manifest" href="/manifest.webmanifest" />')
    expect(html).toContain('<link rel="apple-touch-icon" href="/icons/apple-touch-icon.png" />')
    expect(html).not.toMatch(/(src|href)="https?:/)
  })
})

// ---------------------------------------------------------------- service worker: pure logic
describe('service worker: which requests it handles', () => {
  const sw = loadSw()

  it('never touches /api (any method, any mode, with or without query)', () => {
    for (const p of ['/api', '/api/', '/api/me', '/api/stats?x=1', '/api/me/export'])
      for (const mode of ['cors', 'navigate', 'no-cors', 'same-origin'])
        for (const method of ['GET', 'POST', 'DELETE']) expect(sw.strategyFor(req(p, { mode, method }), ORIGIN), `${method} ${p} ${mode}`).toBe('none')
  })

  it('ignores non-GET, other origins, the worker itself and the manifest', () => {
    expect(sw.strategyFor(req('/assets/a.js', { method: 'POST' }), ORIGIN)).toBe('none')
    expect(sw.strategyFor({ url: 'https://github.com/x.apk', method: 'GET', mode: 'navigate' }, ORIGIN)).toBe('none')
    expect(sw.strategyFor({ url: 'https://evil.test/assets/a.js', method: 'GET' }, ORIGIN)).toBe('none')
    for (const p of ['/sw.js', '/sw-kill.js', '/manifest.webmanifest']) expect(sw.strategyFor(req(p), ORIGIN)).toBe('none')
    expect(sw.strategyFor({ url: 'not a url', method: 'GET' }, ORIGIN)).toBe('none')
  })

  it('navigations are network first (not /api look-alikes excluded by mistake)', () => {
    for (const p of ['/', '/learn', '/practice/3', '/privacy?x=1', '/apiary']) expect(sw.strategyFor(req(p, { mode: 'navigate' }), ORIGIN)).toBe('navigate')
  })

  it('hashed assets are cache first, other precached files network first, the rest untouched', () => {
    expect(sw.strategyFor(req('/assets/index-abc.js'), ORIGIN)).toBe('cache-first')
    expect(sw.strategyFor(req('/assets/index-abc.css'), ORIGIN)).toBe('cache-first')
    for (const p of ['/offline.html', '/offline.css', '/offline.js', '/theme-init.js', '/favicon.svg', '/icons/icon-192.png'])
      expect(sw.strategyFor(req(p), ORIGIN)).toBe('network-first')
    expect(sw.strategyFor(req('/icons/icon-512.png'), ORIGIN)).toBe('none')
    expect(sw.strategyFor(req('/assets/a.js?v=2'), ORIGIN)).toBe('none')
  })

  it('precaches the static files plus the build assets, once each', () => {
    const list = sw.precacheList({ version: 'v', assets: ['/assets/a.js', '/assets/b.css', '/assets/a.js'] })
    expect(list).toEqual([...sw.STATIC_FILES, '/assets/a.js', '/assets/b.css'])
    expect(list).toContain('/index.html')
    expect(list).toContain(sw.OFFLINE_URL)
    expect(list.some((u) => u.startsWith('/api'))).toBe(false)
  })

  it('keeps the plugin and the worker in agreement on the static files', () => {
    expect(sw.STATIC_FILES).toEqual(PLUGIN_STATIC)
  })

  it('cleans up only our caches of other versions', () => {
    expect(sw.CACHE_NAME).toBe('mathclass-dev')
    expect(sw.cachesToDelete(['mathclass-old1', 'mathclass-dev', 'mathclass-old2', 'other-app', 'workbox-precache'], 'mathclass-dev')).toEqual([
      'mathclass-old1',
      'mathclass-old2',
    ])
    expect(sw.cachesToDelete(['mathclass-dev'], 'mathclass-dev')).toEqual([])
  })

  it('caches only complete same-origin 200 responses', () => {
    expect(sw.isCacheable({ status: 200, type: 'basic' })).toBe(true)
    expect(sw.isCacheable({ status: 206, type: 'basic' })).toBe(false)
    expect(sw.isCacheable({ status: 404, type: 'basic' })).toBe(false)
    expect(sw.isCacheable({ status: 0, type: 'opaque' })).toBe(false)
    expect(sw.isCacheable({ status: 200, type: 'cors' })).toBe(false)
    expect(sw.isCacheable(undefined)).toBe(false)
  })
})

describe('service worker: strategies', () => {
  const sw = loadSw()
  const offline = new Response('offline page')

  it('navigation: the network answer when online (even an error status), never the cache', async () => {
    const match = vi.fn(async () => offline)
    const ok = new Response('fresh')
    expect(await sw.networkFirstNavigation('r', async () => ok, match)).toBe(ok)
    const err = new Response('bad gateway', { status: 502 })
    expect(await sw.networkFirstNavigation('r', async () => err, match)).toBe(err)
    expect(match).not.toHaveBeenCalled()
  })

  it('navigation: the app shell when the network fails (cycle 41), else the offline page', async () => {
    const shell = new Response('app shell')
    const both = vi.fn(async (u: unknown) => (u === '/index.html' ? shell : offline))
    expect(await sw.networkFirstNavigation('r', () => Promise.reject(new TypeError('offline')), both)).toBe(shell)
    expect(both).toHaveBeenCalledWith('/index.html')
    const match = vi.fn(async (u: unknown) => (u === '/offline.html' ? offline : undefined))
    expect(await sw.networkFirstNavigation('r', () => Promise.reject(new TypeError('offline')), match)).toBe(offline)
    expect(match).toHaveBeenCalledWith('/offline.html')
    const none = await sw.networkFirstNavigation('r', () => Promise.reject(new TypeError('offline')), async () => undefined)
    expect(none.type).toBe('error')
  })

  it('cache first: a hit never goes to the network; a miss is fetched and stored when cacheable', async () => {
    const hit = new Response('cached')
    const fetchFn = vi.fn(async () => Object.assign(new Response('net'), {}))
    const put = vi.fn()
    expect(await sw.cacheFirst('r', fetchFn, async () => hit, put)).toBe(hit)
    expect(fetchFn).not.toHaveBeenCalled()

    const netRes = { status: 200, type: 'basic', clone: () => 'copy' } as unknown as Response
    expect(await sw.cacheFirst('r', async () => netRes, async () => undefined, put)).toBe(netRes)
    expect(put).toHaveBeenCalledWith('r', 'copy')

    put.mockClear()
    const notFound = { status: 404, type: 'basic', clone: () => 'copy' } as unknown as Response
    expect(await sw.cacheFirst('r', async () => notFound, async () => undefined, put)).toBe(notFound)
    expect(put).not.toHaveBeenCalled()
  })

  it('network first: fresh when online, cached copy offline', async () => {
    const fresh = new Response('fresh')
    const cached = new Response('cached')
    expect(await sw.networkFirst('r', async () => fresh, async () => cached)).toBe(fresh)
    expect(await sw.networkFirst('r', () => Promise.reject(new TypeError()), async () => cached)).toBe(cached)
    expect((await sw.networkFirst('r', () => Promise.reject(new TypeError()), async () => undefined)).type).toBe('error')
  })
})

describe('service worker: lifecycle (events on a fake worker scope)', () => {
  it('install precaches the list but does not skip waiting (the page decides)', async () => {
    const self = new FakeScope()
    const caches = fakeCaches()
    const src = renderSw(read('../pwa/sw.js'), { version: 'v2', assets: ['/assets/x.js'] })
    loadSw(src, { self, caches })
    await self.fire('install')
    expect(caches.open).toHaveBeenCalledWith('mathclass-v2')
    expect(caches.map.get('mathclass-v2')!.added).toEqual([...PLUGIN_STATIC, '/assets/x.js'])
    expect(self.skipWaiting).not.toHaveBeenCalled()
  })

  it('activate deletes the old versions and claims the clients', async () => {
    const self = new FakeScope()
    const caches = fakeCaches(['mathclass-v1', 'mathclass-v2', 'someone-else'])
    loadSw(renderSw(read('../pwa/sw.js'), { version: 'v2', assets: [] }), { self, caches })
    await self.fire('activate')
    expect([...caches.map.keys()]).toEqual(['mathclass-v2', 'someone-else'])
    expect(self.clients.claim).toHaveBeenCalled()
  })

  it('skips waiting only when the page asks for it', async () => {
    const self = new FakeScope()
    loadSw(undefined, { self, caches: fakeCaches() })
    await self.fire('message', { data: { type: 'HELLO' } })
    await self.fire('message', { data: null })
    expect(self.skipWaiting).not.toHaveBeenCalled()
    await self.fire('message', { data: { type: 'SKIP_WAITING' } })
    expect(self.skipWaiting).toHaveBeenCalledTimes(1)
  })

  it('fetch: never responds to /api; serves the app shell for a failed navigation (cycle 41)', async () => {
    const self = new FakeScope()
    const caches = fakeCaches()
    const fetchFn = vi.fn(() => Promise.reject(new TypeError('offline')))
    loadSw(undefined, { self, caches, fetch: fetchFn })
    await self.fire('install')

    for (const r of [req('/api/me'), req('/api/answers', { method: 'POST' }), req('/api/me/export', { mode: 'navigate' })]) {
      const respondWith = vi.fn()
      await self.fire('fetch', { request: r, respondWith })
      expect(respondWith, r.url).not.toHaveBeenCalled()
    }
    expect(fetchFn).not.toHaveBeenCalled()

    let answer: Promise<Response> | null = null
    await self.fire('fetch', { request: req('/learn', { mode: 'navigate' }), respondWith: (p: Promise<Response>) => (answer = p) })
    expect(answer).not.toBeNull()
    expect(await answer!).toBe(await caches.map.get('mathclass-dev')!.match('/index.html'))
  })

  it('the build marker is replaced by the real version and assets', () => {
    const tpl = read('../pwa/sw.js')
    expect(tpl).toContain(BUILD_MARKER)
    const out = renderSw(tpl, { version: 'abc123', assets: ['/assets/a.js'] })
    expect(out).not.toContain('@MC_BUILD@')
    const sw = loadSw(out)
    expect(sw.BUILD).toEqual({ version: 'abc123', assets: ['/assets/a.js'] })
    expect(sw.CACHE_NAME).toBe('mathclass-abc123')
    expect(() => renderSw('no marker', { version: 'x', assets: [] })).toThrow()
  })
})

describe('service worker build plugin', () => {
  it('precaches the hashed assets only (no maps, nothing else), sorted', () => {
    expect(precacheAssets(['index.html', 'assets/b.js', 'assets/a.css', 'assets/a.css.map', 'icons/icon-512.png', 'sw.js', 'assets\\c.js'])).toEqual([
      '/assets/a.css',
      '/assets/b.js',
      '/assets/c.js',
    ])
  })

  it('the version changes with any precached file or the worker source', () => {
    const a = buildVersion('tpl', [['/index.html', 'one'], ['/assets/a.js', 'x']])
    expect(a).toMatch(/^[0-9a-f]{12}$/)
    expect(buildVersion('tpl', [['/assets/a.js', 'x'], ['/index.html', 'one']])).toBe(a) // order-independent
    expect(buildVersion('tpl', [['/index.html', 'two'], ['/assets/a.js', 'x']])).not.toBe(a)
    expect(buildVersion('tpl2', [['/index.html', 'one'], ['/assets/a.js', 'x']])).not.toBe(a)
  })
})

// ---------------------------------------------------------------- kill switch
describe('service worker kill switch', () => {
  it('takes over at once, deletes our caches, unregisters, and never reloads or handles fetches', async () => {
    const self = new FakeScope()
    const caches = fakeCaches(['mathclass-v1', 'mathclass-v2', 'other'])
    loadKill({ self, caches })
    expect(self.listeners.fetch).toBeUndefined()
    await self.fire('install')
    expect(self.skipWaiting).toHaveBeenCalled()
    await self.fire('activate')
    expect(self.clients.claim).not.toHaveBeenCalled() // uncontrolled pages stay uncontrolled
    expect([...caches.map.keys()]).toEqual(['other'])
    expect(self.registration.unregister).toHaveBeenCalled()
    expect(read('../pwa/sw-kill.js')).not.toMatch(/navigate\(|reload\(/)
  })

  it('is documented, served without caching and selectable at build time', () => {
    const readme = read('../README.md')
    expect(readme).toMatch(/Kill switch/i)
    expect(readme).toContain('sw-kill.js')
    expect(readme).toContain('MC_SW_KILL')
    expect(read('../Dockerfile')).toContain('ARG MC_SW_KILL')
    expect(read('../vite.config.ts')).toContain("process.env.MC_SW_KILL === '1'")
  })
})

// ---------------------------------------------------------------- offline page
describe('offline page (web)', () => {
  const store = (o: Record<string, string>) => ({ getItem: (k: string) => o[k] ?? null })

  it('speaks the language chosen in the app, else the device language, else Basque', () => {
    expect(pickLang('gl', ['en-US'])).toBe('gl')
    expect(pickLang('xx', ['ca-ES-valencia'])).toBe('ca')
    expect(pickLang(null, ['fr', 'es-ES'])).toBe('es')
    expect(pickLang(null, ['fr'])).toBe('eu')
    expect(pickLang(undefined, undefined)).toBe('eu')
  })

  it('follows the app theme, else the system', () => {
    expect(pickTheme('dark', false)).toBe('dark')
    expect(pickTheme('light', true)).toBe('light')
    expect(pickTheme(null, true)).toBe('dark')
    expect(pickTheme('system', false)).toBe('light')
  })

  it('has the same texts as the Android offline page, in all five languages', () => {
    expect(WEB_MESSAGES).toEqual(APP_MESSAGES)
    expect(Object.keys(WEB_MESSAGES).sort()).toEqual(['ca', 'en', 'es', 'eu', 'gl'])
  })

  it('renders in each language and retries by reloading', () => {
    for (const lang of ['en', 'es', 'eu', 'ca', 'gl'] as const) {
      document.documentElement.innerHTML = offlineHtml.replace(/^<!DOCTYPE html>\s*<html[^>]*>/, '').replace(/<\/html>\s*$/, '')
      const reload = vi.fn()
      const r = render(document, { storage: store({ mc_locale: lang, mc_theme: 'dark' }), languages: ['en'], systemDark: false }, reload)
      expect(r).toEqual({ lang, theme: 'dark' })
      expect(document.documentElement.lang).toBe(lang)
      expect(document.documentElement.dataset.theme).toBe('dark')
      expect(document.getElementById('title')!.textContent).toBe(WEB_MESSAGES[lang].title)
      expect(document.getElementById('retry')!.textContent).toBe(WEB_MESSAGES[lang].retry)
      expect(document.title).toBe(`${WEB_MESSAGES[lang].title} · MathClass`)
      document.getElementById('retry')!.click()
      expect(reload).toHaveBeenCalledTimes(1)
    }
  })

  it('copes with blocked storage', () => {
    document.documentElement.innerHTML = '<head></head><body><h1 id="title"></h1><p id="text"></p><button id="retry"></button></body>'
    const broken = { getItem: () => { throw new Error('denied') } }
    expect(render(document, { storage: broken, languages: ['es'], systemDark: true }, () => undefined)).toEqual({ lang: 'es', theme: 'dark' })
  })

  it('loads only same-origin files by absolute path (it is shown at any failed URL)', () => {
    expect(offlineHtml).not.toMatch(/(src|href)="https?:/)
    expect(offlineHtml).not.toMatch(/(src|href)="(?!\/)/)
    expect(offlineHtml).not.toMatch(/<script>(?!\s*<\/script>)|style="/)
    for (const p of ['/offline.css', '/offline.js', '/icons/icon-192.png', '/favicon.svg']) {
      expect(offlineHtml).toContain(`"${p}"`)
      expect(PLUGIN_STATIC).toContain(p)
    }
    expect(read('../pwa/offline.js')).not.toMatch(/setItem|removeItem|cookie|fetch\(/)
    expect(read('../pwa/offline.css')).toContain("html[data-theme='dark']")
  })
})

// ---------------------------------------------------------------- registration + update flow
type Listener = () => void
function fakeTarget() {
  const l: Record<string, Listener[]> = {}
  return {
    l,
    addEventListener: (t: string, f: Listener) => (l[t] ||= []).push(f),
    emit: (t: string) => (l[t] || []).forEach((f) => f()),
  }
}
function fakeWorker(state = 'installing') {
  return Object.assign(fakeTarget(), { state, postMessage: vi.fn() })
}
function fakeEnv(opts: { controller?: boolean; waiting?: boolean } = {}) {
  const container = Object.assign(fakeTarget(), {
    controller: opts.controller ? {} : null,
    register: vi.fn(),
    getRegistrations: vi.fn(),
  })
  const waiting = opts.waiting ? fakeWorker('installed') : null
  const reg = Object.assign(fakeTarget(), { waiting, installing: null as ReturnType<typeof fakeWorker> | null, update: vi.fn(() => Promise.resolve()) })
  const doc = Object.assign(fakeTarget(), { visibilityState: 'visible' as DocumentVisibilityState })
  let t = 1_000_000
  const win = { location: { reload: vi.fn() }, addEventListener: vi.fn() }
  const deps = { nav: { serviceWorker: container } as unknown as Navigator, win: win as unknown as Window, doc: doc as unknown as Document, now: () => t }
  return { container, reg, doc, win, deps, waiting, tick: (ms: number) => (t += ms) }
}

describe('service worker registration', () => {
  beforeEach(() => _resetSwState())

  it('registers only in production, on secure origins, outside the Android app', () => {
    const base = { supported: true, secure: true, native: false, prod: true, kill: false }
    expect(swAction(base)).toBe('register')
    expect(swAction({ ...base, supported: false })).toBe('none')
    expect(swAction({ ...base, secure: false })).toBe('none')
    expect(swAction({ ...base, native: true })).toBe('none')
    expect(swAction({ ...base, prod: false })).toBe('none')
    expect(swAction({ ...base, kill: true })).toBe('unregister')
    expect(swAction({ ...base, kill: true, native: true, prod: false })).toBe('unregister')
    expect(swAction({ ...base, kill: true, supported: false })).toBe('none')
  })

  it('registers /sw.js for the whole site, bypassing the HTTP cache for update checks', async () => {
    const e = fakeEnv()
    e.container.register.mockResolvedValue(e.reg)
    await initServiceWorker(e.deps, { supported: true, secure: true, native: false, prod: true, kill: false })
    expect(e.container.register).toHaveBeenCalledWith(SW_URL, { scope: '/', updateViaCache: 'none' })
    expect(SW_URL).toBe('/sw.js')
  })

  it('a failed registration is harmless', async () => {
    const e = fakeEnv()
    e.container.register.mockRejectedValue(new Error('blocked'))
    await expect(initServiceWorker(e.deps, { supported: true, secure: true, native: false, prod: true, kill: false })).resolves.toBeUndefined()
    expect(updateReady.value).toBe(false)
  })

  it('kill-switch build: unregisters every worker and removes our caches, registers nothing', async () => {
    const e = fakeEnv()
    const regs = [{ unregister: vi.fn(async () => true) }, { unregister: vi.fn(async () => true) }]
    e.container.getRegistrations.mockResolvedValue(regs)
    const caches = fakeCaches(['mathclass-a', 'x'])
    ;(e.win as unknown as { caches: unknown }).caches = caches
    await initServiceWorker(e.deps, { supported: true, secure: true, native: false, prod: true, kill: true })
    expect(e.container.register).not.toHaveBeenCalled()
    regs.forEach((r) => expect(r.unregister).toHaveBeenCalled())
    expect([...caches.map.keys()]).toEqual(['x'])
    await expect(unregisterAll(e.deps.nav, undefined)).resolves.toBeUndefined()
  })
})

describe('update flow (no forced reloads)', () => {
  beforeEach(() => _resetSwState())

  it('first install: no toast, no reload', () => {
    const e = fakeEnv({ controller: false })
    watchRegistration(e.reg as unknown as ServiceWorkerRegistration, e.deps)
    const w = fakeWorker()
    e.reg.installing = w
    e.reg.emit('updatefound')
    w.state = 'installed'
    w.emit('statechange')
    e.container.emit('controllerchange') // clients.claim()
    expect(updateReady.value).toBe(false)
    expect(e.win.location.reload).not.toHaveBeenCalled()
  })

  it('a new version found while the page runs shows the toast and waits', () => {
    const e = fakeEnv({ controller: true })
    watchRegistration(e.reg as unknown as ServiceWorkerRegistration, e.deps)
    const w = fakeWorker()
    e.reg.installing = w
    e.reg.emit('updatefound')
    w.state = 'installed'
    w.emit('statechange')
    expect(updateReady.value).toBe(true)
    expect(w.postMessage).not.toHaveBeenCalled()
    expect(e.win.location.reload).not.toHaveBeenCalled()
  })

  it('a version already waiting from an earlier visit shows the toast', () => {
    const e = fakeEnv({ controller: true, waiting: true })
    watchRegistration(e.reg as unknown as ServiceWorkerRegistration, e.deps)
    expect(updateReady.value).toBe(true)
  })

  it('"Reload" activates the waiting worker and reloads only once it has taken over', () => {
    const e = fakeEnv({ controller: true, waiting: true })
    watchRegistration(e.reg as unknown as ServiceWorkerRegistration, e.deps)
    applyUpdate()
    expect(e.waiting!.postMessage).toHaveBeenCalledWith({ type: 'SKIP_WAITING' })
    expect(updateReady.value).toBe(false)
    expect(e.win.location.reload).not.toHaveBeenCalled()
    e.container.emit('controllerchange')
    expect(e.win.location.reload).toHaveBeenCalledTimes(1)
  })

  it('"Later" hides the toast and nothing happens', () => {
    const e = fakeEnv({ controller: true, waiting: true })
    watchRegistration(e.reg as unknown as ServiceWorkerRegistration, e.deps)
    dismissUpdate()
    expect(updateReady.value).toBe(false)
    expect(e.waiting!.postMessage).not.toHaveBeenCalled()
    expect(e.win.location.reload).not.toHaveBeenCalled()
  })

  it('another tab (or the kill switch) took over: offer a reload, do not force it', () => {
    const e = fakeEnv({ controller: true })
    watchRegistration(e.reg as unknown as ServiceWorkerRegistration, e.deps)
    e.container.emit('controllerchange')
    expect(updateReady.value).toBe(true)
    expect(e.win.location.reload).not.toHaveBeenCalled()
    applyUpdate() // nothing waiting: a plain reload
    expect(e.win.location.reload).toHaveBeenCalledTimes(1)
  })

  it('checks for updates when the tab comes back, at most every 30 minutes', () => {
    const e = fakeEnv({ controller: true })
    watchRegistration(e.reg as unknown as ServiceWorkerRegistration, e.deps)
    e.doc.emit('visibilitychange')
    expect(e.reg.update).not.toHaveBeenCalled()
    e.tick(UPDATE_CHECK_MS)
    e.doc.visibilityState = 'hidden'
    e.doc.emit('visibilitychange')
    expect(e.reg.update).not.toHaveBeenCalled()
    e.doc.visibilityState = 'visible'
    e.doc.emit('visibilitychange')
    expect(e.reg.update).toHaveBeenCalledTimes(1)
    e.doc.emit('visibilitychange')
    expect(e.reg.update).toHaveBeenCalledTimes(1)
  })
})

describe('<UpdateToast>', () => {
  beforeEach(() => {
    _resetSwState()
    applyLocale('en')
  })

  it('is hidden until a new version is ready, then offers Reload and Later', async () => {
    const w = mount(UpdateToast, { global: { plugins: [i18n] } })
    expect(w.find('[data-testid="update-toast"]').exists()).toBe(false)
    updateReady.value = true
    await flushPromises()
    expect(w.get('[data-testid="update-toast"]').attributes('role')).toBe('status')
    expect(w.text()).toContain('New version available')
    expect(w.get('[data-testid="update-reload"]').text()).toBe('Reload')
    expect(w.get('[data-testid="update-later"]').attributes('aria-label')).toBe('Later')
    await w.get('[data-testid="update-later"]').trigger('click')
    expect(updateReady.value).toBe(false)
    w.unmount()
  })

  it('Reload asks the waiting worker to take over', async () => {
    const e = fakeEnv({ controller: true, waiting: true })
    watchRegistration(e.reg as unknown as ServiceWorkerRegistration, e.deps)
    const w = mount(UpdateToast, { global: { plugins: [i18n] } })
    await flushPromises()
    await w.get('[data-testid="update-reload"]').trigger('click')
    expect(e.waiting!.postMessage).toHaveBeenCalledWith({ type: 'SKIP_WAITING' })
    w.unmount()
  })

  it('is part of the app shell', () => {
    expect(read('../src/App.vue')).toContain('<UpdateToast />')
    expect(read('../src/main.ts')).toContain('initServiceWorker()')
  })
})

// ---------------------------------------------------------------- install button
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1'
const IPHONE_CHROME = 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/122.0 Mobile/15E148 Safari/604.1'
const IPAD_DESKTOP = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Safari/605.1.15'
const ANDROID_CHROME = 'Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0 Mobile Safari/537.36'

describe('install rules', () => {
  afterEach(() => {
    installEvent.value = null
    installed.value = false
    vi.unstubAllGlobals()
  })

  it('recognises iOS Safari only', () => {
    expect(isIosSafari(IPHONE)).toBe(true)
    expect(isIosSafari(IPAD_DESKTOP, 5)).toBe(true) // iPadOS asks for the desktop site
    expect(isIosSafari(IPAD_DESKTOP, 0)).toBe(false) // a real Mac
    expect(isIosSafari(IPHONE_CHROME)).toBe(false)
    expect(isIosSafari(IPHONE.replace('Safari/604.1', 'FxiOS/124.0 Safari/604.1'))).toBe(false)
    expect(isIosSafari(ANDROID_CHROME)).toBe(false)
  })

  it('button when the browser offers it, iOS hint on iOS Safari, nothing in the app or once installed', () => {
    const s = { native: false, standalone: false, installed: false, canPrompt: false, iosSafari: false }
    expect(installMode(s)).toBe('none')
    expect(installMode({ ...s, canPrompt: true })).toBe('prompt')
    expect(installMode({ ...s, iosSafari: true })).toBe('ios')
    for (const hide of ['native', 'standalone', 'installed'] as const) {
      expect(installMode({ ...s, canPrompt: true, [hide]: true })).toBe('none')
      expect(installMode({ ...s, iosSafari: true, [hide]: true })).toBe('none')
    }
  })

  it('detects standalone display mode and iOS home-screen mode', () => {
    const mm = (on: string | null) => (q: string) => ({ matches: q === on }) as MediaQueryList
    expect(isStandalone({ matchMedia: mm('(display-mode: standalone)'), navigator: {} as Navigator })).toBe(true)
    expect(isStandalone({ matchMedia: mm(null), navigator: { standalone: true } as unknown as Navigator })).toBe(true)
    expect(isStandalone({ matchMedia: mm(null), navigator: {} as Navigator })).toBe(false)
  })

  it('keeps the browser prompt, shows it once, and hides after installing', async () => {
    const target = new EventTarget() as unknown as Window
    listenForInstall(target)
    const ev = Object.assign(new Event('beforeinstallprompt', { cancelable: true }), {
      prompt: vi.fn(async () => undefined),
      userChoice: Promise.resolve({ outcome: 'accepted' as const }),
    })
    target.dispatchEvent(ev)
    expect(ev.defaultPrevented).toBe(true)
    expect(installEvent.value).toBe(ev)
    expect(await promptInstall()).toBe('accepted')
    expect(ev.prompt).toHaveBeenCalledTimes(1)
    expect(installEvent.value).toBeNull()
    expect(installed.value).toBe(true)
    expect(await promptInstall()).toBe('unavailable')

    installed.value = false
    target.dispatchEvent(Object.assign(new Event('beforeinstallprompt'), { prompt: vi.fn(), userChoice: Promise.resolve({ outcome: 'dismissed' }) }))
    target.dispatchEvent(new Event('appinstalled'))
    expect(installed.value).toBe(true)
    expect(installEvent.value).toBeNull()
  })

  describe('<InstallAppCard>', () => {
    const fakeWin = (ua: string, extra: Record<string, unknown> = {}) =>
      ({ navigator: { userAgent: ua, maxTouchPoints: 0 }, matchMedia: () => ({ matches: false }), ...extra }) as unknown as Window

    beforeEach(() => applyLocale('en'))

    it('shows the Install button when the browser offers installation', async () => {
      vi.stubGlobal('navigator', { ...navigator, userAgent: ANDROID_CHROME, maxTouchPoints: 5 })
      mockMatchMedia(true)
      installEvent.value = { prompt: vi.fn(async () => undefined), userChoice: Promise.resolve({ outcome: 'dismissed' }) } as never
      const w = mount(InstallAppCard, { global: { plugins: [i18n] } })
      expect(w.get('[data-testid="install-button"]').text()).toBe('Install app')
      expect(w.find('[data-testid="install-ios-hint"]').exists()).toBe(false)
      await w.get('[data-testid="install-button"]').trigger('click')
      await flushPromises()
      expect(w.find('[data-testid="install-card"]').exists()).toBe(false) // prompt used up
      w.unmount()
    })

    it('shows the Share → Add to Home Screen hint on iOS Safari', () => {
      vi.stubGlobal('navigator', { ...navigator, userAgent: IPHONE, maxTouchPoints: 5 })
      mockMatchMedia(true)
      const w = mount(InstallAppCard, { global: { plugins: [i18n] } })
      expect(w.get('[data-testid="install-ios-hint"]').text()).toContain('Add to Home Screen')
      expect(w.find('[data-testid="install-button"]').exists()).toBe(false)
      w.unmount()
    })

    it('shows nothing elsewhere, inside the Android app or when already installed', () => {
      vi.stubGlobal('navigator', { ...navigator, userAgent: 'Mozilla/5.0 (X11; Linux x86_64; rv:130.0) Gecko/20100101 Firefox/130.0', maxTouchPoints: 0 })
      mockMatchMedia(false)
      const w = mount(InstallAppCard, { global: { plugins: [i18n] } })
      expect(w.find('[data-testid="install-card"]').exists()).toBe(false)
      w.unmount()
      installEvent.value = {} as never
      expect(currentInstallMode(fakeWin(ANDROID_CHROME + ' MathClassApp'))).toBe('none')
      expect(currentInstallMode(fakeWin(IPHONE + ' MathClassApp'))).toBe('none')
      expect(currentInstallMode(fakeWin(ANDROID_CHROME, { Capacitor: { isNativePlatform: () => true } }))).toBe('none')
      expect(currentInstallMode(fakeWin(ANDROID_CHROME, { matchMedia: (q: string) => ({ matches: q === '(display-mode: standalone)' }) }))).toBe('none')
      expect(currentInstallMode(fakeWin(ANDROID_CHROME))).toBe('prompt')
    })

    it('sits in the profile', () => {
      expect(read('../src/views/ProfileView.vue')).toContain('<InstallAppCard />')
      expect(read('../src/main.ts')).toContain('listenForInstall()')
    })
  })
})

// ---------------------------------------------------------------- texts
describe('PWA texts', () => {
  it('exist in all five languages, translated', () => {
    const keys = Object.keys(en.pwa) as (keyof typeof en.pwa)[]
    expect(keys.sort()).toEqual(['installButton', 'installText', 'installTitle', 'iosHint', 'updateAvailable', 'updateLater', 'updateReload'])
    for (const [code, loc] of Object.entries(LOCALES)) {
      for (const k of keys) {
        expect(loc.pwa[k], `${code}.pwa.${k}`).toBeTruthy()
        if (code !== 'en' && k !== 'updateReload') expect(loc.pwa[k], `${code}.pwa.${k} untranslated`).not.toBe(en.pwa[k])
      }
      expect(loc.privacy.swCache).toBeTruthy()
    }
  })
})

// ---------------------------------------------------------------- nginx
/** Body of `location <match> { … }` (no nested blocks in these). */
function locationBlock(match: string): string[] {
  const start = nginxConf.indexOf(`location ${match} {`)
  expect(start, `location ${match}`).toBeGreaterThanOrEqual(0)
  return nginxConf
    .slice(start, nginxConf.indexOf('}', start))
    .split('\n')
    .slice(1)
    .map((l) => l.replace(/#.*/, '').trim())
    .filter(Boolean)
}

describe('nginx for the PWA', () => {
  it('serves sw.js and the kill switch revalidated, as JavaScript, never the SPA fallback', () => {
    for (const f of ['/sw.js', '/sw-kill.js']) {
      const b = locationBlock(`= ${f}`)
      expect(b).toContain('add_header Cache-Control "no-cache" always;')
      expect(b).toContain('include /etc/nginx/snippets/security-headers.conf;')
      expect(b).toContain('try_files $uri =404;')
      expect(b.some((l) => /^default_type|^types/.test(l))).toBe(false) // .js → application/javascript
    }
  })

  it('serves the manifest revalidated with its MIME type', () => {
    const b = locationBlock('= /manifest.webmanifest')
    expect(b).toContain('add_header Cache-Control "no-cache" always;')
    expect(b).toContain('default_type application/manifest+json;')
    expect(b).toContain('include /etc/nginx/snippets/security-headers.conf;')
    expect(b).toContain('try_files $uri =404;')
  })

  it('CSP allows the worker and the manifest from self, and nothing more', () => {
    const csp = headersConf.match(/Content-Security-Policy "([^"]+)"/)![1]
    expect(csp).toBe(
      "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; manifest-src 'self'; worker-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'",
    )
  })
})

// ---------------------------------------------------------------- privacy
describe('privacy note mentions the service worker cache', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    applyLocale('en')
  })

  it('shows the line', async () => {
    const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/:p(.*)*', component: defineComponent({ template: '<div />' }) }] })
    const w = mount(PrivacyView, { global: { plugins: [i18n, router] } })
    expect(w.get('[data-testid="privacy-sw"]').text()).toBe(en.privacy.swCache)
    w.unmount()
  })

  it('stays honest: only app files are cached, never /api, no personal data', () => {
    const sw = read('../pwa/sw.js')
    expect(sw).not.toMatch(/localStorage|indexedDB|document\.cookie/)
    for (const loc of Object.values(LOCALES)) expect(loc.privacy.swCache.length).toBeGreaterThan(40)
    const api = loadSw()
    expect(api.STATIC_FILES.some((f) => f.startsWith('/api'))).toBe(false)
  })
})
