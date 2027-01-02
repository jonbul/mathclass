import type { ThemePref } from '@/utils/theme'
import type {
  AgeAnswer,
  AvatarParts,
  AvatarSpec,
  LearnViewPref,
  LiveOpenRoom,
  LivePreview,
  LiveSettings,
  AdminSuggestion,
  AdminTeacher,
  ClassLimits,
  ClassPreview,
  JoinedClass,
  NewAssignment,
  Pupil,
  PupilAssignment,
  TeacherAssignment,
  TeacherClass,
  WorldOverview,
  ContentUpdate,
  AnswerResult,
  BadgesResponse,
  ClaudeStatus,
  Control,
  ControlAction,
  Curriculum,
  DailyFinishResult,
  DailyReview,
  DailySession,
  DailyStatus,
  Duel,
  DuelFinishResult,
  DuelList,
  DuelPlay,
  DuelReaction,
  DuelReview,
  DuelSkill,
  ErrorCode,
  ExamFinishResult,
  ExamReview,
  ExamSession,
  ExamStatus,
  FinishResult,
  Friend,
  FriendRequests,
  Health,
  Leaderboard,
  Lesson,
  LeaderboardPeriod,
  LeaderboardScope,
  SendRequestResult,
  Locale,
  MistakesOverview,
  MistakesSession,
  OfflinePack,
  OfflineSyncBody,
  OfflineSyncResult,
  PasswordReset,
  PracticeSession,
  SessionReview,
  Stats,
  Suggestion,
  SuggestionCounts,
  SuggestionFilter,
  SuggestionReview,
  User,
  WeeklyGoal,
  WeeklyGoalUpdate,
  WeeklyHistoryWeek,
  Worksheet,
  WorksheetCount,
} from './types'

const KNOWN_CODES: ErrorCode[] = [
  'validation_error',
  'invalid_credentials',
  'unauthorized',
  'password_change_required',
  'forbidden',
  'not_found',
  'email_taken',
  'username_taken',
  'method_not_allowed',
  'payload_too_large',
  'rate_limited',
  'internal',
  'cannot_friend_self',
  'already_friends',
  'request_pending',
  'too_many_pending',
  'exam_not_needed',
  'exam_in_progress',
  'exam_expired',
  'exam_cooldown',
  'not_friends',
  'duel_skill_locked',
  'duel_exists',
  'duel_wrong_state',
  'duel_expired',
  'already_reacted',
  'too_many_duels',
  'daily_done',
  'daily_expired',
  'admin_cannot_delete',
  'admin_cannot_reset',
  'confirm_mismatch',
  'no_mistakes',
  'invalid_answer',
  'question_mismatch',
  'suggestion_wrong_state',
  'limit_reached',
  'own_class',
  'already_member',
  'class_archived',
  'assignment_exists',
  'assignment_closed',
  'live_room_open',
  'live_busy',
  'live_not_joinable',
  'already_logged_in',
  'network',
]

export class ApiError extends Error {
  readonly code: ErrorCode
  readonly status: number
  readonly serverMessage: string
  /** Extra fields of the error body (e.g. `retry_at` of `exam_cooldown`, cycle 11). */
  readonly extra: Record<string, unknown>

  constructor(code: ErrorCode, status: number, serverMessage = '', extra: Record<string, unknown> = {}) {
    super(serverMessage || code)
    this.name = 'ApiError'
    this.code = code
    this.status = status
    this.serverMessage = serverMessage
    this.extra = extra
  }

  /** A string extra field, or null. */
  field(name: string): string | null {
    const v = this.extra[name]
    return typeof v === 'string' && v ? v : null
  }
}

function codeFromStatus(status: number): ErrorCode {
  switch (status) {
    case 400:
      return 'validation_error'
    case 401:
      return 'unauthorized'
    case 403:
      return 'forbidden'
    case 404:
      return 'not_found'
    case 405:
      return 'method_not_allowed'
    case 413:
      return 'payload_too_large'
    case 429:
      return 'rate_limited'
    default:
      return status >= 500 ? 'internal' : 'network'
  }
}

