/**
 * Cycle 41 — offline practice: the IndexedDB pack store, offline detection, the pack and queue
 * rules, the sync (retries, backoff, cross-tab lock, 404 / rejected results), the offline session
 * (no right / wrong, "Answer saved"), the Learn banner, the sync summary and review, the Profile
 * switch, opening the app offline (saved user, cached lessons, app shell) and the i18n in 5 languages.
 */
import { readFileSync } from 'node:fs'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia, type Pinia } from 'pinia'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
import { defineComponent, type Component } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { ApiError } from '@/api/client'
import type { OfflinePack, OfflineSyncResult, Question } from '@/api/types'
import { idbKv, keyFor, memoryKv, ownerOf, safeKv, setOfflineKv, type OfflineKv } from '@/offline/db'
import {
  _resetConnectivity,
  browserOnline,
  installConnectivity,
  isOffline,
  onReconnect,
  probeDelay,
  unreachable,
} from '@/offline/connectivity'
import {
  applySyncResult,
  bodyOf,
  dropExpired,
  dueBatches,
  failureAction,
  needsRefresh,
  nextRetryAt,
  packSkills,
  playable,
  postpone,
  retryDelay,
  sessionTimes,
  storePack,
  syncUntilOf,
  withSyncLock,
  LEASE_MS,
  PACK_MIN_GAP_MS,
  SYNC_BATCH,
  type QueuedResult,
  type StoredPack,
} from '@/offline/queue'
import { summaryLines, summaryXp } from '@/offline/summary'
import { useOfflineStore, ENABLED_KEY } from '@/stores/offline'
import { readUserSnapshot, userSnapshot } from '@/offline/snapshot'
import { useAuthStore } from '@/stores/auth'
import { useLessonsStore } from '@/stores/lessons'
import { BUSY_ROUTES } from '@/pwa/recovery'
import OfflinePracticeView from '@/views/OfflinePracticeView.vue'
import OfflineReviewView from '@/views/OfflineReviewView.vue'
import OfflineBanner from '@/components/OfflineBanner.vue'
import OfflineSyncToast from '@/components/OfflineSyncToast.vue'
import OfflineSettingsCard from '@/components/OfflineSettingsCard.vue'
import { mockMatchMedia, routeFetch, user, type Call, type Route } from './helpers'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const HOUR = 60 * 60 * 1000
const DAY = 24 * HOUR
// The real clock: with a fixed date the test packs expire some day and the tests start to fail.
const NOW = Math.floor(Date.now() / 1000) * 1000

function q(i: number, over: Partial<Question> = {}): Question {
  return { id: `q${i}`, index: i, kind: 'numeric', prompt: { en: 'Work it out', es: 'x', eu: 'x', ca: 'x', gl: 'x' }, expression: `${i} + 1 = ?`, choices: null, input: 'integer', ...over } as Question
}
const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
function rawPack(over: Partial<OfflinePack> = {}): OfflinePack {
  return {
    pack_id: 'p1',
    issued_at: new Date(NOW).toISOString(),
    expires_at: new Date(NOW + 7 * DAY).toISOString(),
    sync_until: new Date(NOW + 14 * DAY).toISOString(),
    min_ms_per_answer: 1000,
    sessions: [
      { offline_session_id: 's1', skill_id: 8, total: 2, signature: 'sig1', questions: [q(1), q(0)] },
      { offline_session_id: 's2', skill_id: 8, total: 2, signature: 'sig2', questions: [q(0), q(1)] },
      { offline_session_id: 's3', skill_id: 9, total: 2, signature: 'sig3', questions: [q(0), q(1)] },
    ],
    ...over,
  }
}
const titles = (id: number) => (id === 8 ? { title: L('Fractions'), world_key: 'fractions_decimals' } : id === 9 ? { title: L('Decimals'), world_key: 'fractions_decimals' } : null)
const stored = (over: Partial<OfflinePack> = {}, at = NOW) => storePack(rawPack(over), 1, at, titles)
function queued(id: string, over: Partial<QueuedResult> = {}): QueuedResult {
  return {
    offline_session_id: id,
    signature: `sig-${id}`,
    pack_id: 'p1',
    skill_id: 8,
    sync_until: new Date(NOW + 14 * DAY).toISOString(),
    started_at: new Date(NOW - 60000).toISOString(),
    finished_at: new Date(NOW).toISOString(),
    answers: [{ question_id: 'q0', answer: '1' }],
    questions: [q(0), q(1)],
    attempts: 0,
    next_at: 0,
    ...over,
  }
}
const finish = (over: Record<string, unknown> = {}) => ({
  kind: 'practice', correct_count: 8, total: 10, stars: 2, xp_gained: 40, total_xp: 140, level: 2, level_up: false, streak_days: 3,
  unlocked_skill_ids: [], new_badges: [], new_record: false, ...over,
})

// ---------------------------------------------------------------- fake IndexedDB (subset)
function fakeIdb(): IDBFactory & { data: Map<string, unknown>; opens: number } {
  const data = new Map<string, unknown>()
  let created = false
  const later = (fn: () => void) => setTimeout(fn, 0)
  function request<T>(fn: () => T) {
    const req: { result?: T; error?: unknown; onsuccess?: () => void; onerror?: () => void } = {}
    later(() => {
      req.result = fn()
      req.onsuccess?.()
    })
    return req
  }
  const store = {
    get: (k: string) => request(() => structuredClone(data.get(k))),
    put: (v: unknown, k: string) => request(() => void data.set(k, structuredClone(v))),
    delete: (k: string) => request(() => void data.delete(k)),
    getAllKeys: () => request(() => [...data.keys()]),
    clear: () => request(() => data.clear()),
  }
  const db = {
    objectStoreNames: { contains: () => created },
    createObjectStore: () => {
      created = true
    },
    transaction: () => {
      const tx: { oncomplete?: () => void; objectStore: () => typeof store } = { objectStore: () => store }
      setTimeout(() => tx.oncomplete?.(), 5)
      return tx
    },
  }
  const f = {
    data,
    opens: 0,
    open() {
      f.opens++
      const req: { result?: unknown; onupgradeneeded?: () => void; onsuccess?: () => void } = {}
      later(() => {
        req.result = db
        if (!created) req.onupgradeneeded?.()
        req.onsuccess?.()
      })
      return req
    },
  }
  return f as unknown as IDBFactory & { data: Map<string, unknown>; opens: number }
}

