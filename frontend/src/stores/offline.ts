import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import { api } from '@/api/client'
import type { Lesson, OfflineAnswer, OfflinePackSession, Question, User } from '@/api/types'
import { keyFor, offlineKv, ownerOf } from '@/offline/db'
import { isOffline } from '@/offline/connectivity'
import {
  applySyncResult,
  dropExpired,
  dueBatches,
  bodyOf,
  failureAction,
  needsRefresh,
  nextRetryAt,
  packSkills,
  playable,
  postpone,
  sessionTimes,
  storePack,
  withSyncLock,
  type LockEnv,
  type QueuedResult,
  type StoredPack,
  type SyncSummary,
  type SyncedSession,
} from '@/offline/queue'
import { useAuthStore } from './auth'
import { useCurriculumStore } from './curriculum'
import { useBadgesStore } from './badges'
import { announceCosmetics } from '@/utils/cosmetics'
import { userSnapshot } from '@/offline/snapshot'

/**
 * Offline practice (cycle 41): the pack on this device, the played sessions waiting to sync, the
 * sync itself and the per-device "keep an offline pack" setting. See docs/API.md "Offline practice".
 *
 * Everything is stored in IndexedDB (offline/db.ts) under the user's id and wiped on logout. Tabs
 * share it: a BroadcastChannel tells the others to re-read it, and the sync runs under a lock that
 * only one tab can hold (offline/queue.ts `withSyncLock`). The server credits each session once,
 * so even a racing double sync never counts twice.
 */
export const ENABLED_KEY = 'mc_offline_pack'
const CHANNEL = 'mathclass-offline'
const TAB_ID = Math.random().toString(36).slice(2)
/** Check once an hour whether the pack is a day old (an app left open). */
export const DAILY_CHECK_MS = 60 * 60 * 1000

function readEnabled(): boolean {
  try {
    return localStorage.getItem(ENABLED_KEY) !== 'off'
  } catch {
    return true
  }
}

export { userSnapshot, readUserSnapshot } from '@/offline/snapshot'