/** Hook so the app can react globally (e.g. 401 → session expired, 403 password change). */
type ErrorListener = (err: ApiError, path: string) => void
const listeners = new Set<ErrorListener>()
export function onApiError(fn: ErrorListener): () => void {
  listeners.add(fn)
  return () => listeners.delete(fn)
}

const BASE = '/api'

/** Cycle 41: called whenever the server answered (any status) — the connection works. */
type ReachListener = () => void
const reachListeners = new Set<ReachListener>()
export function onServerReached(fn: ReachListener): () => void {
  reachListeners.add(fn)
  return () => reachListeners.delete(fn)
}
function reached() {
  reachListeners.forEach((l) => {
    try {
      l()
    } catch {
      /* a listener never breaks a request */
    }
  })
}

/** Build (and announce to the listeners) the ApiError of a non-2xx answer with body `data`. */
function apiErrorFrom(status: number, data: unknown, path: string): ApiError {
  const obj = (data ?? {}) as { error?: string; message?: string }
  const code =
    obj.error && (KNOWN_CODES as string[]).includes(obj.error) ? (obj.error as ErrorCode) : codeFromStatus(status)
  const extra: Record<string, unknown> = { ...(data && typeof data === 'object' && !Array.isArray(data) ? data : {}) }
  delete extra.error
  delete extra.message
  const err = new ApiError(code, status, obj.message ?? '', extra)
  listeners.forEach((l) => l(err, path))
  return err
}

function networkError(e: unknown, path: string): ApiError {
  const err = new ApiError('network', 0, e instanceof Error ? e.message : String(e))
  listeners.forEach((l) => l(err, path))
  return err
}

/** `filename="…"` of a Content-Disposition header, reduced to safe file-name characters. */
export function dispositionFilename(header: string | null, fallback: string): string {
  const m = header?.match(/filename\*?=(?:UTF-8'')?"?([^";]+)"?/i)
  let name = m ? m[1] : ''
  try {
    name = decodeURIComponent(name)
  } catch {
    /* keep as is */
  }
  name = name.replace(/[^A-Za-z0-9._-]/g, '_').replace(/^\.+/, '')
  return name || fallback
}

/** GET /me/export (cycle 15): the raw JSON file and its suggested name. */
async function exportMe(): Promise<{ filename: string; blob: Blob }> {
  const path = '/me/export'
  let res: Response
  try {
    res = await fetch(BASE + path, { method: 'GET', credentials: 'include', headers: { Accept: 'application/json' } })
  } catch (e) {
    throw networkError(e, path)
  }
  const text = await res.text()
  if (!res.ok) {
    let data: unknown = null
    try {
      data = text ? JSON.parse(text) : null
    } catch {
      data = null
    }
    throw apiErrorFrom(res.status, data, path)
  }
  const day = new Date().toISOString().slice(0, 10)
  return {
    filename: dispositionFilename(res.headers.get('Content-Disposition'), `mathclass-${day}.json`),
    blob: new Blob([text], { type: 'application/json' }),
  }
}

export async function request<T>(
  method: string,
  path: string,
  body?: unknown,
  opts: { signal?: AbortSignal; timeoutMs?: number } = {},
): Promise<T> {
  let res: Response
  // A request that never answers (a flaky mobile connection) is cut after `timeoutMs` and reported
  // as a network error, so the screen is never stuck waiting for it (cycle 31).
  let timedOut = false
  let timer: ReturnType<typeof setTimeout> | undefined
  let signal = opts.signal
  if (opts.timeoutMs) {
    const ctl = new AbortController()
    const outer = opts.signal
    if (outer) {
      if (outer.aborted) ctl.abort()
      else outer.addEventListener('abort', () => ctl.abort(), { once: true })
    }
    timer = setTimeout(() => {
      timedOut = true
      ctl.abort()
    }, opts.timeoutMs)
    signal = ctl.signal
  }
  try {
    try {
      res = await fetch(BASE + path, {
        method,
        credentials: 'include',
        headers: body !== undefined ? { 'Content-Type': 'application/json', Accept: 'application/json' } : { Accept: 'application/json' },
        body: body !== undefined ? JSON.stringify(body) : undefined,
        signal,
      })
    } catch (e) {
      if (timedOut) throw networkError(new Error('timeout'), path)
      if (e instanceof DOMException && e.name === 'AbortError') throw e
      throw networkError(e, path)
    }
    reached()

    if (res.status === 204) return undefined as T

    let data: unknown = null
    let text = ''
    try {
      text = await res.text()
    } catch (e) {
      // the connection dropped while the body was coming in
      throw networkError(timedOut ? new Error('timeout') : e, path)
    }
    if (text) {
      try {
        data = JSON.parse(text)
      } catch {
        data = null
      }
    }

    if (!res.ok) throw apiErrorFrom(res.status, data, path)
    return data as T
  } finally {
    clearTimeout(timer)
  }
}

