import { ApiError } from '@/api/client'
import type {
  FinishResult,
  L10n,
  OfflinePack,
  OfflinePackSession,
  OfflineResultBody,
  OfflineSyncItem,
  OfflineSyncResult,
  Question,
} from '@/api/types'

/**
 * Offline practice (cycle 41, docs/API.md "Offline practice"): the pack kept on the device and the
 * queue of played sessions waiting to be synced. Pure functions only (the Pinia store in
 * stores/offline.ts does the I/O).
 */

/** A pack as kept on the device: what the server sent, when it came, and the skill names. */
export interface StoredPack extends OfflinePack {
  user_id: number
  fetched_at: number
  /** Names of the pack's skills, from the curriculum at download time (the pack has only ids). */
  skills: Record<number, { title: L10n | null; world_key: string | null }>
}

/** One played offline session waiting for POST /offline/sync. */
export interface QueuedResult extends OfflineResultBody {
  pack_id: string
  skill_id: number
  /** After this the server refuses the result (`expired`): the item is dropped. */
  sync_until: string
  /** The questions as shown (the summary's total, the review fallback). */
  questions: Question[]
  attempts: number
  /** Not retried before this time (ms). 0 = now. */
  next_at: number
}

/** A credited session, for the summary toast and the review. */
export interface SyncedSession {
  offline_session_id: string
  /** The practice session it became (GET /sessions/{id}/review). */
  session_id: string | null
  skill_id: number
  title: L10n | null
  correct: number
  total: number
  stars: number
  xp: number
  result: (FinishResult & { credited_on?: string }) | null
  questions: Question[]
}

export interface SyncSummary {
  at: number
  sessions: SyncedSession[]
  /** Sessions the server refused for good (expired, tampered, already synced…). */
  rejected: number
}

export const DAY_MS = 24 * 60 * 60 * 1000
/** The pack is refreshed when older than this. */
export const PACK_MAX_AGE_MS = DAY_MS
/** Never ask for a new pack more often than this (the server allows 30 an hour). */
export const PACK_MIN_GAP_MS = 2 * 60 * 1000
/** Sessions per skill in a full pack. */
export const SESSIONS_PER_SKILL = 3
/** At most this many results per POST /offline/sync. */
export const SYNC_BATCH = 9
/** Results are accepted until expires_at + 7 days when the pack has no `sync_until`. */
export const SYNC_GRACE_MS = 7 * DAY_MS

/** Retry pause after failed sync attempt `n` (1-based): 5 s, 15 s, 45 s… up to 10 min. */
export function retryDelay(attempts: number): number {
  return Math.min(10 * 60 * 1000, 5000 * 3 ** Math.max(0, attempts - 1))
}

export function isExpired(iso: string | null | undefined, now: number): boolean {
  const t = Date.parse(iso ?? '')
  return Number.isFinite(t) && t <= now
}

export function syncUntilOf(pack: Pick<OfflinePack, 'expires_at' | 'sync_until'>): string {
  if (pack.sync_until) return pack.sync_until
  const t = Date.parse(pack.expires_at)
  return Number.isFinite(t) ? new Date(t + SYNC_GRACE_MS).toISOString() : pack.expires_at
}

/** Build the stored pack; skills are named by `titleOf` (the curriculum). Broken sessions are left out. */
export function storePack(
  pack: OfflinePack,
  userId: number,
  now: number,
  titleOf: (skillId: number) => { title: L10n | null; world_key: string | null } | null,
): StoredPack {
  const sessions = (Array.isArray(pack.sessions) ? pack.sessions : []).filter(
    (s): s is OfflinePackSession =>
      !!s &&
      typeof s.offline_session_id === 'string' &&
      typeof s.skill_id === 'number' &&
      typeof s.signature === 'string' &&
      Array.isArray(s.questions) &&
      s.questions.length > 0,
  )
  const skills: StoredPack['skills'] = {}
  for (const s of sessions) {
    if (!skills[s.skill_id]) skills[s.skill_id] = titleOf(s.skill_id) ?? { title: null, world_key: null }
    s.questions.sort((a, b) => a.index - b.index)
  }
  return {
    pack_id: pack.pack_id,
    issued_at: pack.issued_at,
    expires_at: pack.expires_at,
    sync_until: syncUntilOf(pack),
    min_ms_per_answer: pack.min_ms_per_answer,
    sessions,
    user_id: userId,
    fetched_at: now,
    skills,
  }
}