export const useOfflineStore = defineStore('offline', () => {
  const kv = offlineKv()
  const userId = ref<number | null>(null)
  const pack = ref<StoredPack | null>(null)
  const queue = ref<QueuedResult[]>([])
  const enabled = ref(readEnabled())
  const loaded = ref(false)
  const downloading = ref(false)
  const syncing = ref(false)
  /** The last sync's result: the toast shows it, the review page reads it. */
  const summary = ref<SyncSummary | null>(null)
  const toastOpen = ref(false)
  /**
   * Sessions refused by the last sync that credited nothing (a toast says so). `already_synced` ones
   * are left out: they were counted by an earlier sync whose answer got lost.
   */
  const rejectedNotice = ref(0)
  const now = ref(Date.now())
  let lastPackAttempt = 0
  let retryTimer: ReturnType<typeof setTimeout> | undefined
  let channel: BroadcastChannel | null = null
  let readyPromise: Promise<void> = Promise.resolve()
  /** Logging out: the last sync must not download a new pack. */
  let leaving = false

  const sessionsLeft = computed(() => playable(pack.value, queue.value, now.value).length)
  const skills = computed(() =>
    packSkills(pack.value, queue.value, now.value).map((s) => ({ ...s, title: pack.value?.skills[s.skill_id]?.title ?? null, world_key: pack.value?.skills[s.skill_id]?.world_key ?? null })),
  )
  const pending = computed(() => queue.value.length)

  function broadcast() {
    try {
      channel?.postMessage({ type: 'changed', from: TAB_ID })
    } catch {
      /* ignore */
    }
  }

  async function load() {
    const id = userId.value
    if (id == null) return
    const [p, q, meta] = await Promise.all([
      kv.get<StoredPack>(keyFor.pack(id)),
      kv.get<QueuedResult[]>(keyFor.queue(id)),
      kv.get<{ summary?: SyncSummary }>(keyFor.meta(id)),
    ])
    if (userId.value !== id) return
    pack.value = p && p.user_id === id ? p : null
    queue.value = Array.isArray(q) ? q : []
    if (meta?.summary && !summary.value) summary.value = meta.summary
    now.value = Date.now()
    loaded.value = true
  }

  /** Signed in as `u` (or the app opened offline with the saved user). */
  function start(u: User) {
    if (userId.value === u.id) return readyPromise
    leaving = false
    userId.value = u.id
    loaded.value = false
    pack.value = null
    queue.value = []
    summary.value = null
    rejectedNotice.value = 0
    if (!channel && typeof BroadcastChannel !== 'undefined') {
      channel = new BroadcastChannel(CHANNEL)
      channel.onmessage = (ev) => {
        if (ev.data?.from !== TAB_ID) void load()
      }
      // Node (unit tests) would keep the process alive for an open channel
      ;(channel as BroadcastChannel & { unref?: () => void }).unref?.()
    }
    readyPromise = (async () => {
      try {
        // another account's leftovers on this device (it never logged out): not ours to keep
        for (const k of await kv.keys()) {
          const o = ownerOf(k)
          if (o != null && o !== u.id) await kv.del(k)
        }
        if (enabled.value) await kv.set(keyFor.user, userSnapshot(u))
        await load()
      } catch (e) {
        console.warn('[offline] could not read the offline data', e)
        loaded.value = true
      }
    })()
    return readyPromise
  }

  const ready = () => readyPromise

  /** Keep the saved user fresh (XP, level…) for the next offline start. */
  async function rememberUser(u: User) {
    if (!enabled.value || userId.value !== u.id) return
    try {
      await kv.set(keyFor.user, userSnapshot(u))
    } catch {
      /* ignore */
    }
  }

  async function saveQueue(q: QueuedResult[]) {
    queue.value = q
    if (userId.value != null) await kv.set(keyFor.queue(userId.value), q)
  }

  /** Download a new pack when one is due (see `needsRefresh`). Never throws. */
  async function refreshPack(opts: { afterSession?: boolean; force?: boolean } = {}) {
    const id = userId.value
    if (id == null || leaving || !enabled.value || isOffline.value || downloading.value) return
    await readyPromise
    const t = Date.now()
    if (!opts.force && !needsRefresh({ pack: pack.value, queue: queue.value, now: t, lastAttempt: lastPackAttempt, afterSession: opts.afterSession })) return
    if (queue.value.length) return // sync first: the server keeps 5 packs and drops the oldest
    lastPackAttempt = t
    downloading.value = true
    try {
      const curriculum = useCurriculumStore()
      await curriculum.load().catch(() => null)
      const raw = await api.offlinePack()
      if (userId.value !== id || !enabled.value) return
      const stored = storePack(raw, id, Date.now(), (sid) => {
        const f = curriculum.findSkill(sid)
        return f ? { title: f.skill.title, world_key: f.world.key } : null
      })
      pack.value = stored
      now.value = Date.now()
      await kv.set(keyFor.pack(id), stored)
      broadcast()
      await cacheLessons(id, Object.keys(stored.skills).map(Number))
    } catch (e) {
      console.warn('[offline] pack download failed', e)
    } finally {
      downloading.value = false
    }
  }

  /** The pack's lessons, so "Lesson" works offline too. Best effort. */
  async function cacheLessons(id: number, skillIds: number[]) {
    const out: Record<number, Lesson> = {}
    for (const sid of skillIds) {
      try {
        // prefetch: saving a lesson must not count as opening it (the skill keeps its New badge)
        out[sid] = await api.lessonPrefetch(sid)
      } catch {
        /* that lesson is just not available offline */
      }
    }
    if (userId.value === id && Object.keys(out).length) await kv.set(keyFor.lessons(id), out)
  }

  async function cachedLesson(skillId: number): Promise<Lesson | null> {
    if (userId.value == null) return null
    try {
      const all = await kv.get<Record<number, Lesson>>(keyFor.lessons(userId.value))
      return all?.[skillId] ?? null
    } catch {
      return null
    }
  }

  /** The next playable session of a skill (null: none left / not in the pack). */
  function nextSession(skillId: number): OfflinePackSession | null {
    now.value = Date.now()
    return playable(pack.value, queue.value, now.value).find((s) => s.skill_id === skillId) ?? null
  }
  const hasSkill = (skillId: number) => !!nextSession(skillId)

  /** A finished offline session: into the queue (synced at once when online). */
  async function saveResult(s: OfflinePackSession, answers: OfflineAnswer[], startedAt: number, finishedAt: number) {
    const id = userId.value
    const p = pack.value
    if (id == null || !p) throw new Error('no offline pack')
    // re-read first: another tab may have queued something meanwhile
    const fresh = (await kv.get<QueuedResult[]>(keyFor.queue(id))) ?? queue.value
    if (fresh.some((q) => q.offline_session_id === s.offline_session_id)) return
    const item: QueuedResult = {
      offline_session_id: s.offline_session_id,
      signature: s.signature,
      pack_id: p.pack_id,
      skill_id: s.skill_id,
      sync_until: p.sync_until ?? p.expires_at,
      ...sessionTimes(startedAt, finishedAt),
      answers,
      questions: s.questions as Question[],
      attempts: 0,
      next_at: 0,
    }
    await saveQueue([...fresh, item])
    broadcast()
    if (!isOffline.value) void sync()
  }

  function scheduleRetry() {
    clearTimeout(retryTimer)
    const at = nextRetryAt(queue.value)
    if (at == null) return
    retryTimer = setTimeout(() => void sync(), Math.max(1000, at - Date.now()))
  }

  /**
   * Send the queue (due items, or all with `force`, e.g. on reconnect). Retries with backoff;
   * another tab already syncing → nothing here (it shows the summary).
   */
  async function sync(opts: { force?: boolean } = {}): Promise<SyncSummary | null> {
    const id = userId.value
    if (id == null || syncing.value || isOffline.value) return null
    await readyPromise
    syncing.value = true
    const synced: SyncedSession[] = []
    let rejected = 0
    let alreadyCounted = 0
    try {
      const done = await withSyncLock(
        { locks: typeof navigator !== 'undefined' ? ((navigator as unknown as { locks?: LockEnv['locks'] }).locks ?? null) : null, storage: localStorage, now: () => Date.now(), tabId: TAB_ID },
        async () => {
          let q = (await kv.get<QueuedResult[]>(keyFor.queue(id))) ?? []
          const exp = dropExpired(q, Date.now())
          q = exp.queue
          rejected += exp.dropped
          const titleOf = (sid: number) => pack.value?.skills[sid]?.title ?? useCurriculumStore().findSkill(sid)?.skill.title ?? null
          for (const b of dueBatches(q, Date.now(), opts.force)) {
            const ids = new Set(b.items.map((x) => x.offline_session_id))
            let replace: QueuedResult[] = []
            let stop = false
            try {
              const r = await api.offlineSync({ pack_id: b.pack_id, results: bodyOf(b.items) })
              const out = applySyncResult(b.items, r, titleOf)
              synced.push(...out.synced)
              rejected += out.rejected.length
              alreadyCounted += out.rejected.filter((x) => x.error === 'already_synced').length
              replace = postpone(out.keep, Date.now())
            } catch (e) {
              if (failureAction(e) === 'drop') rejected += b.items.length
              else {
                replace = postpone(b.items, Date.now())
                stop = true // the connection or the server is in trouble: wait for the backoff
              }
            }
            q = [...q.filter((x) => !ids.has(x.offline_session_id)), ...replace]
            await kv.set(keyFor.queue(id), q) // after every batch: a closed tab never re-sends
            if (stop) break
          }
          return q
        },
      )
      if (done === null) {
        // another tab holds the lock: read its result a bit later
        setTimeout(() => void load(), 3000)
        return null
      }
      if (userId.value !== id) return null
      queue.value = done
      if (!synced.length && !rejected) return null
      const s: SyncSummary = { at: Date.now(), sessions: synced, rejected }
      if (synced.length) {
        summary.value = s
        toastOpen.value = true
        await kv.set(keyFor.meta(id), { summary: s })
        await afterCredit(synced)
      } else if (rejected > alreadyCounted) {
        // nothing credited: still tell the player why the waiting sessions are gone
        rejectedNotice.value = rejected - alreadyCounted
      }
      broadcast()
      return s
    } finally {
      syncing.value = false
      scheduleRetry()
      if (!queue.value.length) void refreshPack({ afterSession: synced.length > 0 })
    }
  }

  /** Credited sessions changed XP, stars, badges…: update what is on screen. */
  async function afterCredit(synced: SyncedSession[]) {
    const auth = useAuthStore()
    const badges = useBadgesStore()
    for (const s of synced) {
      const r = s.result
      if (!r) continue
      if (r.new_badges?.length) badges.award(r.new_badges)
      announceCosmetics(r.new_cosmetics)
    }
    useCurriculumStore().invalidate()
    await auth.refresh()
  }

  function dismissToast() {
    toastOpen.value = false
    rejectedNotice.value = 0
  }

  /** The Profile switch (per device). Off: the pack and lessons are deleted; unsynced results stay. */
  async function setEnabled(on: boolean) {
    enabled.value = on
    try {
      localStorage.setItem(ENABLED_KEY, on ? 'on' : 'off')
    } catch {
      /* ignore */
    }
    const id = userId.value
    if (!on) {
      pack.value = null
      if (id != null) {
        await kv.del(keyFor.pack(id))
        await kv.del(keyFor.lessons(id))
      }
      await kv.del(keyFor.user)
      broadcast()
    } else {
      const u = useAuthStore().user
      if (u) await rememberUser(u)
      await refreshPack({ force: true })
    }
  }

  /**
   * Before a logout: send what is waiting, then say how many sessions are still only on this
   * device (they would be lost by the wipe). 0 at once when nothing waits.
   */
  async function unsentAfterSync(): Promise<number> {
    const id = userId.value
    if (id == null) return 0
    await readyPromise
    const waiting = async () => {
      try {
        const q = (await kv.get<QueuedResult[]>(keyFor.queue(id))) ?? queue.value
        return dropExpired(q, Date.now()).queue.length
      } catch {
        return queue.value.length
      }
    }
    if (!(await waiting())) return 0
    // a sync already on its way may be sending them: let it finish first
    if (syncing.value) {
      await new Promise<void>((resolve) => {
        const stop = watch(syncing, (busy) => {
          if (busy) return
          stop()
          resolve()
        })
      })
    }
    leaving = true // the sync must not download a new pack now
    try {
      await sync({ force: true })
    } catch {
      /* counted below */
    } finally {
      leaving = false
    }
    return waiting()
  }

  /** Logout / account deletion: wipe everything (after a last sync try when online). */
  async function forget(opts: { trySync?: boolean } = {}) {
    leaving = true
    if (opts.trySync && queue.value.length && !isOffline.value) {
      try {
        await sync({ force: true })
      } catch {
        /* ignore */
      }
    }
    clearTimeout(retryTimer)
    userId.value = null
    pack.value = null
    queue.value = []
    summary.value = null
    toastOpen.value = false
    rejectedNotice.value = 0
    loaded.value = false
    readyPromise = Promise.resolve()
    try {
      await kv.clear()
    } catch {
      /* ignore */
    }
    leaving = false
    broadcast()
  }

  function tick() {
    now.value = Date.now()
  }

  return {
    userId,
    pack,
    queue,
    enabled,
    loaded,
    downloading,
    syncing,
    summary,
    toastOpen,
    rejectedNotice,
    sessionsLeft,
    skills,
    pending,
    start,
    ready,
    load,
    rememberUser,
    refreshPack,
    cachedLesson,
    nextSession,
    hasSkill,
    saveResult,
    sync,
    unsentAfterSync,
    dismissToast,
    setEnabled,
    forget,
    tick,
  }
})