// ---------------------------------------------------------------- mounting
const Dummy = defineComponent({ template: '<div class="dummy" />' })
let wrapper: VueWrapper | null = null
let router: Router
let pinia: Pinia

function freshPinia() {
  pinia = createPinia()
  setActivePinia(pinia)
  return pinia
}

const Shell = defineComponent({ template: '<RouterView />' })

async function mountIt(comp: Component, routes: Route[], opts: { path?: string; props?: Record<string, unknown> } = {}): Promise<{ w: VueWrapper; calls: Call[] }> {
  const calls = routeFetch(routes)
  const routed = comp === OfflinePracticeView
  router = createRouter({
    history: createMemoryHistory(),
    routes: [
      ...(routed ? [{ path: '/practice/:skillId(\\d+)/offline', name: 'offline-practice', component: comp, props: (r: { params: Record<string, unknown> }) => ({ skillId: Number(r.params.skillId) }) }] : []),
      { path: '/', component: Dummy },
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/profile', name: 'profile', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      ...(routed ? [] : [{ path: '/practice/:skillId(\\d+)/offline', name: 'offline-practice', component: Dummy }]),
      { path: '/offline/review', name: 'offline-review', component: Dummy },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: Dummy },
      { path: '/:p(.*)*', component: Dummy },
    ],
  })
  router.push(opts.path ?? '/')
  await router.isReady()
  wrapper = mount(routed ? Shell : comp, { props: routed ? undefined : opts.props, global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { w: wrapper, calls }
}

/** A signed-in user with a pack (and optionally a queue) already on the device. */
async function withPack(opts: { queue?: QueuedResult[]; pack?: StoredPack | null } = {}) {
  const kv = memoryKv()
  setOfflineKv(kv)
  freshPinia()
  if (opts.pack !== null) await kv.set(keyFor.pack(1), opts.pack ?? stored({}, Date.now()))
  if (opts.queue) await kv.set(keyFor.queue(1), opts.queue)
  const u = user() as never
  useAuthStore().setUser(u)
  const off = useOfflineStore()
  await off.start(u)
  return { kv, off }
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
  vi.stubGlobal('scrollTo', vi.fn())
  _resetConnectivity()
  setOfflineKv(memoryKv())
  freshPinia()
})
afterEach(async () => {
  wrapper?.unmount()
  wrapper = null
  try {
    await useOfflineStore(pinia).forget()
  } catch {
    /* ignore */
  }
  _resetConnectivity()
  vi.useRealTimers()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- IndexedDB store
describe('offline store on the device (IndexedDB)', () => {
  it('keeps values per key in IndexedDB: set, get, keys, delete, clear (one database, one store)', async () => {
    const f = fakeIdb()
    const kv = idbKv(f)
    expect(await kv.get('u1:pack')).toBeUndefined()
    await kv.set('u1:pack', { a: 1 })
    await kv.set('u2:pack', { b: 2 })
    expect(await kv.get('u1:pack')).toEqual({ a: 1 })
    expect((await kv.keys()).sort()).toEqual(['u1:pack', 'u2:pack'])
    await kv.del('u2:pack')
    expect(await kv.keys()).toEqual(['u1:pack'])
    await kv.clear()
    expect(await kv.keys()).toEqual([])
    expect(f.opens).toBe(1) // opened once, reused
  })
  it('stores copies (no shared references), like IndexedDB', async () => {
    const kv = memoryKv()
    const v = { list: [1] }
    await kv.set('k', v)
    v.list.push(2)
    const got = await kv.get<{ list: number[] }>('k')
    expect(got).toEqual({ list: [1] })
    got!.list.push(3)
    expect(await kv.get('k')).toEqual({ list: [1] })
  })
  it('falls back to memory for good when IndexedDB fails (private mode, quota)', async () => {
    const broken: OfflineKv = {
      get: vi.fn(async () => {
        throw new Error('blocked')
      }),
      set: vi.fn(async () => {
        throw new Error('blocked')
      }),
      del: vi.fn(),
      keys: vi.fn(),
      clear: vi.fn(),
    }
    vi.spyOn(console, 'warn').mockImplementation(() => undefined)
    const kv = safeKv(broken)
    await kv.set('a', 1)
    expect(await kv.get('a')).toBe(1)
    expect(broken.set).toHaveBeenCalledTimes(1)
    expect(broken.get).not.toHaveBeenCalled()
    expect(await safeKv(null).get('x')).toBeUndefined()
  })
  it('keys belong to a user (another account’s data is recognised)', () => {
    expect(keyFor.pack(7)).toBe('u7:pack')
    expect(ownerOf(keyFor.queue(12))).toBe(12)
    expect(ownerOf(keyFor.lessons(3))).toBe(3)
    expect(ownerOf(keyFor.user)).toBeNull()
  })
})

// ---------------------------------------------------------------- offline detection
describe('offline detection', () => {
  function env(probe: () => Promise<unknown>) {
    const handlers: Record<string, () => void> = {}
    const timers: { fn: () => void; ms: number }[] = []
    return {
      handlers,
      timers,
      env: {
        win: { addEventListener: (n: string, h: () => void) => (handlers[n] = h) } as unknown as Window,
        nav: { onLine: true },
        probe,
        setTimeout: (fn: () => void, ms: number) => timers.push({ fn, ms }),
        clearTimeout: () => undefined,
      },
    }
  }
  it('probes with a growing pause: 5 s, 10 s, 20 s, 40 s, then 60 s', () => {
    expect([0, 1, 2, 3, 4, 9].map(probeDelay)).toEqual([5000, 10000, 20000, 40000, 60000, 60000])
  })
  it('the browser’s offline / online events switch it at once; reconnecting runs the listeners', async () => {
    const e = env(async () => ({}))
    installConnectivity(e.env)
    const back = vi.fn()
    onReconnect(back)
    expect(isOffline.value).toBe(false)
    e.handlers.offline()
    expect(isOffline.value).toBe(true)
    e.handlers.online()
    expect(isOffline.value).toBe(false)
    expect(back).toHaveBeenCalledTimes(1)
  })
  it('a failed request alone is not enough: /api/health is asked first; both failing → offline, retried later', async () => {
    let up = false
    const probe = vi.fn(async () => {
      if (!up) throw new ApiError('network', 0)
      return {}
    })
    const e = env(probe)
    const c = installConnectivity(e.env)
    expect(await c.check()).toBe(false)
    expect(unreachable.value).toBe(true)
    expect(isOffline.value).toBe(true)
    expect(e.timers.map((t) => t.ms)).toEqual([5000])
    const back = vi.fn()
    onReconnect(back)
    up = true
    e.timers[0].fn()
    await flushPromises()
    expect(isOffline.value).toBe(false)
    expect(back).toHaveBeenCalledTimes(1)
  })
  it('an HTTP error from the server still means online (the server answered)', async () => {
    const e = env(async () => {
      throw new ApiError('internal', 502)
    })
    const c = installConnectivity(e.env)
    expect(await c.check()).toBe(true)
    expect(isOffline.value).toBe(false)
  })
  it('any API answer ends the offline state (no wait for the next probe)', async () => {
    const e = env(async () => {
      throw new ApiError('network', 0)
    })
    const c = installConnectivity(e.env)
    await c.check()
    expect(isOffline.value).toBe(true)
    routeFetch([{ path: '/health', body: { ok: true } }])
    const { api } = await import('@/api/client')
    await api.health()
    expect(isOffline.value).toBe(false)
    expect(browserOnline.value).toBe(true)
  })
  it('a network error on any request triggers the probe', async () => {
    const probe = vi.fn(async () => {
      throw new ApiError('network', 0)
    })
    installConnectivity(env(probe).env)
    vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('Failed to fetch'))))
    const { api } = await import('@/api/client')
    await api.curriculum().catch(() => null)
    await flushPromises()
    expect(probe).toHaveBeenCalledTimes(1)
    expect(isOffline.value).toBe(true)
  })
})