/** Sessions still playable: pack not expired, not played (queued) on this device. */
export function playable(pack: StoredPack | null, queue: QueuedResult[], now: number): OfflinePackSession[] {
  if (!pack || isExpired(pack.expires_at, now)) return []
  const played = new Set(queue.map((q) => q.offline_session_id))
  return pack.sessions.filter((s) => !played.has(s.offline_session_id))
}

/** The skills of the pack in pack order, with how many sessions are left for each. */
export function packSkills(pack: StoredPack | null, queue: QueuedResult[], now: number): { skill_id: number; left: number }[] {
  if (!pack) return []
  const left = new Map<number, number>()
  for (const s of pack.sessions) if (!left.has(s.skill_id)) left.set(s.skill_id, 0)
  for (const s of playable(pack, queue, now)) left.set(s.skill_id, (left.get(s.skill_id) ?? 0) + 1)
  return [...left].map(([skill_id, n]) => ({ skill_id, left: n }))
}

/**
 * Ask for a new pack? Only with an empty queue (the server keeps 5 packs per user and drops the
 * oldest one's unsynced sessions: sync first), never twice within PACK_MIN_GAP_MS, and when there
 * is none, it is a day old, it expires within a day, a skill ran out, or `afterSession` (an online
 * session changed what the next skills are).
 */
export function needsRefresh(o: {
  pack: StoredPack | null
  queue: QueuedResult[]
  now: number
  lastAttempt: number
  afterSession?: boolean
}): boolean {
  if (o.queue.length) return false
  if (o.now - o.lastAttempt < PACK_MIN_GAP_MS) return false
  if (!o.pack) return true
  if (o.afterSession) return true
  if (o.now - o.pack.fetched_at >= PACK_MAX_AGE_MS) return true
  const exp = Date.parse(o.pack.expires_at)
  if (Number.isFinite(exp) && exp - o.now < DAY_MS) return true
  return packSkills(o.pack, o.queue, o.now).some((s) => s.left === 0)
}

/** The queue items due now, grouped by pack, at most SYNC_BATCH per request. */
export function dueBatches(queue: QueuedResult[], now: number, force = false): { pack_id: string; items: QueuedResult[] }[] {
  const groups = new Map<string, QueuedResult[]>()
  for (const q of queue) {
    if (!force && q.next_at > now) continue
    const g = groups.get(q.pack_id) ?? []
    g.push(q)
    groups.set(q.pack_id, g)
  }
  const out: { pack_id: string; items: QueuedResult[] }[] = []
  for (const [pack_id, items] of groups) {
    for (let i = 0; i < items.length; i += SYNC_BATCH) out.push({ pack_id, items: items.slice(i, i + SYNC_BATCH) })
  }
  return out
}

export function bodyOf(items: QueuedResult[]): OfflineResultBody[] {
  return items.map((q) => ({
    offline_session_id: q.offline_session_id,
    signature: q.signature,
    started_at: q.started_at,
    finished_at: q.finished_at,
    answers: q.answers.filter((a) => a.answer !== '').map((a) => ({ question_id: a.question_id, answer: a.answer })),
  }))
}

/**
 * What to do after a failed POST: `retry` later (network, timeout, server error, rate limit, a
 * session that must log in again) or `drop` (404: the pack is unknown or purged; 400: the request
 * itself is refused — retrying gives the same answer).
 */
export function failureAction(e: unknown): 'retry' | 'drop' {
  if (!(e instanceof ApiError)) return 'retry'
  if (e.code === 'not_found' || e.code === 'validation_error' || e.code === 'forbidden') return 'drop'
  return 'retry'
}

