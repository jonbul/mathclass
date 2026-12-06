// Types mirroring docs/API.md (v1)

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
}

export interface PracticeSession {
  session_id: string
  skill_id: number
  total: number
  questions: Question[]
}

export interface AnswerResult {
  correct: boolean
  correct_answer: string
  explanation: L10n | null
  answered: number
  correct_count: number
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

export interface Leaderboard {
  period: LeaderboardPeriod
  /** Monday 00:00 Europe/Madrid (week only). */
  week_start?: string
  /** Next Monday 00:00 Europe/Madrid = when the weekly board resets (week only). */
  week_end?: string
  entries: LeaderboardEntry[]
  me: { rank: number; xp: number } | null
}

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