// ---------------------------------------------------------------- pack & queue rules
describe('offline pack and queue rules', () => {
  it('stores the pack with skill names from the curriculum, questions in order, broken sessions left out', () => {
    const p = storePack(
      rawPack({ sessions: [...rawPack().sessions, { offline_session_id: 'bad', skill_id: 8, signature: 'x', questions: [] } as never] }),
      1,
      NOW,
      titles,
    )
    expect(p.sessions.map((s) => s.offline_session_id)).toEqual(['s1', 's2', 's3'])
    expect(p.sessions[0].questions.map((x) => x.index)).toEqual([0, 1])
    expect(p.skills[8].title!.en).toBe('Fractions')
    expect(p.user_id).toBe(1)
    expect(p.fetched_at).toBe(NOW)
  })
  it('the pack carries no answers: what is stored is what the server sent (no answer fields added)', () => {
    const p = stored()
    for (const s of p.sessions) for (const x of s.questions) expect(Object.keys(x)).not.toEqual(expect.arrayContaining(['answer']))
  })
  it('sync_until defaults to expires_at + 7 days', () => {
    expect(syncUntilOf({ expires_at: '2026-12-24T10:00:00.000Z' })).toBe('2026-12-31T10:00:00.000Z')
    expect(syncUntilOf({ expires_at: 'x', sync_until: '2027-01-01T00:00:00Z' })).toBe('2027-01-01T00:00:00Z')
  })
  it('playable sessions: not played on this device, pack not expired; counts per skill', () => {
    const p = stored()
    expect(playable(p, [], NOW).length).toBe(3)
    expect(playable(p, [queued('s1')], NOW).map((s) => s.offline_session_id)).toEqual(['s2', 's3'])
    expect(packSkills(p, [queued('s1'), queued('s2')], NOW)).toEqual([
      { skill_id: 8, left: 0 },
      { skill_id: 9, left: 1 },
    ])
    expect(playable(p, [], NOW + 8 * DAY)).toEqual([])
    expect(playable(null, [], NOW)).toEqual([])
  })
  it('refresh: none / a day old / expiring / a skill ran out / after an online session; never with a queue or twice in 2 min', () => {
    const p = stored()
    const base = { queue: [] as QueuedResult[], now: NOW + 10 * 60 * 1000, lastAttempt: 0 }
    expect(needsRefresh({ ...base, pack: null })).toBe(true)
    expect(needsRefresh({ ...base, pack: p })).toBe(false)
    expect(needsRefresh({ ...base, pack: p, afterSession: true })).toBe(true)
    expect(needsRefresh({ ...base, pack: p, now: NOW + DAY })).toBe(true)
    expect(needsRefresh({ ...base, pack: stored({ expires_at: new Date(NOW + 12 * HOUR).toISOString() }) })).toBe(true)
    const ranOut = { ...p, sessions: p.sessions.filter((s) => s.offline_session_id === 's3') }
    expect(needsRefresh({ ...base, pack: { ...ranOut, sessions: [...ranOut.sessions] }, queue: [] })).toBe(false)
    expect(needsRefresh({ ...base, pack: p, queue: [queued('s3')] })).toBe(false) // sync first
    expect(needsRefresh({ ...base, pack: null, lastAttempt: base.now - PACK_MIN_GAP_MS + 1 })).toBe(false)
  })
  it('a skill with every session played asks for a new pack (once the queue is synced)', () => {
    const p = stored()
    const played = [queued('s1'), queued('s2')]
    expect(packSkills(p, played, NOW).find((s) => s.skill_id === 8)!.left).toBe(0)
    expect(needsRefresh({ pack: p, queue: played, now: NOW + HOUR, lastAttempt: 0 })).toBe(false)
  })
  it('batches: due items only (unless forced), one request per pack, at most 9 results each', () => {
    const many = Array.from({ length: 11 }, (_, i) => queued(`a${i}`))
    const other = queued('b', { pack_id: 'p2' })
    const later = queued('c', { next_at: NOW + 1000 })
    const b = dueBatches([...many, other, later], NOW)
    expect(b.map((x) => [x.pack_id, x.items.length])).toEqual([
      ['p1', SYNC_BATCH],
      ['p1', 2],
      ['p2', 1],
    ])
    expect(dueBatches([later], NOW)).toEqual([])
    expect(dueBatches([later], NOW, true)[0].items).toHaveLength(1)
  })
  it('the request body: id, signature unchanged, times, and the answers (empty ones left out)', () => {
    const body = bodyOf([queued('s1', { answers: [{ question_id: 'q0', answer: '5' }, { question_id: 'q1', answer: '' }] })])
    expect(body).toEqual([
      {
        offline_session_id: 's1',
        signature: 'sig-s1',
        started_at: new Date(NOW - 60000).toISOString(),
        finished_at: new Date(NOW).toISOString(),
        answers: [{ question_id: 'q0', answer: '5' }],
      },
    ])
  })
  it('times are the device’s own (never adjusted to pass the server’s timing check)', () => {
    expect(sessionTimes(NOW, NOW + 500)).toEqual({ started_at: new Date(NOW).toISOString(), finished_at: new Date(NOW + 500).toISOString() })
    expect(sessionTimes(NOW, NOW - 5).finished_at).toBe(new Date(NOW).toISOString())
  })
  it('retries with backoff: 5 s, 15 s, 45 s… capped at 10 min', () => {
    expect([1, 2, 3, 4, 10].map(retryDelay)).toEqual([5000, 15000, 45000, 135000, 600000])
    const p = postpone([queued('s1', { attempts: 1 })], NOW)
    expect(p[0].attempts).toBe(2)
    expect(p[0].next_at).toBe(NOW + 15000)
    expect(nextRetryAt([queued('a', { next_at: 9 }), queued('b', { next_at: 4 })])).toBe(4)
    expect(nextRetryAt([])).toBeNull()
  })
  it('what to do after a failed request: retry on network / server / rate limit / login; drop on 404 or 400', () => {
    expect(failureAction(new ApiError('network', 0))).toBe('retry')
    expect(failureAction(new ApiError('internal', 500))).toBe('retry')
    expect(failureAction(new ApiError('rate_limited', 429))).toBe('retry')
    expect(failureAction(new ApiError('unauthorized', 401))).toBe('retry')
    expect(failureAction(new TypeError('x'))).toBe('retry')
    expect(failureAction(new ApiError('not_found', 404))).toBe('drop')
    expect(failureAction(new ApiError('validation_error', 400))).toBe('drop')
  })
  it('applies the answer: credited → summary; rejected → dropped; not mentioned → kept', () => {
    const r: OfflineSyncResult = {
      results: [
        { offline_session_id: 's1', status: 'credited', session_id: 'ps1', skill_id: 8, credited_at: 'x', backdated: true, result: finish() as never },
        { offline_session_id: 's2', status: 'rejected', error: 'already_synced', session_id: 'old' },
      ],
    }
    const out = applySyncResult([queued('s1'), queued('s2'), queued('s3')], r, (id) => titles(id)?.title ?? null)
    expect(out.synced).toHaveLength(1)
    expect(out.synced[0]).toMatchObject({ session_id: 'ps1', correct: 8, total: 10, stars: 2, xp: 40 })
    expect(out.synced[0].title!.en).toBe('Fractions')
    expect(out.rejected.map((x) => x.error)).toEqual(['already_synced'])
    expect(out.keep.map((x) => x.offline_session_id)).toEqual(['s3'])
  })
  it('drops queued sessions past their sync_until (the server would refuse them)', () => {
    const out = dropExpired([queued('a'), queued('b', { sync_until: new Date(NOW - 1).toISOString() })], NOW)
    expect(out.queue.map((x) => x.offline_session_id)).toEqual(['a'])
    expect(out.dropped).toBe(1)
  })
})

