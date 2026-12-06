import type { Figure } from '@/utils/figure'
// Types mirroring docs/API.md (v1)
import type { ThemePref } from '@/utils/theme'

export type Locale = 'en' | 'es' | 'eu' | 'ca' | 'gl'
/** Display order of the language switcher. */
export const LOCALES: Locale[] = ['eu', 'es', 'ca', 'gl', 'en']

export type L10n = Record<Locale, string>

export type ErrorCode =
  | 'validation_error'
  | 'invalid_credentials'
  | 'unauthorized'
  | 'password_change_required'
  | 'forbidden'
  | 'not_found'
  | 'email_taken'
  | 'username_taken'
  | 'method_not_allowed'
  | 'payload_too_large'
  | 'rate_limited'
  | 'internal'
  | 'cannot_friend_self'
  | 'already_friends'
  | 'request_pending'
  | 'too_many_pending' // cycle 9: 20 pending outgoing friend requests (429)
  | 'network' // client-side: request never reached the server / no JSON

export interface User {
  id: number
  username: string
  email: string
  is_admin: boolean
  must_change_password: boolean
  locale: Locale
  xp: number
  level: number
  streak_days: number
  created_at: string
  /** Listed on other players' leaderboards (default true). Older APIs may omit it. */
  show_on_leaderboard?: boolean
  /** Pending friend requests received (cycle 8, for the nav badge). Older APIs omit it. */
  incoming_friend_requests?: number
  /** Colour theme (cycle 9, default `system`). Older APIs omit it. */
  theme?: ThemePref
}

export interface Health {
  ok: boolean
  version: string
}

export interface Skill {
  id: number
  key: string
  order: number
  title: L10n
  description: L10n
  unlocked: boolean
  stars: number
  best_score: number
  /** Fastest finished session with ≥1 star, in ms (server clock). Null/absent = no time yet. */
  best_time_ms?: number | null
  /** The user has opened this skill's lesson (cycle 7). Absent on older APIs = treat as seen. */
  lesson_seen?: boolean
}

export interface World {
  id: number
  key: string
  order: number
  title: L10n
  description: L10n
  unlocked: boolean
  skills: Skill[]
}

export interface Curriculum {
  worlds: World[]
}

/** Which keys the answer pad should offer (optional; absent = generic numeric pad). */
export type InputType = 'integer' | 'decimal' | 'fraction' | 'ratio' | 'choice'

export interface Question {
  id: string
  index: number
  kind: 'numeric' | 'choice'
  prompt: L10n
  expression: string
  choices: string[] | null
  input?: InputType | null
  /** Drawing for the question (cycle 10, world 8); null/absent = none. See utils/figure.ts. */
  figure?: Figure | null
}

export interface PracticeSession {
  session_id: string
  skill_id: number
  total: number
  questions: Question[]
}

/** Why a wrong answer is wrong (cycle 7): a typical-error code + a friendly message. */
export interface Diagnosis {
  code: string
  message: L10n
}

export interface AnswerResult {
  correct: boolean
  correct_answer: string
  explanation: L10n | null
  answered: number
  correct_count: number
  /** Wrong answers only; null/absent when no heuristic fits. */
  diagnosis?: Diagnosis | null
}

// ---- Lessons (cycle 7) ----
export interface LessonExampleStep {
  text: L10n
  expression: string | null
}

export interface Lesson {
  skill_id: number
  title: L10n
  intro: L10n
  steps: L10n[]
  example: {
    prompt?: L10n | null
    expression: string
    /** The example's drawing (cycle 10); null/absent = none. */
    figure?: Figure | null
    steps: LessonExampleStep[]
    answer: string
  }
  tips: L10n[]
  common_mistakes: L10n[]
}

/** One question of `GET /sessions/{id}/review`. */
export interface ReviewQuestion {
  id?: string
  index?: number
  prompt?: L10n | null
  expression: string
  /** Drawing of the question (cycle 10). */
  figure?: Figure | null
  your_answer: string | null
  /** null for unanswered questions of an unfinished session. */
  correct_answer: string | null
  /** null = not answered. */
  correct: boolean | null
  explanation: L10n | null
  diagnosis?: Diagnosis | null
}

export interface SessionReview {
  session_id?: string
  skill_id?: number
  questions: ReviewQuestion[]
}

export interface FinishResult {
  correct_count: number
  total: number
  stars: number
  xp_gained: number
  total_xp: number
  level: number
  level_up: boolean
  streak_days: number
  unlocked_skill_ids: number[]
  /** Badges awarded by this session (empty / absent when none). */
  new_badges?: Badge[]
  /** Session duration (finished_at − started_at, server clock). */
  duration_ms?: number
  /** This session set the user's best time for the skill (also true for the first qualifying time). */
  new_record?: boolean
}