/** Apply a 200 answer to the batch: what was credited, what was refused, what stays queued. */
export function applySyncResult(
  items: QueuedResult[],
  r: OfflineSyncResult | null | undefined,
  titleOf: (skillId: number) => L10n | null,
): { synced: SyncedSession[]; rejected: OfflineSyncItem[]; keep: QueuedResult[] } {
  const byId = new Map((Array.isArray(r?.results) ? r!.results : []).map((x) => [x.offline_session_id, x]))
  const synced: SyncedSession[] = []
  const rejected: OfflineSyncItem[] = []
  const keep: QueuedResult[] = []
  for (const q of items) {
    const it = byId.get(q.offline_session_id)
    if (!it) {
      // not mentioned: try again later (a second sync of a credited session is refused, never doubled)
      keep.push(q)
      continue
    }
    if (it.status === 'credited') {
      const res = it.result ?? null
      const skillId = it.skill_id ?? q.skill_id
      synced.push({
        offline_session_id: q.offline_session_id,
        session_id: it.session_id ?? null,
        skill_id: skillId,
        title: titleOf(skillId),
        correct: res?.correct_count ?? 0,
        total: res?.total ?? q.questions.length,
        stars: res?.stars ?? 0,
        xp: res?.xp_gained ?? 0,
        result: res,
        questions: q.questions,
      })
    } else rejected.push(it)
  }
  return { synced, rejected, keep }
}

/** Mark a batch as failed: one more attempt, retried after the backoff pause. */
export function postpone(items: QueuedResult[], now: number): QueuedResult[] {
  return items.map((q) => ({ ...q, attempts: q.attempts + 1, next_at: now + retryDelay(q.attempts + 1) }))
}

/** The earliest time a queued item may be retried (null when the queue is empty). */
export function nextRetryAt(queue: QueuedResult[]): number | null {
  return queue.length ? Math.min(...queue.map((q) => q.next_at)) : null
}

/** Drop queued sessions the server would refuse anyway (past their pack's sync_until). */
export function dropExpired(queue: QueuedResult[], now: number): { queue: QueuedResult[]; dropped: number } {
  const out = queue.filter((q) => !isExpired(q.sync_until, now))
  return { queue: out, dropped: queue.length - out.length }
}

/** Timestamps of a finished session, as measured on the device (honest: the server judges them). */
export function sessionTimes(startedAt: number, finishedAt: number): { started_at: string; finished_at: string } {
  return { started_at: new Date(startedAt).toISOString(), finished_at: new Date(Math.max(finishedAt, startedAt)).toISOString() }
}

// ---------------------------------------------------------------- cross-tab lock

export const LOCK_NAME = 'mathclass-offline-sync'
const LEASE_KEY = 'mc_offline_sync_lease'
export const LEASE_MS = 60 * 1000

type Locks = { request: (name: string, opts: { ifAvailable: boolean }, cb: (lock: unknown) => Promise<unknown>) => Promise<unknown> }
export interface LockEnv {
  locks?: Locks | null
  storage?: Pick<Storage, 'getItem' | 'setItem' | 'removeItem'> | null
  now: () => number
  tabId: string
}

/**
 * Run `fn` while holding the sync lock shared by every tab; resolves to null without running it
 * when another tab holds it. Web Locks when the browser has them, else a localStorage lease
 * (expires after LEASE_MS, so a tab closed mid-sync never blocks the others for good).
 */
export async function withSyncLock<T>(env: LockEnv, fn: () => Promise<T>): Promise<T | null> {
  if (env.locks?.request) {
    let out: T | null = null
    await env.locks.request(LOCK_NAME, { ifAvailable: true }, async (lock) => {
      if (!lock) return
      out = await fn()
    })
    return out
  }
  const st = env.storage
  if (!st) return fn()
  const read = (): { tab: string; until: number } | null => {
    try {
      const v = JSON.parse(st.getItem(LEASE_KEY) ?? 'null')
      return v && typeof v.tab === 'string' && typeof v.until === 'number' ? v : null
    } catch {
      return null
    }
  }
  const cur = read()
  if (cur && cur.tab !== env.tabId && cur.until > env.now()) return null
  try {
    st.setItem(LEASE_KEY, JSON.stringify({ tab: env.tabId, until: env.now() + LEASE_MS }))
  } catch {
    return fn()
  }
  // two tabs wrote at the same moment: the last write wins, the other one backs off
  if (read()?.tab !== env.tabId) return null
  try {
    return await fn()
  } finally {
    if (read()?.tab === env.tabId) st.removeItem(LEASE_KEY)
  }
}