// ---------------------------------------------------------------- cross-tab lock
describe('sync lock (safe across tabs)', () => {
  function storage() {
    const m = new Map<string, string>()
    return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v), removeItem: (k: string) => void m.delete(k), m }
  }
  it('Web Locks: runs only when the lock is free (ifAvailable), else null', async () => {
    let held = false
    const locks = {
      request: vi.fn(async (_n: string, o: { ifAvailable: boolean }, cb: (l: unknown) => Promise<unknown>) => {
        expect(o.ifAvailable).toBe(true)
        if (held) return cb(null)
        held = true
        try {
          return await cb({})
        } finally {
          held = false
        }
      }),
    }
    const envA = { locks, now: () => NOW, tabId: 'A' }
    let inner: Promise<unknown> | null = null
    const a = withSyncLock(envA, async () => {
      inner = withSyncLock({ ...envA, tabId: 'B' }, async () => 'B ran')
      return 'A ran'
    })
    expect(await a).toBe('A ran')
    expect(await inner).toBeNull()
  })
  it('localStorage lease: another tab’s live lease blocks; an expired one does not; released after', async () => {
    const st = storage()
    const fn = vi.fn(async () => 'ok')
    st.setItem('mc_offline_sync_lease', JSON.stringify({ tab: 'other', until: NOW + 1000 }))
    expect(await withSyncLock({ storage: st, now: () => NOW, tabId: 'me' }, fn)).toBeNull()
    expect(fn).not.toHaveBeenCalled()
    expect(await withSyncLock({ storage: st, now: () => NOW + 2000, tabId: 'me' }, fn)).toBe('ok')
    expect(st.m.has('mc_offline_sync_lease')).toBe(false)
    expect(LEASE_MS).toBe(60000)
  })
})