/** Lists may come bare (`[...]`) or wrapped (`{"suggestions": [...]}`). */
function list<T>(r: unknown, key: string): T[] {
  if (Array.isArray(r)) return r as T[]
  const v = (r as Record<string, unknown> | null)?.[key]
  return Array.isArray(v) ? (v as T[]) : []
}
/** Single objects may come bare or wrapped (`{"suggestion": {...}}`). */
function one<T>(r: unknown, key: string): T {
  const v = (r as Record<string, unknown> | null)?.[key]
  return (v && typeof v === 'object' ? v : r) as T
}

const get = <T>(p: string, o?: { signal?: AbortSignal }) => request<T>('GET', p, undefined, o)
const post = <T>(p: string, b?: unknown, o?: { timeoutMs?: number }) => request<T>('POST', p, b ?? {}, o)
/** Answers are cut after this long (the outcome is then recovered from the review, cycle 31). */
export const ANSWER_TIMEOUT_MS = 20000
export interface AnswerBody {
  question_id: string
  answer: string
  /** `index` of the question on screen: the server refuses a mismatch with 409 `question_mismatch`. */
  question_index?: number
}
/** A sync waits this long at most (then it is retried later: the server ignores a session synced twice). */
export const OFFLINE_SYNC_TIMEOUT_MS = 30000
const patch = <T>(p: string, b: unknown) => request<T>('PATCH', p, b)

