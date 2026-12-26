import { ref } from 'vue'
import type { Router } from 'vue-router'
import { api } from '@/api/client'
import { isNativeApp } from '@/utils/native'
import { isLoadingLocale } from '@/i18n'
import { applyUpdate, hasWaitingWorker, updateReady } from '@/pwa/register'

/**
 * Staying alive across deploys (cycle 31, suggestion #11: "the installed app breaks after a
 * deploy or freezes after a while and the buttons stop working").
 *
 * - **Chunk-load errors.** After a deploy the old hashed files are gone; an open page that opens a
 *   screen it has not loaded yet gets "Failed to fetch dynamically imported module" and the
 *   navigation silently dies. We detect that (router errors, Vite's `vite:preloadError`, unhandled
 *   rejections) and reload on the page the player wanted — once, guarded against reload loops.
 * - **Version change.** GET /api/health `version` is compared with the one seen when the page
 *   started (on start, when the app comes back to the foreground and every 10 minutes). A change
 *   means a deploy: the reload is *pending* and happens when the player is idle — the next
 *   navigation away from a non-session screen, or when the app goes to the background — and
 *   never in the middle of a practice / exam / daily / duel, a lesson, or while typing.
 * - A waiting service worker (new build installed) is applied at the same safe moments.
 */

/** Screens where a reload would lose an answer in progress. */
export const BUSY_ROUTES = ['practice', 'offline-practice', 'mistakes-play', 'exam', 'daily', 'duel', 'lesson', 'live-room']
export const VERSION_CHECK_MS = 10 * 60 * 1000
/** Two automatic reloads closer than this are a loop: the second one is refused. */
export const RELOAD_GUARD_MS = 15 * 1000
const GUARD_KEY = 'mc-auto-reload-at'

/** An error that means "a build file is missing / could not be loaded". */
export function isChunkError(e: unknown): boolean {
  const msg =
    typeof e === 'string' ? e : e && typeof e === 'object' && 'message' in e ? String((e as { message: unknown }).message) : ''
  return /Failed to fetch dynamically imported module|error loading dynamically imported module|Importing a module script failed|Unable to preload CSS|ChunkLoadError|Loading (CSS )?chunk [\w-]+ failed/i.test(msg)
}

/** A new version was seen (or a chunk could not be loaded): reload at the next safe moment. */
export const reloadPending = ref(false)

export interface RecoveryEnv {
  win: Pick<Window, 'addEventListener' | 'location'>
  doc: Pick<Document, 'visibilityState' | 'addEventListener' | 'activeElement'>
  store: Pick<Storage, 'getItem' | 'setItem'>
  now: () => number
  fetchVersion: () => Promise<string>
  /** Navigate the whole page to `url` (reload). */
  go: (url: string) => void
  setInterval: (fn: () => void, ms: number) => unknown
}

function defaultEnv(): RecoveryEnv {
  return {
    win: window,
    doc: document,
    store: sessionStorage,
    now: () => Date.now(),
    fetchVersion: async () => (await api.health()).version,
    go: (url) => window.location.assign(url),
    setInterval: (fn, ms) => window.setInterval(fn, ms),
  }
}

/** Reload to `url` unless we already reloaded automatically a moment ago. */
export function guardedReload(env: Pick<RecoveryEnv, 'store' | 'now' | 'go'>, url: string): boolean {
  let last = 0
  try {
    last = Number(env.store.getItem(GUARD_KEY)) || 0
  } catch {
    /* storage unavailable: no loop protection, still reload once per call */
  }
  if (last && env.now() - last < RELOAD_GUARD_MS) return false
  try {
    env.store.setItem(GUARD_KEY, String(env.now()))
  } catch {
    /* ignore */
  }
  env.go(url)
  return true
}

const isEditing = (doc: RecoveryEnv['doc']) => {
  const el = doc.activeElement as HTMLElement | null
  return !!el && (el.tagName === 'TEXTAREA' || (el.tagName === 'INPUT' && !['button', 'submit', 'checkbox', 'radio'].includes((el as HTMLInputElement).type)) || el.isContentEditable)
}