// ---------------------------------------------------------------- the store
describe('offline store (pack, queue, sync)', () => {
  const pathPack = '/offline/pack'
  it('downloads the pack in the background when there is none, with lessons, under the user’s key', async () => {
    const kv = memoryKv()
    setOfflineKv(kv)
    freshPinia()
    const calls = routeFetch([
      { path: '/curriculum', body: { worlds: [{ id: 1, key: 'fractions_decimals', order: 1, title: L('W'), unlocked: true, skills: [{ id: 8, key: 'frac', order: 1, title: L('Fractions'), unlocked: true, stars: 0 }] }] } },
      { method: 'POST', path: pathPack, body: rawPack() },
      { path: /\/skills\/\d+\/lesson/, body: { lesson: { skill_id: 8, title: L('Fractions lesson') } } },
    ])
    const off = useOfflineStore()
    await off.start(user() as never)
    await off.refreshPack()
    expect(calls.filter((c) => c.path === pathPack)).toHaveLength(1)
    expect(off.sessionsLeft).toBe(3)
    expect(off.skills.map((s) => [s.skill_id, s.left])).toEqual([
      [8, 2],
      [9, 1],
    ])
    expect((await kv.get<StoredPack>(keyFor.pack(1)))!.pack_id).toBe('p1')
    expect(await off.cachedLesson(8)).toMatchObject({ skill_id: 8 })
    // saving lessons for offline is a prefetch: it never "opens" the skill (New badge stays)
    const lessonCalls = calls.filter((c) => /\/skills\/\d+\/lesson/.test(c.path))
    expect(lessonCalls.length).toBeGreaterThan(0)
    for (const c of lessonCalls) expect(c.path).toMatch(/\/lesson\?prefetch=1$/)
    // fresh: not asked again
    await off.refreshPack()
    expect(calls.filter((c) => c.path === pathPack)).toHaveLength(1)
  })
  it('respects the switch: off → no download, the pack and lessons are deleted; on again → downloads', async () => {
    const { kv, off } = await withPack()
    await kv.set(keyFor.lessons(1), { 8: {} })
    const calls = routeFetch([{ method: 'POST', path: pathPack, body: rawPack({ pack_id: 'p9' }) }])
    await off.setEnabled(false)
    expect(localStorage.getItem(ENABLED_KEY)).toBe('off')
    expect(off.pack).toBeNull()
    expect(await kv.get(keyFor.pack(1))).toBeUndefined()
    expect(await kv.get(keyFor.lessons(1))).toBeUndefined()
    await off.refreshPack({ force: true })
    expect(calls).toHaveLength(0)
    await off.setEnabled(true)
    expect(calls.filter((c) => c.path === pathPack)).toHaveLength(1)
    expect(off.pack!.pack_id).toBe('p9')
  })
  it('offline: never downloads', async () => {
    const { off } = await withPack({ pack: null })
    const calls = routeFetch([])
    browserOnline.value = false
    await off.refreshPack({ force: true })
    expect(calls).toHaveLength(0)
  })
  it('one pack per user: another account’s data is removed when a user starts', async () => {
    const kv = memoryKv()
    setOfflineKv(kv)
    await kv.set(keyFor.pack(2), stored())
    await kv.set(keyFor.queue(2), [queued('x')])
    freshPinia()
    await useOfflineStore().start(user() as never)
    expect(await kv.keys()).not.toContain(keyFor.pack(2))
    expect(await kv.keys()).not.toContain(keyFor.queue(2))
    expect((await readUserSnapshot())!.id).toBe(1)
  })
  it('logout wipes everything on the device (after a last sync when online)', async () => {
    const { kv } = await withPack({ queue: [queued('s1')] })
    const calls = routeFetch([
      { method: 'POST', path: '/offline/sync', body: { results: [{ offline_session_id: 's1', status: 'credited', session_id: 'ps', result: finish() }] } },
      { path: '/auth/me', body: { user: user() } },
      { method: 'POST', path: '/auth/logout', status: 204 },
    ])
    await useAuthStore().logout()
    expect(calls.map((c) => c.path)).toEqual(expect.arrayContaining(['/offline/sync', '/auth/logout']))
    expect(await kv.keys()).toEqual([])
    expect(useOfflineStore().pack).toBeNull()
  })
  it('saving a finished session queues it and syncs at once when online; the summary toast opens', async () => {
    const { kv, off } = await withPack()
    const calls = routeFetch([
      { method: 'POST', path: '/offline/sync', body: { results: [{ offline_session_id: 's1', status: 'credited', session_id: 'ps1', skill_id: 8, result: finish() }] } },
      { path: '/auth/me', body: { user: user({ xp: 140 }) } },
    ])
    browserOnline.value = false // play offline
    const s = off.nextSession(8)!
    await off.saveResult(s, [{ question_id: 'q0', answer: '1' }], NOW - 30000, NOW)
    expect(off.pending).toBe(1)
    expect(off.nextSession(8)!.offline_session_id).toBe('s2')
    expect(calls).toHaveLength(0)
    browserOnline.value = true
    const sum = await off.sync({ force: true })
    const post = calls.find((c) => c.path === '/offline/sync')!
    expect(post.body).toMatchObject({ pack_id: 'p1', results: [{ offline_session_id: 's1', signature: 'sig1', answers: [{ question_id: 'q0', answer: '1' }] }] })
    expect(sum!.sessions[0]).toMatchObject({ correct: 8, total: 10, stars: 2, xp: 40, session_id: 'ps1' })
    expect(off.pending).toBe(0)
    expect(off.toastOpen).toBe(true)
    expect(await kv.get(keyFor.queue(1))).toEqual([])
    expect(useAuthStore().user!.xp).toBe(140) // the account is re-read: stars and XP on screen
  })
  it('a network failure keeps the results and retries later with backoff; a second sync before then sends nothing', async () => {
    const { off } = await withPack({ queue: [queued('s1')] })
    vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('Failed to fetch'))))
    expect(await off.sync()).toBeNull()
    expect(off.queue[0].attempts).toBe(1)
    expect(off.queue[0].next_at).toBeGreaterThan(Date.now())
    const calls = routeFetch([])
    await off.sync()
    expect(calls).toHaveLength(0)
  })
  it('a 404 for the pack (unknown / purged) drops its results; rejected results are dropped and counted', async () => {
    const { off } = await withPack({ queue: [queued('a', { pack_id: 'gone' }), queued('b')] })
    vi.stubGlobal(
      'fetch',
      vi.fn(async (_u: string, init: RequestInit) => {
        const body = JSON.parse(String(init.body))
        if (body.pack_id === 'gone') return new Response(JSON.stringify({ error: 'not_found' }), { status: 404 })
        return new Response(JSON.stringify({ results: [{ offline_session_id: 'b', status: 'rejected', error: 'expired' }] }), { status: 200 })
      }),
    )
    const s = await off.sync()
    expect(s).toMatchObject({ sessions: [], rejected: 2 })
    expect(off.queue).toEqual([])
    expect(off.toastOpen).toBe(false)
    // nothing credited: the player is still told why the waiting sessions are gone
    expect(off.rejectedNotice).toBe(2)
    // another account signing in on this device never sees it
    await off.start(user({ id: 2 }) as never)
    expect(off.rejectedNotice).toBe(0)
  })
  it('already_synced (the first answer got lost): the session was counted, so no "not counted" notice', async () => {
    const { off } = await withPack({ queue: [queued('a'), queued('b')] })
    const refused = (id: string, error: string) => ({ offline_session_id: id, status: 'rejected', error })
    routeFetch([{ method: 'POST', path: '/offline/sync', body: { results: [refused('a', 'already_synced'), refused('b', 'already_synced')] } }])
    await off.sync()
    expect(off.queue).toEqual([])
    expect(off.rejectedNotice).toBe(0)
  })
  it('already_synced next to a refused one: only the refused one is in the notice', async () => {
    const { off } = await withPack({ queue: [queued('a'), queued('b')] })
    const refused = (id: string, error: string) => ({ offline_session_id: id, status: 'rejected', error })
    routeFetch([{ method: 'POST', path: '/offline/sync', body: { results: [refused('a', 'already_synced'), refused('b', 'implausible_timing')] } }])
    await off.sync()
    expect(off.rejectedNotice).toBe(1)
  })
  it('another tab holding the sync lock: this tab sends nothing', async () => {
    const { off } = await withPack({ queue: [queued('s1')] })
    localStorage.setItem('mc_offline_sync_lease', JSON.stringify({ tab: 'other-tab', until: Date.now() + 30000 }))
    const calls = routeFetch([])
    expect(await off.sync({ force: true })).toBeNull()
    expect(calls).toHaveLength(0)
    expect(off.pending).toBe(1)
  })
  it('never queues the same session twice (two tabs finishing the same one)', async () => {
    const { off } = await withPack()
    browserOnline.value = false
    const s = off.nextSession(8)!
    await off.saveResult(s, [], NOW, NOW)
    await off.saveResult(s, [], NOW, NOW)
    expect(off.pending).toBe(1)
  })
  it('does not download a new pack while results wait to be synced (the server keeps 5 packs)', async () => {
    const { off } = await withPack({ pack: null, queue: [queued('s1')] })
    const calls = routeFetch([])
    await off.refreshPack({ force: true })
    expect(calls).toHaveLength(0)
  })
})

