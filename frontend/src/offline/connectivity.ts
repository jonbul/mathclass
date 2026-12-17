import { computed, ref } from 'vue'
import { api, onApiError, onServerReached } from '@/api/client'

/**
 * Offline detection (cycle 41): `navigator.onLine` plus failed requests.
 *
 * - The browser says offline → offline at once.
 * - A request fails at the network level (no answer at all) → we ask GET /api/health once; if
 *   that fails too, the server is unreachable (a captive Wi-Fi, a dead mobile connection that
 *   still says "online"). One lost request on a flaky connection is not enough.
 * - While unreachable, /api/health is retried with a growing pause (5 s → 60 s); any answer from
 *   the server (any request, any status) means we are back.
 * - `onReconnect` listeners run when we go from offline to online (the sync queue uses it).
 */
export const browserOnline = ref(typeof navigator === 'undefined' ? true : navigator.onLine !== false)
export const unreachable = ref(false)
export const isOffline = computed(() => !browserOnline.value || unreachable.value)

export const PROBE_MIN_MS = 5000
export const PROBE_MAX_MS = 60000

/** The pause before probe number `n` (0-based): 5 s, 10 s, 20 s, 40 s, then 60 s. */
export function probeDelay(n: number): number {
  return Math.min(PROBE_MAX_MS, PROBE_MIN_MS * 2 ** Math.max(0, n))
}

export interface ConnectivityEnv {
  win: Pick<Window, 'addEventListener'>
  nav: { onLine?: boolean }
  probe: () => Promise<unknown>
  setTimeout: (fn: () => void, ms: number) => unknown
  clearTimeout: (h: unknown) => void
}

function defaultEnv(): ConnectivityEnv {
  return {
    win: window,
    nav: navigator,
    probe: () => api.health(),
    setTimeout: (fn, ms) => window.setTimeout(fn, ms),
    clearTimeout: (h) => window.clearTimeout(h as number),
  }
}

type Listener = () => void
const reconnectListeners = new Set<Listener>()
/** Called each time the app goes from offline to online. Returns an unsubscribe function. */
export function onReconnect(fn: Listener): () => void {
  reconnectListeners.add(fn)
  return () => reconnectListeners.delete(fn)
}

let installed: { stop: () => void; check: () => Promise<boolean> } | null = null

export function installConnectivity(env: ConnectivityEnv = defaultEnv()) {
  if (installed) return installed
  let probing = false
  let timer: unknown = null
  let attempt = 0
  let wasOffline = isOffline.value
  const offs: (() => void)[] = []

  function settle() {
    const now = isOffline.value
    if (wasOffline && !now) {
      attempt = 0
      reconnectListeners.forEach((l) => {
        try {
          l()
        } catch (e) {
          console.error('[offline] reconnect listener failed', e)
        }
      })
    }
    wasOffline = now
  }
  function schedule() {
    if (timer != null) return
    timer = env.setTimeout(() => {
      timer = null
      void check()
    }, probeDelay(attempt++))
  }
  /** Ask the server; true when it answered. */
  async function check(): Promise<boolean> {
    if (probing) return !unreachable.value
    probing = true
    let ok = false
    try {
      await env.probe()
      ok = true
    } catch (e) {
      // an HTTP error (5xx, 429…) still means the server answered
      const status = (e as { status?: number } | null)?.status
      ok = typeof status === 'number' && status > 0
    } finally {
      probing = false
    }
    unreachable.value = !ok
    if (ok) browserOnline.value = true
    settle()
    if (!ok) schedule()
    return ok
  }

  env.win.addEventListener('online', () => {
    browserOnline.value = true
    // the browser may be wrong: make sure the server answers before syncing
    if (unreachable.value) void check()
    else settle()
  })
  env.win.addEventListener('offline', () => {
    browserOnline.value = false
    settle()
  })
  offs.push(
    onApiError((err) => {
      if (err.code === 'network' && !probing) void check()
    }),
  )
  offs.push(
    onServerReached(() => {
      if (!unreachable.value && browserOnline.value) return
      unreachable.value = false
      browserOnline.value = true
      if (timer != null) {
        env.clearTimeout(timer)
        timer = null
      }
      settle()
    }),
  )
  browserOnline.value = env.nav.onLine !== false
  wasOffline = isOffline.value
  installed = {
    stop: () => offs.forEach((f) => f()),
    check,
  }
  return installed
}

/** Tests only. */
export function _resetConnectivity() {
  installed?.stop()
  installed = null
  reconnectListeners.clear()
  browserOnline.value = true
  unreachable.value = false
}