export function installRecovery(router: Router, env: RecoveryEnv = defaultEnv(), opts: { watchVersion: boolean } = { watchVersion: true }) {
  let baseline: string | null = null
  const busy = () => BUSY_ROUTES.includes(String(router.currentRoute.value.name ?? ''))

  /** The page the player is heading for while a screen is still loading (a failed lazy file). */
  let heading: string | null = null
  let lastReload: { url: string; at: number } | null = null
  /** Reload now onto `url`; if that is refused (loop), tell the player instead. */
  function reloadTo(url: string): boolean {
    // the same reload asked twice at once (preload error + router error): one is enough
    if (lastReload && lastReload.url === url && env.now() - lastReload.at < 1000) return true
    if (hasWaitingWorker()) {
      applyUpdate()
      return true
    }
    if (guardedReload(env, url)) {
      lastReload = { url, at: env.now() }
      return true
    }
    updateReady.value = true
    return false
  }
  function pending() {
    reloadPending.value = true
    updateReady.value = true
  }

  // 1. chunk-load errors
  router.onError((err, to) => {
    if (isChunkError(err)) reloadTo(to.fullPath)
  })
  const onChunkProblem = (e: unknown) => {
    if (!isChunkError(e)) return false
    // an in-progress answer is not thrown away: reload when the player leaves the session
    if (busy()) pending()
    else reloadTo(heading ?? String(router.currentRoute.value.fullPath))
    return true
  }
  env.win.addEventListener('vite:preloadError', ((ev: Event) => {
    // a language that cannot be downloaded (cycle 42): the current one stays and the player is told
    if (isLoadingLocale()) return
    const payload = (ev as Event & { payload?: unknown }).payload
    if (onChunkProblem(payload ?? new Error('Failed to fetch dynamically imported module'))) ev.preventDefault()
  }) as EventListener)
  env.win.addEventListener('unhandledrejection', ((ev: PromiseRejectionEvent) => {
    if (onChunkProblem(ev.reason)) ev.preventDefault()
  }) as EventListener)

  // 2. the safe moments for a pending reload
  router.afterEach((_to, _from, failure) => {
    if (!failure) heading = null
  })
  router.beforeEach((to, from) => {
    heading = to.fullPath
    if (!reloadPending.value && !hasWaitingWorker()) return true
    // a session in progress is only left through its own leave confirmation (route guards run
    // before this one), or by moving inside it (same screen): never reload under the player
    if (from.name && from.name === to.name && BUSY_ROUTES.includes(String(from.name))) return true
    // the page is leaving for `to` with the new version: cancel this client-side navigation
    return !reloadTo(to.fullPath)
  })

  // 3. version watch
  async function checkVersion() {
    if (!opts.watchVersion) return
    try {
      const v = await env.fetchVersion()
      if (!v) return
      if (baseline === null) baseline = v
      else if (v !== baseline) {
        pending()
        // fetch the new worker too (a waiting one is applied at the safe moments above)
        if (typeof navigator !== 'undefined' && navigator.serviceWorker)
          navigator.serviceWorker.getRegistration().then((r) => r?.update()).catch(() => undefined)
      }
    } catch {
      /* offline: try again later */
    }
  }
  env.doc.addEventListener('visibilitychange', () => {
    if (env.doc.visibilityState === 'visible') void checkVersion()
    else if ((reloadPending.value || hasWaitingWorker()) && !busy() && !isEditing(env.doc)) reloadTo(String(router.currentRoute.value.fullPath))
  })
  env.setInterval(() => {
    if (env.doc.visibilityState === 'visible') void checkVersion()
  }, VERSION_CHECK_MS)
  void checkVersion()
  return { checkVersion }
}

/** Not used in the Android app: its files ship inside the app. */
export const recoveryWanted = () => !isNativeApp()