// ---------------------------------------------------------------- opening offline
describe('opening the app with no connection', () => {
  it('the auth store uses the user saved on the device when /auth/me cannot be reached (not on a 401)', async () => {
    const kv = memoryKv()
    setOfflineKv(kv)
    await kv.set(keyFor.user, userSnapshot(user({ username: 'saved' }) as never))
    vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('Failed to fetch'))))
    freshPinia()
    const auth = useAuthStore()
    await auth.init()
    expect(auth.user!.username).toBe('saved')
    expect(auth.offlineSession).toBe(true)

    freshPinia()
    routeFetch([{ path: '/auth/me', status: 401, body: { error: 'unauthorized' } }])
    const auth2 = useAuthStore()
    await auth2.init()
    expect(auth2.user).toBeNull()
  })
  it('the saved user has only the fields needed to open the app', () => {
    const snap = userSnapshot(user({ incoming_friend_requests: 3, weekly_progress: { n: 1 } }) as never)
    expect(snap).not.toHaveProperty('incoming_friend_requests')
    expect(snap).not.toHaveProperty('weekly_progress')
    expect(snap.username).toBe('ana')
  })
  it('lessons come from the offline copy when the network fails', async () => {
    const { kv } = await withPack()
    await kv.set(keyFor.lessons(1), { 8: { skill_id: 8, title: L('Saved lesson'), steps: [] } })
    vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('Failed to fetch'))))
    const lesson = await useLessonsStore().load(8)
    expect(lesson.title.en).toBe('Saved lesson')
    await expect(useLessonsStore().load(9)).rejects.toBeInstanceOf(ApiError)
  })
  it('the service worker serves the app shell to navigations with no connection', () => {
    const sw = read('../pwa/sw.js')
    expect(sw).toContain("var SHELL_URL = '/index.html'")
    expect(sw).toMatch(/cacheMatch\(SHELL_URL\)/)
  })
  it('an offline session is never interrupted by a pending reload', () => {
    expect(BUSY_ROUTES).toContain('offline-practice')
  })
})