export const api = {
  health: () => get<Health>('/health'),

  // auth
  register: (b: { email: string; username: string; password: string; locale?: Locale; age: AgeAnswer }) =>
    post<{ user: User }>('/auth/register', b).then((r) => r.user),
  login: (b: { login: string; password: string }) =>
    post<{ user: User }>('/auth/login', b).then((r) => r.user),
  logout: () => request<void>('POST', '/auth/logout'),
  me: () => get<{ user: User }>('/auth/me').then((r) => r.user),
  changePassword: (b: { current_password: string; new_password: string }) =>
    post<{ user: User }>('/auth/change-password', b).then((r) => r.user),
  /** Cycle 15: delete the account for ever (204; the server clears the cookie). */
  deleteMe: (b: { password: string; confirm: string }) => request<void>('DELETE', '/me', b),
  exportMe,
  updateMe: (b: {
    locale?: Locale
    show_on_leaderboard?: boolean
    age?: AgeAnswer
    theme?: ThemePref
    learn_view?: LearnViewPref | null
    /** Cycle 40: null = back to the default. */
    avatar?: AvatarSpec | null
  }) => patch<{ user: User }>('/me', b).then((r) => r.user),
  /** Cycle 40: the avatar catalogue with locked / unlocked state. */
  avatarParts: () => get<AvatarParts>('/me/avatar-parts'),
  // cycle 36: weekly goals & streak shields
  /** PATCH /me `weekly_goal` (null = no goal); the answer says whether the goal is reached at once. */
  setWeeklyGoal: (goal: WeeklyGoal | null) => patch<WeeklyGoalUpdate>('/me', { weekly_goal: goal }),
  weeklyHistory: () => get<unknown>('/me/weekly-history').then((r) => list<WeeklyHistoryWeek>(r, 'weeks')),
  /** The "your shield saved your streak" notice was shown: the server clears `shield_used_notice`. */
  ackShieldNotice: () => post<unknown>('/me/shield-notice/seen'),

  // learning
  curriculum: () => get<Curriculum>('/curriculum'),
  startSession: (skillId: number) => post<PracticeSession>(`/skills/${skillId}/sessions`),
  answer: (sessionId: string, b: AnswerBody) =>
    post<AnswerResult>(`/sessions/${encodeURIComponent(sessionId)}/answer`, b, { timeoutMs: ANSWER_TIMEOUT_MS }),
  finish: (sessionId: string) => post<FinishResult>(`/sessions/${encodeURIComponent(sessionId)}/finish`),
  review: (sessionId: string) =>
    get<unknown>(`/sessions/${encodeURIComponent(sessionId)}/review`).then((r) => ({
      ...(r && typeof r === 'object' && !Array.isArray(r) ? (r as SessionReview) : {}),
      questions: list<SessionReview['questions'][number]>(r, 'questions'),
    })),
  lesson: (skillId: number) => get<unknown>(`/skills/${skillId}/lesson`).then((r) => one<Lesson>(r, 'lesson')),
  /** Cycle 41: the same lesson saved for offline use in the background (does not "open" the skill: its New badge stays). */
  lessonPrefetch: (skillId: number) => get<unknown>(`/skills/${skillId}/lesson?prefetch=1`).then((r) => one<Lesson>(r, 'lesson')),
  // offline practice (cycle 41)
  offlinePack: (skillId?: number | null) => post<OfflinePack>(skillId ? `/offline/pack?skill_id=${skillId}` : '/offline/pack'),
  offlineSync: (b: OfflineSyncBody) => post<OfflineSyncResult>('/offline/sync', b, { timeoutMs: OFFLINE_SYNC_TIMEOUT_MS }),
  lessonSeen: (skillId: number) => post<unknown>(`/skills/${skillId}/lesson/seen`),
  // printable worksheet (cycle 38): read-only, never touches progress
  // (no seed: the server picks a new one and returns it)
  worksheet: (skillId: number, q: { count: WorksheetCount; seed?: string | null }, o?: { signal?: AbortSignal }) => {
    const p = new URLSearchParams({ count: String(q.count) })
    if (q.seed) p.set('seed', q.seed)
    return get<unknown>(`/skills/${skillId}/worksheet?${p}`, o).then((r) => one<Worksheet>(r, 'worksheet'))
  },
  // "Fix my mistakes" (cycle 16); answer/finish/review use the normal session endpoints
  mistakes: () =>
    get<Partial<MistakesOverview> | null>('/mistakes').then((r) => ({
      topics: Array.isArray(r?.topics) ? r.topics : [],
      open_count: typeof r?.open_count === 'number' ? r.open_count : Array.isArray(r?.topics) ? r.topics.length : 0,
      fixed_total: typeof r?.fixed_total === 'number' ? r.fixed_total : 0,
      window_days: r?.window_days || 30,
      max_topics: r?.max_topics || 8,
      session_size: r?.session_size || 10,
      fixed_target: r?.fixed_target || 2,
    })),
  startMistakes: () => post<MistakesSession>('/mistakes/start'),
  // world skip exams (cycle 11)
  examStatus: (worldKey: string) => get<ExamStatus>(`/worlds/${encodeURIComponent(worldKey)}/exam`),
  startExam: (worldKey: string, review = false) =>
    post<ExamSession>(`/worlds/${encodeURIComponent(worldKey)}/exam/start${review ? '?review=true' : ''}`),
  examAnswer: (examId: string, b: AnswerBody) =>
    post<AnswerResult>(`/exams/${encodeURIComponent(examId)}/answer`, b, { timeoutMs: ANSWER_TIMEOUT_MS }),
  examFinish: (examId: string) => post<ExamFinishResult>(`/exams/${encodeURIComponent(examId)}/finish`),
  examReview: (examId: string) =>
    get<ExamReview>(`/exams/${encodeURIComponent(examId)}/review`).then((r) => ({
      ...r,
      questions: list<ExamReview['questions'][number]>(r, 'questions'),
    })),
  // daily challenge (cycle 14)
  dailyStatus: () => get<DailyStatus>('/daily-challenge'),
  startDaily: () => post<DailySession>('/daily-challenge/start'),
  dailyAnswer: (id: string, b: AnswerBody) =>
    post<AnswerResult>(`/daily-challenge/${encodeURIComponent(id)}/answer`, b, { timeoutMs: ANSWER_TIMEOUT_MS }),
  dailyFinish: (id: string) => post<DailyFinishResult>(`/daily-challenge/${encodeURIComponent(id)}/finish`),
  dailyReview: (id: string) =>
    get<DailyReview>(`/daily-challenge/${encodeURIComponent(id)}/review`).then((r) => ({
      ...r,
      questions: list<DailyReview['questions'][number]>(r, 'questions'),
    })),
  stats: () => get<Stats>('/me/stats'),
  badges: () => get<BadgesResponse>('/badges').then((r) => r.badges ?? []),
  leaderboard: (period: LeaderboardPeriod, o?: { signal?: AbortSignal; scope?: LeaderboardScope }) =>
    get<Leaderboard>(`/leaderboard?period=${period}${o?.scope === 'friends' ? '&scope=friends' : ''}`, o),

  // friends (only usernames and numbers; no chat or free text between users)
  friends: () => get<unknown>('/friends').then((r) => list<Friend>(r, 'friends')),
  friendRequests: () =>
    get<Partial<FriendRequests> | null>('/friends/requests').then((r) => ({
      incoming: Array.isArray(r?.incoming) ? r.incoming : [],
      outgoing: Array.isArray(r?.outgoing) ? r.outgoing : [],
    })),
  sendFriendRequest: (username: string) => post<SendRequestResult>('/friends/requests', { username }),
  acceptFriendRequest: (id: number) =>
    request<{ friend: Friend }>('POST', `/friends/requests/${id}/accept`).then((r) => r.friend),
  declineFriendRequest: (id: number) => request<void>('POST', `/friends/requests/${id}/decline`),
  cancelFriendRequest: (id: number) => request<void>('DELETE', `/friends/requests/${id}`),
  removeFriend: (username: string) => request<void>('DELETE', `/friends/${encodeURIComponent(username)}`),

  // friend duels (cycle 12): usernames, skill ids and a fixed reaction enum only — no free text
  duelSkills: (friend: string) =>
    get<{ friend?: string; skills?: DuelSkill[] }>(`/duels/skills?friend=${encodeURIComponent(friend)}`).then((r) =>
      Array.isArray(r?.skills) ? r.skills : [],
    ),
  createDuel: (friend: string, skillId: number) =>
    post<unknown>('/duels', { friend, skill_id: skillId }).then((r) => one<Duel>(r, 'duel')),
  duels: (o?: { signal?: AbortSignal }) =>
    get<Partial<DuelList> | null>('/duels', o).then((r) => ({
      duels: Array.isArray(r?.duels) ? r.duels : [],
      stats: r?.stats ?? { wins: 0, losses: 0, draws: 0, played: 0, head_to_head: [] },
      waiting: typeof r?.waiting === 'number' ? r.waiting : null,
    })),
  duel: (id: string) => get<unknown>(`/duels/${encodeURIComponent(id)}`).then((r) => one<Duel>(r, 'duel')),
  acceptDuel: (id: string) => post<unknown>(`/duels/${encodeURIComponent(id)}/accept`).then((r) => one<Duel>(r, 'duel')),
  declineDuel: (id: string) => post<unknown>(`/duels/${encodeURIComponent(id)}/decline`).then((r) => one<Duel>(r, 'duel')),
  cancelDuel: (id: string) => post<unknown>(`/duels/${encodeURIComponent(id)}/cancel`).then((r) => one<Duel>(r, 'duel')),
  startDuel: (id: string) => post<DuelPlay>(`/duels/${encodeURIComponent(id)}/start`),
  duelAnswer: (id: string, b: AnswerBody) =>
    post<AnswerResult>(`/duels/${encodeURIComponent(id)}/answer`, b, { timeoutMs: ANSWER_TIMEOUT_MS }),
  duelFinish: (id: string) => post<DuelFinishResult>(`/duels/${encodeURIComponent(id)}/finish`),
  duelReview: (id: string) =>
    get<DuelReview>(`/duels/${encodeURIComponent(id)}/review`).then((r) => ({
      ...r,
      questions: list<DuelReview['questions'][number]>(r, 'questions'),
    })),
  duelReaction: (id: string, reaction: DuelReaction) =>
    post<unknown>(`/duels/${encodeURIComponent(id)}/reaction`, { reaction }).then((r) => one<Duel>(r, 'duel')),
  rematch: (id: string) => post<unknown>(`/duels/${encodeURIComponent(id)}/rematch`).then((r) => one<Duel>(r, 'duel')),

  // Live Match (cycle 51): the room itself is a WebSocket (stores/live.ts)
  liveTopics: () => get<unknown>('/live/topics').then((r) => list<number>(r, 'skill_ids')),
  /** The open room where I am host or player, or null. */
  liveMine: () => get<{ code?: string | null } | null>('/live/mine').then((r) => r?.code ?? null),
  /** Cycle 55: the rooms whose host lets everybody find them. */
  liveOpen: () => get<unknown>('/live/open').then((r) => list<LiveOpenRoom>(r, 'rooms')),
  createLive: (b: LiveSettings) => post<{ code: string }>('/live', b).then((r) => r.code),
  livePreview: (code: string) => get<LivePreview>(`/live/${encodeURIComponent(code)}`),
  /** Cycle 52: play without an account; the answer is a cookie that only this room accepts. */
  liveGuest: (code: string) => post<{ code: string }>(`/live/${encodeURIComponent(code)}/guest`),

  // suggestions (own only)
  createSuggestion: (text: string) =>
    post<unknown>('/suggestions', { text }).then((r) => one<Suggestion>(r, 'suggestion')),
  mySuggestions: () => get<unknown>('/suggestions/mine').then((r) => list<Suggestion>(r, 'suggestions')),
  /** Cycle 19: own suggestions whose status change the author hasn't seen yet. */
  // content updates (cycle 24): new worlds / skills the user has not been told about yet
  unseenContentUpdates: (o?: { signal?: AbortSignal }) =>
    get<unknown>('/content-updates/unseen', o).then((r) => list<ContentUpdate>(r, 'updates')),
  markContentUpdatesSeen: (ids: string[]) =>
    post<{ marked?: number } | null>('/content-updates/seen', { ids }).then((r) => (typeof r?.marked === 'number' ? r.marked : 0)),
  /** Report new worlds / skills as opened (clears their "New" badge from the next load on). */
  markContentOpened: (o: { world_keys?: string[]; skill_keys?: string[] }) =>
    post<{ marked?: number } | null>('/content-updates/opened', o).then((r) => (typeof r?.marked === 'number' ? r.marked : 0)),
  unseenSuggestions: (o?: { signal?: AbortSignal }) =>
    get<unknown>('/suggestions/unseen', o).then((r) => list<Suggestion>(r, 'suggestions')),
  markSuggestionsSeen: (ids: number[]) =>
    post<{ marked?: number } | null>('/suggestions/seen', { ids }).then((r) => (typeof r?.marked === 'number' ? r.marked : 0)),

  // admin
  adminSuggestions: (status: SuggestionFilter = 'all', o?: { signal?: AbortSignal }) =>
    get<unknown>(`/admin/suggestions?status=${status}`, o).then((r) => list<AdminSuggestion>(r, 'suggestions')),
  /** Admin list + the server's unfiltered `counts` (null when an older API omits them). */
  adminSuggestionsWithCounts: (status: SuggestionFilter = 'all', o?: { signal?: AbortSignal }) =>
    get<unknown>(`/admin/suggestions?status=${status}`, o).then((r) => {
      const c = (r as { counts?: unknown } | null)?.counts
      return {
        suggestions: list<AdminSuggestion>(r, 'suggestions'),
        counts: c && typeof c === 'object' && !Array.isArray(c) ? (c as Partial<SuggestionCounts>) : null,
      }
    }),
  reviewSuggestion: (id: number, b: SuggestionReview) =>
    patch<unknown>(`/admin/suggestions/${id}`, b).then((r) => one<AdminSuggestion>(r, 'suggestion')),
  /** Cycle 19: accepted → applied (`version` omitted → the server's running version). */
  markSuggestionApplied: (id: number, version?: string) =>
    post<unknown>(`/admin/suggestions/${id}/applied`, version ? { version } : {}).then((r) =>
      one<AdminSuggestion>(r, 'suggestion'),
    ),
  // classroom (cycle 33) — pupil side
  previewClass: (code: string) => post<ClassPreview>('/classes/preview', { code }),
  joinClass: (code: string) =>
    post<unknown>('/classes/join', { code, accept_privacy: true }).then((r) => one<JoinedClass>(r, 'class')),
  myClasses: () => get<unknown>('/classes').then((r) => list<JoinedClass>(r, 'classes')),
  leaveClass: (id: number) => request<void>('DELETE', `/classes/${id}`),
  myAssignments: (o?: { signal?: AbortSignal }) =>
    get<{ assignments?: PupilAssignment[]; done_total?: number } | null>('/classes/assignments', o).then((r) => ({
      assignments: Array.isArray(r?.assignments) ? r.assignments : [],
      done_total: typeof r?.done_total === 'number' ? r.done_total : 0,
    })),
  // classroom — teacher side (`/teacher/…`: 403 when not a teacher, 404 for others' classes)
  teacherClasses: () =>
    get<{ classes?: TeacherClass[]; limits?: Partial<ClassLimits> } | null>('/teacher/classes').then((r) => ({
      classes: Array.isArray(r?.classes) ? r.classes : [],
      limits: { teacher_classes: 10, class_pupils: 50, open_assignments: 20, ...(r?.limits ?? {}) } as ClassLimits,
    })),
  createClass: (name: string) => post<unknown>('/teacher/classes', { name }).then((r) => one<TeacherClass>(r, 'class')),
  teacherClass: (id: number) =>
    get<{ class: TeacherClass; pupils?: Pupil[] }>(`/teacher/classes/${id}`).then((r) => ({
      class: r.class,
      pupils: Array.isArray(r?.pupils) ? r.pupils : [],
    })),
  renameClass: (id: number, name: string) =>
    patch<unknown>(`/teacher/classes/${id}`, { name }).then((r) => one<TeacherClass>(r, 'class')),
  regenerateClassCode: (id: number) => post<unknown>(`/teacher/classes/${id}/code`).then((r) => one<TeacherClass>(r, 'class')),
  archiveClass: (id: number) => post<unknown>(`/teacher/classes/${id}/archive`).then((r) => one<TeacherClass>(r, 'class')),
  removePupil: (id: number, username: string) =>
    request<void>('DELETE', `/teacher/classes/${id}/pupils/${encodeURIComponent(username)}`),
  classWorld: (id: number, worldKey: string, o?: { signal?: AbortSignal }) =>
    get<WorldOverview>(`/teacher/classes/${id}/worlds/${encodeURIComponent(worldKey)}`, o).then((r) => ({
      ...r,
      skills: Array.isArray(r?.skills) ? r.skills : [],
    })),
  classAssignments: (id: number) =>
    get<unknown>(`/teacher/classes/${id}/assignments`).then((r) => list<TeacherAssignment>(r, 'assignments')),
  createAssignment: (id: number, b: NewAssignment) =>
    post<unknown>(`/teacher/classes/${id}/assignments`, b).then((r) => one<TeacherAssignment>(r, 'assignment')),
  closeAssignment: (id: number, assignmentId: number) =>
    post<unknown>(`/teacher/classes/${id}/assignments/${assignmentId}/close`).then((r) =>
      one<TeacherAssignment>(r, 'assignment'),
    ),
  // classroom admin (on /claude)
  adminTeachers: () => get<unknown>('/admin/teachers').then((r) => list<AdminTeacher>(r, 'teachers')),
  addTeacher: (username: string) =>
    request<unknown>('PUT', `/admin/teachers/${encodeURIComponent(username)}`).then((r) => one<AdminTeacher>(r, 'teacher')),
  removeTeacher: (username: string) => request<void>('DELETE', `/admin/teachers/${encodeURIComponent(username)}`),
  /** Cycle 47: whose password a reset would change (`login` = email or username). */
  findUser: (login: string) => post<{ username: string }>('/admin/users/find', { login }).then((r) => r.username),
  resetPassword: (login: string) => post<PasswordReset>('/admin/users/reset-password', { login }),
  claudeStatus: (o?: { signal?: AbortSignal }) => get<ClaudeStatus>('/claude/status', o),
  claudeControl: (action: ControlAction) =>
    post<{ control: Control }>('/claude/control', { action }).then((r) => r.control),
}