// ---- Suggestions (one-way user → team; never shown to other users) ----
export type SuggestionStatus = 'pending' | 'accepted' | 'rejected'
export const SUGGESTION_STATUSES: SuggestionStatus[] = ['pending', 'accepted', 'rejected']
export const SUGGESTION_MIN = 10
export const SUGGESTION_MAX = 1000
export const SUGGESTION_MAX_PENDING = 5

export interface Suggestion {
  id: number
  text: string
  status: SuggestionStatus | string
  reason: string | null
  created_at: string
  reviewed_at: string | null
}

export interface AdminSuggestion extends Suggestion {
  username: string
  locale: Locale | string
}

export type SuggestionCounts = Record<SuggestionStatus, number>

export type SuggestionFilter = SuggestionStatus | 'all'
export type SuggestionReview = { status: 'accepted' | 'rejected'; reason?: string }

// ---- Badges ----
export interface BadgeProgress {
  current: number
  target: number
}

export interface Badge {
  key: string
  /** Icon key; the SPA draws its own SVG for it. */
  icon: string
  title: L10n
  description: L10n
  category: string
  earned_at: string | null
  progress: BadgeProgress | null
}

export interface BadgesResponse {
  badges: Badge[]
}

// ---- Leaderboards ----
export type LeaderboardPeriod = 'week' | 'all'
export const LEADERBOARD_PERIODS: LeaderboardPeriod[] = ['week', 'all']

export interface LeaderboardEntry {
  rank: number
  username: string
  level: number
  xp: number
}

export type LeaderboardScope = 'global' | 'friends'
export const LEADERBOARD_SCOPES: LeaderboardScope[] = ['global', 'friends']

export interface Leaderboard {
  period: LeaderboardPeriod
  /** Echo of the requested scope (cycle 8). */
  scope?: LeaderboardScope
  /** Monday 00:00 Europe/Madrid (week only). */
  week_start?: string
  /** Next Monday 00:00 Europe/Madrid = when the weekly board resets (week only). */
  week_end?: string
  entries: LeaderboardEntry[]
  me: { rank: number; xp: number } | null
}

// ---- Friends (cycle 8; no chat or free text between users) ----
export const USERNAME_RE = /^[A-Za-z0-9_]{3,24}$/

export interface IncomingRequest {
  id: number
  username: string
  level: number
  created_at: string
}

export interface OutgoingRequest {
  id: number
  username: string
  created_at: string
}

export interface FriendRequests {
  incoming: IncomingRequest[]
  outgoing: OutgoingRequest[]
}

export interface Friend {
  username: string
  level: number
  xp: number
  weekly_xp: number
  streak_days: number
  stars_total: number
  badges_count: number
  /** UTC date `YYYY-MM-DD` of the last finished session, or null. */
  last_active_date: string | null
  since: string
}

export type SendRequestResult =
  | { status: 'pending'; request: OutgoingRequest }
  | { status: 'accepted'; friend: Friend }

export interface Stats {
  xp: number
  level: number
  streak_days: number
  stars_total: number
  skills_completed: number
  sessions_played: number
  accuracy: number
}

// ---- Claude admin ----
export type ClaudeState =
  | 'planning'
  | 'developing'
  | 'testing'
  | 'fixing'
  | 'deploying'
  | 'idle'
  | 'paused'
export type AgentName = 'manager' | 'frontend' | 'backend' | 'tester'
export const AGENT_NAMES: AgentName[] = ['manager', 'frontend', 'backend', 'tester']

export interface AgentStatus {
  state: 'working' | 'waiting' | 'idle' | string
  task: string
  updated_at: string
}

export interface CurrentTask {
  title: string
  description: string
  branch: string
  started_at: string
}

export interface ClaudeStatusFile {
  state: ClaudeState | string
  cycle: number
  current_task: CurrentTask | null
  agents: Partial<Record<AgentName, AgentStatus>>
  updated_at: string
}

export interface HistoryEntry {
  cycle: number
  title: string
  summary: string
  branch: string
  commit: string
  merged_at: string
  qa_rounds: number
}

export type PlanStatus = 'planned' | 'in_progress' | 'done'
export interface Plan {
  id: string | number
  title: string
  description: string
  priority: 'high' | 'medium' | 'low' | string
  status: PlanStatus | string
}

export interface Control {
  stop_requested: boolean
  updated_at: string
  updated_by: string
}

export interface ClaudeStatus {
  status: ClaudeStatusFile
  history: HistoryEntry[]
  plans: Plan[]
  control: Control
}

export type ControlAction = 'stop_after_current' | 'resume'