// ---------------------------------------------------------------- the offline session
describe('offline session (no feedback per question)', () => {
  it('plays a session: "Answer saved" after each answer, no right/wrong, then "Saved – we’ll check…"', async () => {
    const { off } = await withPack()
    browserOnline.value = false
    const { w, calls } = await mountIt(OfflinePracticeView, [], { path: '/practice/8/offline', props: { skillId: 8 } })
    expect(w.find('[data-testid="offline-pill"]').text()).toBe('Offline')
    expect(w.text()).toContain('Fractions')
    for (let i = 0; i < 2; i++) {
      const input = w.find('input.answer-input')
      await input.setValue(String(i + 1))
      await w.find('form.answer-form').trigger('submit')
      await flushPromises()
      const saved = w.find('[data-testid="offline-saved"]')
      expect(saved.text()).toContain('Answer saved')
      // nothing says right or wrong
      expect(w.find('.qcard.ok').exists()).toBe(false)
      expect(w.find('.qcard.bad').exists()).toBe(false)
      expect(w.text()).not.toMatch(/Correct answer|Not quite|Incorrect/i)
      await w.find('[data-testid="offline-next"]').trigger('click')
      await flushPromises()
    }
    const done = w.find('[data-testid="offline-done"]')
    expect(done.text()).toContain('Saved. We’ll check your answers when you’re back online.')
    expect(done.text()).toContain('2 of 2 questions answered')
    expect(off.pending).toBe(1)
    expect(off.queue[0]).toMatchObject({ offline_session_id: 's1', signature: 'sig1', pack_id: 'p1' })
    expect(off.queue[0].answers).toEqual([
      { question_id: 'q0', answer: '1' },
      { question_id: 'q1', answer: '2' },
    ])
    expect(calls).toHaveLength(0) // nothing went to the network
    // another session of the same skill is still there
    expect(w.find('[data-testid="offline-again"]').exists()).toBe(true)
  })
  it('choice questions: the chosen button is not marked right or wrong', async () => {
    const p = stored()
    p.sessions[0].questions = [q(0, { kind: 'choice', choices: ['3', '4', '5'], input: null })]
    await withPack({ pack: p })
    browserOnline.value = false
    const { w } = await mountIt(OfflinePracticeView, [], { path: '/practice/8/offline', props: { skillId: 8 } })
    await w.findAll('button.choice')[1].trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="offline-saved"]').exists()).toBe(true)
    expect(w.findAll('button.choice.right, button.choice.wrong')).toHaveLength(0)
  })
  it('a skill not in the pack, or with every session played: explained, no session', async () => {
    await withPack({ queue: [queued('s3', { skill_id: 9 })] })
    browserOnline.value = false
    const a = await mountIt(OfflinePracticeView, [], { path: '/practice/5/offline', props: { skillId: 5 } })
    expect(a.w.find('[data-testid="offline-none"]').text()).toContain('isn’t saved for offline')
    a.w.unmount()
    const b = await mountIt(OfflinePracticeView, [], { path: '/practice/9/offline', props: { skillId: 9 } })
    expect(b.w.find('[data-testid="offline-none"]').text()).toContain('every offline session of this skill')
  })
  it('leaving midway asks first', async () => {
    await withPack()
    browserOnline.value = false
    const { w } = await mountIt(OfflinePracticeView, [], { path: '/practice/8/offline', props: { skillId: 8 } })
    await w.find('input.answer-input').setValue('4')
    await w.find('form.answer-form').trigger('submit')
    await flushPromises()
    await w.find('button.quit').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('offline-practice')
    expect(document.body.textContent).toContain('This offline session will not be saved.')
  })
})

// ---------------------------------------------------------------- Learn banner
describe('Learn: offline banner', () => {
  it('offline: "You’re offline", a "Practise offline" link per packed skill, played-out skills disabled with why', async () => {
    await withPack({ queue: [queued('s3', { skill_id: 9 })] })
    browserOnline.value = false
    const { w } = await mountIt(OfflineBanner, [])
    const b = w.find('[data-testid="offline-banner"]')
    expect(b.find('h2').text()).toBe('You’re offline')
    const links = b.findAll('[data-testid="offline-practise"]')
    expect(links).toHaveLength(1)
    expect(links[0].attributes('href')).toBe('/practice/8/offline')
    expect(links[0].attributes('aria-label')).toBe('Practise offline: Fractions')
    const dis = b.find('button[disabled]')
    expect(dis.text()).toBe('All played')
    expect(b.text()).toContain('every offline session of this skill')
    expect(b.text()).toContain('Other skills need a connection.')
    expect(b.find('[data-testid="offline-pending"]').text()).toContain('1 session waiting to be checked')
  })
  it('online with nothing queued: hidden; with results queued: "Checking…"', async () => {
    await withPack()
    const a = await mountIt(OfflineBanner, [])
    expect(a.w.find('[data-testid="offline-banner"]').exists()).toBe(false)
    a.w.unmount()
    await withPack({ queue: [queued('s1')] })
    const b = await mountIt(OfflineBanner, [])
    expect(b.w.find('h2').text()).toBe('Checking your offline answers…')
  })
  it('offline with no pack, or the switch off: says so', async () => {
    await withPack({ pack: null })
    browserOnline.value = false
    const a = await mountIt(OfflineBanner, [])
    expect(a.w.find('[data-testid="offline-empty"]').exists()).toBe(true)
    a.w.unmount()
    localStorage.setItem(ENABLED_KEY, 'off')
    await withPack({ pack: null })
    const b = await mountIt(OfflineBanner, [])
    expect(b.w.text()).toContain('Offline practice is off')
  })
  it('is on the Learn page; the map error is hidden while offline', () => {
    const v = read('../src/views/LearnView.vue')
    expect(v).toContain('<OfflineBanner />')
    expect(v).toContain('store.error && !store.data && !isOffline')
  })
})

