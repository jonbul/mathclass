import { ref } from 'vue'
import { isNativeApp } from '@/utils/native'

/**
 * Service worker registration and the update flow (cycle 18). See README "Service worker".
 *
 * - Registered only in production builds, on secure origins, outside the Android app (Capacitor has
 *   its own offline page) and when the browser supports it.
 * - A new worker never takes over by itself: when one is installed and waiting, `updateReady`
 *   turns on and <UpdateToast> offers "Reload". Only that click activates it (SKIP_WAITING) and
 *   reloads — nothing reloads in the middle of a practice.
 * - Kill-switch build (MC_SW_KILL=1): no registration; existing workers are unregistered and our
 *   caches removed.
 */
export const SW_URL = '/sw.js'
/** Look for a new version when the tab comes back, at most this often (browsers also check on navigation). */
export const UPDATE_CHECK_MS = 30 * 60 * 1000

/** A new version is ready (show the toast). */
export const updateReady = ref(false)

export type SwEnv = { supported: boolean; secure: boolean; native: boolean; prod: boolean; kill: boolean }

export function swAction(env: SwEnv): 'register' | 'unregister' | 'none' {
  if (!env.supported) return 'none'
  if (env.kill) return 'unregister'
  if (!env.prod || !env.secure || env.native) return 'none'
  return 'register'
}

type Win = Pick<Window, 'location' | 'addEventListener'> & { isSecureContext?: boolean; caches?: CacheStorage }
type Deps = { nav: Navigator; win: Win; doc: Pick<Document, 'visibilityState' | 'addEventListener'>; now: () => number }

let waiting: ServiceWorker | null = null
let reloadRequested = false
let deps: Deps | null = null

function markWaiting(w: ServiceWorker) {
  waiting = w
  updateReady.value = true
}

/** Wire the update detection on a registration (exported for tests). */
export function watchRegistration(reg: ServiceWorkerRegistration, d: Deps) {
  deps = d
  const sw = d.nav.serviceWorker
  let controlled = !!sw.controller
  // A worker already waiting from an earlier visit (only an *update* if a worker controls the page).
  if (reg.waiting && sw.controller) markWaiting(reg.waiting)
  reg.addEventListener('updatefound', () => {
    const w = reg.installing
    if (!w) return
    w.addEventListener('statechange', () => {
      if (w.state === 'installed' && sw.controller) markWaiting(w)
    })
  })
  sw.addEventListener('controllerchange', () => {
    if (reloadRequested) {
      d.win.location.reload()
      return
    }
    // First install (claim) → nothing to say. Otherwise another tab switched to a new version
    // (or the kill switch took over): this page still runs the old code, offer a reload.
    if (controlled) {
      waiting = null
      updateReady.value = true
    }
    controlled = true
  })
  let last = d.now()
  d.doc.addEventListener('visibilitychange', () => {
    if (d.doc.visibilityState !== 'visible' || d.now() - last < UPDATE_CHECK_MS) return
    last = d.now()
    reg.update().catch(() => undefined)
  })
}

/** "Reload" in the toast: activate the waiting worker, then reload once it controls the page. */
export function applyUpdate() {
  updateReady.value = false
  reloadRequested = true
  if (waiting) {
    waiting.postMessage({ type: 'SKIP_WAITING' })
    // If the worker never takes over (stuck / already gone) the page must not stay frozen: reload anyway.
    const win = deps?.win
    setTimeout(() => win?.location.reload(), APPLY_TIMEOUT_MS)
  } else {
    deps?.win.location.reload()
  }
}

/** A new worker is installed and waiting for the page to let it take over. */
export const hasWaitingWorker = () => !!waiting
/** Reload anyway when a waiting worker has not taken control after this long. */
export const APPLY_TIMEOUT_MS = 4000

/** "Later": hide the toast; the new version is used on the next visit. */
export function dismissUpdate() {
  updateReady.value = false
}

/** Remove every worker of this origin and our caches (kill-switch build). */
export async function unregisterAll(nav: Navigator, cacheStorage: CacheStorage | undefined) {
  const regs = await nav.serviceWorker.getRegistrations()
  await Promise.all(regs.map((r) => r.unregister()))
  if (cacheStorage) {
    const keys = await cacheStorage.keys()
    await Promise.all(keys.filter((k) => k.startsWith('mathclass-')).map((k) => cacheStorage.delete(k)))
  }
}

export async function initServiceWorker(
  d: Deps = { nav: navigator, win: window, doc: document, now: () => Date.now() },
  env: SwEnv = {
    supported: typeof navigator !== 'undefined' && 'serviceWorker' in navigator,
    secure: typeof window !== 'undefined' && !!window.isSecureContext,
    native: isNativeApp(),
    prod: import.meta.env.PROD,
    kill: __MC_SW_KILL__,
  },
): Promise<void> {
  const action = swAction(env)
  try {
    if (action === 'unregister') await unregisterAll(d.nav, d.win.caches)
    else if (action === 'register') {
      const reg = await d.nav.serviceWorker.register(SW_URL, { scope: '/', updateViaCache: 'none' })
      watchRegistration(reg, d)
    }
  } catch {
    /* no service worker: the site works exactly as before */
  }
}

/** Test helper. */
export function _resetSwState() {
  waiting = null
  reloadRequested = false
  deps = null
  updateReady.value = false
}
