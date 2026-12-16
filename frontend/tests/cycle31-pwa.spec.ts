/**
 * Cycle 31 item 2 — the installed app survives deploys: chunk-load error recovery, version-change
 * reload only when idle, and a service-worker update that cannot get stuck.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import {
  BUSY_ROUTES,
  RELOAD_GUARD_MS,
  guardedReload,
  installRecovery,
  isChunkError,
  reloadPending,
  type RecoveryEnv,
} from '@/pwa/recovery'
import { APPLY_TIMEOUT_MS, _resetSwState, applyUpdate, updateReady, watchRegistration } from '@/pwa/register'

const Dummy = { template: '<div />' }
function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/profile', name: 'profile', component: Dummy },
      { path: '/practice/:id', name: 'practice', component: Dummy },
      { path: '/broken', name: 'broken', component: () => Promise.reject(new TypeError('Failed to fetch dynamically imported module: https://x/assets/Broken-abc.js')) },
    ],
  })
}
function makeEnv(over: Partial<RecoveryEnv> = {}) {
  const listeners: Record<string, ((e: unknown) => void)[]> = {}
  const winL: Record<string, ((e: unknown) => void)[]> = {}
  const store = new Map<string, string>()
  let t = 1_000_000
  const go = vi.fn()
  const env: RecoveryEnv = {
    win: { addEventListener: (n: string, f: (e: unknown) => void) => (winL[n] ??= []).push(f), location: {} as Location } as never,
    doc: {
      visibilityState: 'visible',
      activeElement: null,
      addEventListener: (n: string, f: (e: unknown) => void) => (listeners[n] ??= []).push(f),
    } as never,
    store: { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => void store.set(k, v) },
    now: () => t,
    fetchVersion: async () => 'v1',
    go,
    setInterval: () => 0,
    ...over,
  }
  return {
    env,
    go,
    advance: (ms: number) => (t += ms),
    fireDoc: (n: string) => listeners[n]?.forEach((f) => f({})),
    fireWin: (n: string, e: unknown) => winL[n]?.forEach((f) => f(e)),
    setVisibility: (v: 'visible' | 'hidden') => ((env.doc as { visibilityState: string }).visibilityState = v),
  }
}
const flush = () => new Promise((r) => setTimeout(r, 0))

beforeEach(() => {
  reloadPending.value = false
  updateReady.value = false
  _resetSwState()
})
afterEach(() => vi.useRealTimers())

describe('isChunkError', () => {
  it('recognises the browsers\' messages for a missing build file', () => {
    for (const m of [
      'Failed to fetch dynamically imported module: https://x/assets/a.js', // Chrome
      'error loading dynamically imported module: https://x/a.js', // Firefox
      'Importing a module script failed.', // Safari
      'Unable to preload CSS for /assets/a.css',
      'Loading chunk 12 failed.',
      'ChunkLoadError',
    ])
      expect(isChunkError(new TypeError(m))).toBe(true)
    expect(isChunkError('Failed to fetch dynamically imported module')).toBe(true)
    expect(isChunkError(new Error('Network request failed'))).toBe(false)
    expect(isChunkError(null)).toBe(false)
  })
})

describe('guardedReload', () => {
  it('reloads once and refuses a second automatic reload within the guard time (no reload loop)', () => {
    const e = makeEnv()
    expect(guardedReload(e.env, '/learn')).toBe(true)
    expect(guardedReload(e.env, '/learn')).toBe(false)
    expect(e.go).toHaveBeenCalledTimes(1)
    e.advance(RELOAD_GUARD_MS + 1)
    expect(guardedReload(e.env, '/learn')).toBe(true)
  })
})

describe('chunk-load errors', () => {
  it('a screen whose file is gone reloads on the page the player wanted', async () => {
    const e = makeEnv()
    const router = makeRouter()
    installRecovery(router, e.env, { watchVersion: false })
    await router.push('/learn')
    await router.push('/broken').catch(() => undefined)
    await flush()
    expect(e.go).toHaveBeenCalledWith('/broken')
  })

  it('a second failure right after the reload shows the update toast instead of looping', async () => {
    const e = makeEnv()
    const router = makeRouter()
    installRecovery(router, e.env, { watchVersion: false })
    await router.push('/learn')
    await router.push('/broken').catch(() => undefined)
    e.advance(3000) // the reloaded page fails again a few seconds later
    await router.push('/broken').catch(() => undefined)
    await flush()
    expect(e.go).toHaveBeenCalledTimes(1)
    expect(updateReady.value).toBe(true)
  })

  it('vite:preloadError and unhandled rejections reload too (default prevented)', async () => {
    const e = makeEnv()
    const router = makeRouter()
    installRecovery(router, e.env, { watchVersion: false })
    await router.push('/learn')
    const ev = { payload: new TypeError('Failed to fetch dynamically imported module: x'), preventDefault: vi.fn() }
    e.fireWin('vite:preloadError', ev)
    expect(ev.preventDefault).toHaveBeenCalled()
    expect(e.go).toHaveBeenCalledWith('/learn')
    e.advance(RELOAD_GUARD_MS + 1)
    const rej = { reason: new TypeError('error loading dynamically imported module'), preventDefault: vi.fn() }
    e.fireWin('unhandledrejection', rej)
    expect(rej.preventDefault).toHaveBeenCalled()
    expect(e.go).toHaveBeenCalledTimes(2)
    const other = { reason: new Error('boom'), preventDefault: vi.fn() }
    e.fireWin('unhandledrejection', other)
    expect(other.preventDefault).not.toHaveBeenCalled()
  })

  it('in the middle of a practice nothing reloads; it waits for the player to leave', async () => {
    const e = makeEnv()
    const router = makeRouter()
    installRecovery(router, e.env, { watchVersion: false })
    await router.push('/practice/3')
    e.fireWin('unhandledrejection', { reason: new TypeError('Failed to fetch dynamically imported module'), preventDefault: vi.fn() })
    expect(e.go).not.toHaveBeenCalled()
    expect(reloadPending.value).toBe(true)
    await router.push('/learn')
    expect(e.go).toHaveBeenCalledWith('/learn')
  })
})

describe('recovery target', () => {
  it('a preload error while heading for /profile reloads onto /profile, once (not the current page, no toast)', async () => {
    const e = makeEnv()
    let fail: (e: unknown) => void = () => undefined
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/learn', name: 'learn', component: Dummy },
        { path: '/profile', name: 'profile', component: () => new Promise((_res, rej) => (fail = rej)) },
      ],
    })
    installRecovery(router, e.env, { watchVersion: false })
    await router.push('/learn')
    // heading for /profile: its file is being fetched when Vite reports the failure, then the router does
    const heading = router.push('/profile').catch(() => undefined)
    await flush()
    e.fireWin('vite:preloadError', { payload: new TypeError('Failed to fetch dynamically imported module: x'), preventDefault: vi.fn() })
    fail(new TypeError('Failed to fetch dynamically imported module: x'))
    await heading
    await flush()
    expect(e.go).toHaveBeenCalledTimes(1)
    expect(e.go).toHaveBeenCalledWith('/profile')
    expect(updateReady.value).toBe(false)
  })
})

describe('version change', () => {
  it('a new version from /health reloads at the next navigation, onto the page the player chose', async () => {
    let version = 'v1'
    const e = makeEnv({ fetchVersion: async () => version })
    const router = makeRouter()
    const { checkVersion } = installRecovery(router, e.env)
    await router.push('/learn')
    await flush()
    expect(reloadPending.value).toBe(false)
    version = 'v2'
    await checkVersion()
    expect(reloadPending.value).toBe(true)
    expect(updateReady.value).toBe(true)
    expect(e.go).not.toHaveBeenCalled() // idle, but nothing forces it yet
    await router.push('/profile')
    expect(e.go).toHaveBeenCalledWith('/profile')
  })

  it('never reloads during a session: not on navigation inside it, not when the app goes to the background', async () => {
    let version = 'v1'
    const e = makeEnv({ fetchVersion: async () => version })
    const router = makeRouter()
    const { checkVersion } = installRecovery(router, e.env)
    await router.push('/practice/1')
    await flush()
    version = 'v2'
    await checkVersion()
    e.setVisibility('hidden')
    e.fireDoc('visibilitychange')
    expect(e.go).not.toHaveBeenCalled()
    for (const name of BUSY_ROUTES) expect(typeof name).toBe('string')
    await router.push('/practice/2') // moving inside a session: still not
    expect(e.go).not.toHaveBeenCalled()
    await router.push('/learn') // leaving the session (after its own confirmation) is the safe moment
    expect(e.go).toHaveBeenCalledWith('/learn')
  })

  it('when idle and the app goes to the background it reloads (not while typing)', async () => {
    let version = 'v1'
    const e = makeEnv({ fetchVersion: async () => version })
    const router = makeRouter()
    const { checkVersion } = installRecovery(router, e.env)
    await router.push('/profile')
    await flush()
    version = 'v2'
    await checkVersion()
    ;(e.env.doc as { activeElement: unknown }).activeElement = { tagName: 'TEXTAREA' }
    e.setVisibility('hidden')
    e.fireDoc('visibilitychange')
    expect(e.go).not.toHaveBeenCalled()
    ;(e.env.doc as { activeElement: unknown }).activeElement = null
    e.fireDoc('visibilitychange')
    expect(e.go).toHaveBeenCalledWith('/profile')
  })

  it('an unchanged version and a failing /health change nothing', async () => {
    let fail = false
    const e = makeEnv({ fetchVersion: async () => { if (fail) throw new Error('offline'); return 'v1' } })
    const router = makeRouter()
    const { checkVersion } = installRecovery(router, e.env)
    await flush()
    await checkVersion()
    fail = true
    await checkVersion()
    expect(reloadPending.value).toBe(false)
  })
})

describe('service worker update', () => {
  function fakeSw() {
    const swListeners: Record<string, (() => void)[]> = {}
    const waiting = { postMessage: vi.fn(), state: 'installed', addEventListener: vi.fn() }
    const reload = vi.fn()
    const reg = { waiting, installing: null, addEventListener: vi.fn(), update: vi.fn(async () => undefined) }
    const nav = { serviceWorker: { controller: {}, addEventListener: (n: string, f: () => void) => (swListeners[n] ??= []).push(f) } }
    const doc = { visibilityState: 'visible', addEventListener: vi.fn() }
    watchRegistration(reg as never, { nav: nav as never, win: { location: { reload }, addEventListener: vi.fn() } as never, doc: doc as never, now: () => 0 })
    return { waiting, reload, swListeners }
  }

  it('a waiting worker takes over and the page reloads (controllerchange)', () => {
    const { waiting, reload, swListeners } = fakeSw()
    applyUpdate()
    expect(waiting.postMessage).toHaveBeenCalledWith({ type: 'SKIP_WAITING' })
    swListeners.controllerchange.forEach((f) => f())
    expect(reload).toHaveBeenCalledTimes(1)
  })

  it('a worker that never takes control cannot freeze the page: it reloads anyway', () => {
    vi.useFakeTimers()
    const { reload } = fakeSw()
    applyUpdate()
    expect(reload).not.toHaveBeenCalled()
    vi.advanceTimersByTime(APPLY_TIMEOUT_MS + 1)
    expect(reload).toHaveBeenCalled()
  })

  it('a waiting worker is applied at the next navigation by the recovery (through the worker, not a plain reload)', async () => {
    const { waiting } = fakeSw()
    const e = makeEnv()
    const router = makeRouter()
    installRecovery(router, e.env, { watchVersion: false })
    expect(waiting.postMessage).not.toHaveBeenCalled()
    await router.push('/learn').catch(() => undefined)
    expect(waiting.postMessage).toHaveBeenCalledWith({ type: 'SKIP_WAITING' })
    expect(e.go).not.toHaveBeenCalled()
  })
})