// ---------------------------------------------------------------- summary & review
describe('sync summary and review', () => {
  const synced = (over: Record<string, unknown> = {}) => ({
    offline_session_id: 's1', session_id: 'ps1', skill_id: 8, title: L('Fractions'), correct: 8, total: 10, stars: 2, xp: 40, result: null, questions: [q(0), q(1)], ...over,
  })
  it('lines: "You got 8/10 in Fractions — 2 stars!" (plural-aware), XP total', () => {
    const tt = (k: string, p?: Record<string, unknown>, n?: number) => (n === undefined ? i18n.global.t(k, p ?? {}) : i18n.global.t(k, p ?? {}, n))
    const s = { at: 0, rejected: 0, sessions: [synced(), synced({ title: L('Decimals'), correct: 10, stars: 1, xp: 5 })] }
    expect(summaryLines(s as never, tt, (t) => t!.en)).toEqual(['You got 8/10 in Fractions — 2 stars!', 'You got 10/10 in Decimals — 1 star!'])
    expect(summaryXp(s as never)).toBe(45)
    expect(summaryLines(null, tt, () => '')).toEqual([])
  })
  it('the toast shows after a sync, links to the review and closes', async () => {
    const { off } = await withPack()
    off.summary = { at: 1, rejected: 1, sessions: [synced()] } as never
    off.toastOpen = true
    const { w } = await mountIt(OfflineSyncToast, [])
    const t = w.find('[data-testid="offline-sync-toast"]')
    expect(t.text()).toContain('Your offline practice is checked!')
    expect(t.find('[data-testid="offline-sync-line"]').text()).toBe('You got 8/10 in Fractions — 2 stars!')
    expect(t.text()).toContain('+40 XP')
    expect(t.text()).toContain('1 offline session could not be counted')
    await t.find('[data-testid="offline-see-review"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('offline-review')
    expect(off.toastOpen).toBe(false)
    expect(w.find('[data-testid="offline-sync-toast"]').exists()).toBe(false)
  })
  it('only refused sessions (e.g. answered too fast): a toast says why, no review link', async () => {
    const { off } = await withPack()
    off.rejectedNotice = 1
    const { w } = await mountIt(OfflineSyncToast, [])
    const t = w.find('[data-testid="offline-sync-toast"]')
    expect(t.find('h2').text()).toContain('Offline practice not counted')
    expect(t.text()).toContain('1 offline session could not be counted (too old, answered too fast or already checked).')
    expect(t.find('[data-testid="offline-see-review"]').exists()).toBe(false)
    await t.find('[data-testid="offline-sync-close"]').trigger('click')
    expect(off.rejectedNotice).toBe(0)
  })
  it('the review shows every question right or wrong with the correct answer (GET /sessions/{id}/review)', async () => {
    const { off } = await withPack()
    off.summary = { at: 1, rejected: 0, sessions: [synced()] } as never
    const { w, calls } = await mountIt(OfflineReviewView, [
      {
        path: '/sessions/ps1/review',
        body: {
          questions: [
            { id: 'q0', index: 0, expression: '0 + 1 = ?', your_answer: '1', correct_answer: '1', correct: true, explanation: null },
            { id: 'q1', index: 1, expression: '1 + 1 = ?', your_answer: '3', correct_answer: '2', correct: false, explanation: L('One and one make two') },
          ],
        },
      },
    ])
    expect(calls.map((c) => c.path)).toEqual(['/sessions/ps1/review'])
    const block = w.find('[data-testid="offline-review-block"]')
    expect(block.find('h2').text()).toBe('Fractions')
    expect(block.text()).toContain('8 / 10 correct')
    const items = block.findAll('[data-testid="offline-review-item"]')
    expect(items).toHaveLength(2)
    expect(items[0].classes()).toContain('ok')
    expect(items[1].classes()).toContain('bad')
    expect(items[1].text()).toContain('Correct answer')
    expect(items[1].text()).toContain('2')
    expect(items[1].text()).toContain('One and one make two')
  })
  it('the review says so when nothing was synced', async () => {
    await withPack()
    const { w } = await mountIt(OfflineReviewView, [])
    expect(w.text()).toContain('There is nothing to review yet.')
  })
})

// ---------------------------------------------------------------- Profile switch
describe('Profile: offline switch', () => {
  it('a labelled switch, on by default, with the count of saved sessions; turning it off deletes the pack', async () => {
    const { off } = await withPack()
    const { w } = await mountIt(OfflineSettingsCard, [])
    const sw = w.find('[data-testid="offline-toggle"]')
    expect(sw.attributes('role')).toBe('switch')
    expect((sw.element as HTMLInputElement).checked).toBe(true)
    expect(w.find('label.switch-row').text()).toContain('Keep questions for offline practice')
    expect(w.find('[data-testid="offline-count"]').text()).toBe('3 sessions saved on this device')
    ;(sw.element as HTMLInputElement).checked = false
    await sw.trigger('change')
    await flushPromises()
    expect(off.enabled).toBe(false)
    expect(off.pack).toBeNull()
    expect(w.find('[role="status"]').text()).toBe(en.profile.saved)
  })
  it('is on the Profile page', () => {
    expect(read('../src/views/ProfileView.vue')).toContain('<OfflineSettingsCard v-if="auth.user" />')
  })
})

// ---------------------------------------------------------------- i18n
describe('i18n: offline texts in five languages', () => {
  const ALL = { en, es, eu, ca, gl }
  const keys = (o: object) => Object.keys(o).sort()
  it('every language has every offline key, none empty', () => {
    for (const [name, loc] of Object.entries(ALL)) {
      expect(keys(loc.offline), name).toEqual(keys(en.offline))
      for (const v of Object.values(loc.offline)) expect(String(v).trim(), name).not.toBe('')
    }
  })
  it('the languages are real translations (not English copies)', () => {
    for (const loc of [es, eu, ca, gl]) {
      expect(loc.offline.bannerTitle).not.toBe(en.offline.bannerTitle)
      expect(loc.offline.finishText).not.toBe(en.offline.finishText)
      expect(loc.offline.answerSaved).not.toBe(en.offline.answerSaved)
    }
  })
  it('Catalan uses ’ (never the ASCII apostrophe); English too', () => {
    for (const v of Object.values(ca.offline)) expect(v).not.toContain("'")
    for (const v of Object.values(en.offline)) expect(v).not.toContain("'")
  })
  it('placeholders match English in every language', () => {
    const ph = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort()
    for (const loc of [es, eu, ca, gl])
      for (const [k, v] of Object.entries(en.offline)) expect(ph((loc.offline as Record<string, string>)[k]), k).toEqual(ph(v))
  })
  it('renders the summary line in each language', () => {
    for (const l of ['es', 'eu', 'ca', 'gl'] as const) {
      applyLocale(l)
      const s = i18n.global.t('offline.syncedOne', { correct: 8, total: 10, skill: 'X', stars: i18n.global.t('offline.stars', { n: 2 }, 2) })
      expect(s).toContain('8/10')
      expect(s).toContain('2')
    }
    applyLocale('en')
  })
})

