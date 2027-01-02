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
  | 'exam_not_needed' // cycle 11: exam passed / world already unlocked (409)
  | 'exam_in_progress' // cycle 11: another exam is running (409, + exam_id, world_key)
  | 'exam_expired' // cycle 11: answer after expires_at (409)
  | 'exam_cooldown' // cycle 11: 24 h after a failed exam (429, + retry_at)
  | 'not_friends' // cycle 12: duels only between friends (403)
  | 'duel_skill_locked' // cycle 12: skill not open for both (409, + locked_for)
  | 'duel_exists' // cycle 12: one open duel per pair (409, + duel_id)
  | 'duel_wrong_state' // cycle 12: action not allowed in this duel state (409)
  | 'duel_expired' // cycle 12: answer past the play deadline (409)
  | 'already_reacted' // cycle 12: one reaction per player (409)
  | 'too_many_duels' // cycle 12: 5 open duels (429, + limit_for)
  | 'daily_done' // cycle 14: today's daily challenge is already finished (409)
  | 'daily_expired' // cycle 14: answer past the daily challenge's expires_at (409)
  | 'admin_cannot_delete' // cycle 15: DELETE /me by the admin (403)
  | 'admin_cannot_reset' // cycle 47: resetting an administrator's password (403)
  | 'confirm_mismatch' // cycle 15: DELETE /me `confirm` is not the username (400)
  | 'no_mistakes' // cycle 16: POST /mistakes/start with no open topic (409)
  | 'question_mismatch' // cycle 31: the answer was for another question than the server's current one (409, current_index)
  | 'invalid_answer' // cycle 21: malformed match / order / number_line answer (400; question not consumed)
  | 'suggestion_wrong_state' // cycle 19: review/mark applied in the wrong state (409)
  | 'limit_reached' // cycle 33: a classroom limit (409, + limit, max)
  | 'own_class' // cycle 33: a teacher joining their own class (409)
  | 'already_member' // cycle 33: already in that class (409)
  | 'class_archived' // cycle 33: write on an archived class (409)
  | 'assignment_exists' // cycle 33: the same skill / exam is already open in the class (409)
  | 'assignment_closed' // cycle 33: closing a closed assignment (409)
  | 'live_room_open' // cycle 51: the host already has an open Live Match room (409, + code)
  | 'live_busy' // cycle 51: too many Live Match rooms on the server (429)
  | 'live_not_joinable' // cycle 52: a guest cannot come in now (409, + reason)
  | 'already_logged_in' // cycle 52: "play as a guest" with a session (409)
  | 'network' // client-side: request never reached the server / no JSON

/** What the player says about their age (cycle 57); under 14 only with a parent's permission. */
export interface AgeAnswer {
  group: '14plus' | 'under14'
  parent_consent: boolean
}

export interface User {
  id: number
  username: string
  email: string
  is_admin: boolean
  must_change_password: boolean
  /** The player hasn't said yet whether they are 14 or older (cycle 57): ask on /age. Older APIs omit it. */
  needs_age?: boolean
  locale: Locale
  xp: number
  level: number
  streak_days: number
  created_at: string
  /** Listed on other players' leaderboards (new accounts: false, since cycle 57). Older APIs may omit it. */
  show_on_leaderboard?: boolean
  /** Pending friend requests received (cycle 8, for the nav badge). Older APIs omit it. */
  incoming_friend_requests?: number
  /** Colour theme (cycle 9, default `system`). Older APIs omit it. */
  theme?: ThemePref
  /** Open duels waiting for the user to act (cycle 12, for the nav badge). Older APIs omit it. */
  duels_waiting?: number
  /** Today's (Madrid day) daily challenge is not done yet (cycle 14, for the nav dot). Older APIs omit it. */
  daily_challenge_pending?: boolean
  /** The admin made this user a teacher (cycle 33): shows "My classes". Older APIs omit it. */
  is_teacher?: boolean
  /** Preferred Learn view (cycle 34): `planets`, `map`, or null = automatic. Older APIs omit it. */
  learn_view?: LearnViewPref | null
  /** Weekly goal (cycle 36): null = no goal. Older APIs omit it. */
  weekly_goal?: WeeklyGoal | null
  /** This week's progress toward the goal (cycle 36). Older APIs omit it. */
  weekly_progress?: WeeklyProgress | null
  /** Streak shields held, 0–2 (cycle 36). Older APIs omit it. */
  streak_shields?: number
  /** A shield saved the streak: the number of streak days it saved, until acknowledged (cycle 36). */
  shield_used_notice?: number | null
  /** The player's avatar (cycle 40): null = the default. Older APIs omit it. */
  avatar?: AvatarSpec | null
}

// ---- Avatar & cosmetics (cycle 40) ----
/** One avatar: a part id per slot (docs/API.md → Avatar). */
export interface AvatarSpec {
  face: string
  hair: string
  hair_color: string
  eyes: string
  mouth: string
  accessory: string
  background: string
  frame: string
}
export type AvatarConditionKind = 'worlds_completed' | 'streak' | 'badges' | 'level' | 'world_completed'
/** How a lockable part is earned; clients tolerate unknown kinds (just the lock). */
export interface AvatarCondition {
  kind: AvatarConditionKind | string
  target?: number
  world_key?: string
}
export interface AvatarPart {
  id: string
  unlocked: boolean
  /** null for free parts; set for lockable parts (also once unlocked). */
  condition: AvatarCondition | null
  /** `{current, target}` while locked, null once unlocked. */
  progress: { current: number; target: number } | null
}
export interface AvatarCategory {
  key: string
  parts: AvatarPart[]
}
/** GET /api/me/avatar-parts */
export interface AvatarParts {
  avatar: AvatarSpec
  categories: AvatarCategory[]
}

// ---- Weekly goals & streak shields (cycle 36) ----
export type WeeklyGoalKind = 'sessions' | 'stars'
export interface WeeklyGoal {
  kind: WeeklyGoalKind
  target: number
}
export interface WeeklyProgress {
  /** Monday of the week, `YYYY-MM-DD` (UTC days, like the streak). */
  week_start: string
  value: number
  reached: boolean
}
/** One week of `GET /me/weekly-history` (newest first or oldest first: the client sorts). */
export interface WeeklyHistoryWeek {
  week_start: string
  goal: WeeklyGoal | null
  value: number
  reached: boolean
}
/**
 * Fields a finished practice / mistakes session adds (cycle 36; the daily challenge does not count).
 * All optional: older APIs omit them.
 */
export interface WeeklyFinishFields {
  weekly_progress?: WeeklyProgress | null
  weekly_goal?: WeeklyGoal | null
  weekly_goal_reached_now?: boolean
  /** XP of the weekly-goal bonus, 0 or 30 (in `total_xp` / `level`, not in `xp_gained`). */
  weekly_bonus_xp?: number
  shield_earned?: boolean
  /** Shields held after this finish. */
  streak_shields?: number
  /** Shields spent by this finish to bridge missed days (then `shield_used_notice` is set). */
  shields_spent?: number
}
/** `PATCH /me` with `weekly_goal`: the goal can be reached at once (cycle 36). */
export interface WeeklyGoalUpdate {
  user: User
  weekly_goal_reached_now?: boolean
  shield_earned?: boolean
  weekly_bonus_xp?: number
}

/** Learn page views (cycle 34): the planet overview or the full long map. */
export type LearnViewPref = 'planets' | 'map'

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
  /** New content the player has not opened yet (cycle 24): shows a "New" badge. Absent = not new. */
  is_new?: boolean
}

export interface World {
  id: number
  key: string
  order: number
  title: L10n
  description: L10n
  unlocked: boolean
  /** The user passed this world's skip exam (cycle 11). Absent on older APIs. */
  unlocked_by_exam?: boolean
  /** Skip-exam status (cycle 11). Absent on older APIs = no exam card. */
  exam?: ExamStatus | null
  /** A newly added world the player has not opened yet (cycle 24). Absent on older APIs = not new. */
  is_new?: boolean
  skills: Skill[]
}

// ---- Content updates (cycle 24): "New in MathClass" notices ----
export type ContentUpdateKind = 'world' | 'skills'
export interface ContentUpdate {
  /** Stable id, e.g. "2026-12-world-12" (ids grow over time; the seen state is kept per id). */
  id: string
  /** ISO date of the release. */
  date: string
  kind: ContentUpdateKind
  /** World the new content lives in ("Take me there" scrolls to it). */
  world_key: string | null
  /** New skills (kind "skills"; may also list the skills of a new world). */
  skill_keys: string[]
  /** World key of each `skill_keys` entry (cycle 26: a skills update may span several worlds). */
  skill_worlds?: string[]
  /** Already in the user's language; a full L10n object is accepted too. */
  title: string | Partial<L10n>
  body: string | Partial<L10n>
}

// ---- World skip exams (cycle 11) ----
export type ExamReason =
  | 'first_world'
  | 'passed'
  | 'already_unlocked'
  | 'previous_world_locked'
  | 'in_progress'
  | 'other_exam_in_progress'
  | 'cooldown'

export interface ActiveExam {
  exam_id: string
  world_key: string
  expires_at: string
}

export interface ExamStatus {
  world_id: number
  world_key: string
  has_exam: boolean
  available: boolean
  /** Why it is not available (null when available); unknown future reasons are tolerated. */
  reason: ExamReason | string | null
  passed: boolean
  passed_at: string | null
  retry_at: string | null
  active_exam: ActiveExam | null
  total: number
  time_limit_minutes: number
  cooldown_hours: number
  /** Repeating a finished world's exam to review it (cycle 58); null or absent = not offered. */
  review?: 'available' | 'in_progress' | 'other_exam_in_progress' | null
}

export interface ExamQuestion extends Question {
  skill_id?: number
}

export interface ExamSession {
  exam_id: string
  world_id: number
  world_key: string
  total: number
  started_at: string
  expires_at: string
  /** A finished world's exam, repeated to review it (cycle 58). */
  review?: boolean
  questions: ExamQuestion[]
}

export interface ExamFinishResult {
  exam_id: string
  world_id: number
  world_key: string
  correct_count: number
  total: number
  passed: boolean
  expired: boolean
  unlocked_skill_ids: number[]
  retry_at: string | null
  new_badges?: Badge[]
  duration_ms?: number
  review?: boolean
}

export interface ExamReviewQuestion extends ReviewQuestion {
  skill_id?: number
  /** Used when present to resume choice / interactive questions. */
  choices?: string[] | null
  input?: InputType | null
}

export interface ExamReview {
  exam_id: string
  world_id: number
  world_key: string
  finished: boolean
  passed: boolean | null
  expired: boolean
  review?: boolean
  total: number
  answered: number
  correct_count: number
  started_at: string
  expires_at: string
  questions: ExamReviewQuestion[]
}

export interface Curriculum {
  worlds: World[]
}

/** Which keys the answer pad should offer (optional; absent = generic numeric pad). */
export type InputType = 'integer' | 'decimal' | 'fraction' | 'ratio' | 'time' | 'point' | 'choice' | 'match' | 'order' | 'number_line' | 'matrix'

/** `input: "matrix"` (cycle 30, world 16): the size of the grid the answer is typed into (1–4 each). */
export interface MatrixInputData {
  rows: number
  cols: number
}

/** Question kinds; match / order / number_line since cycle 21 (see utils/interactive.ts). */
export type QuestionKind = 'numeric' | 'choice' | 'match' | 'order' | 'number_line'

/** `kind: "match"`: relate each left item to one right item (3–4 each, `right` shuffled). */
export interface MatchData {
  left: string[]
  right: string[]
}
/** `kind: "order"`: sort the items (3–5, shuffled, all distinct). */
export interface OrderData {
  items: string[]
  direction: 'asc' | 'desc'
}
/** `kind: "number_line"`: place the value on a tick (min + k·step); `labels` = printed tick values. */
export interface NumberLineData {
  min: string
  max: string
  step: string
  labels: string[]
}

/** The structured data of the interactive kinds (absent / null for the classic ones). */
export interface InteractiveFields {
  match?: MatchData | null
  order?: OrderData | null
  number_line?: NumberLineData | null
}

export interface Question extends InteractiveFields {
  id: string
  index: number
  kind: QuestionKind
  prompt: L10n
  expression: string
  choices: string[] | null
  /** Labels to show instead of the raw choices (cycle 24; same order). See utils/choiceLabels.ts. */
  choice_labels?: L10n[] | null
  input?: InputType | null
  /** Drawing for the question (cycle 10, world 8); null/absent = none. See utils/figure.ts. */
  figure?: Figure | null
  /** Grid size of an `input: "matrix"` question (cycle 30); absent otherwise. See utils/matrix.ts. */
  matrix?: MatrixInputData | null
}

export interface PracticeSession {
  session_id: string
  skill_id: number
  total: number
  questions: Question[]
  /** Since cycle 16: `practice`, or `mistakes` for "Fix my mistakes" sessions. */
  kind?: SessionKind
}

export type SessionKind = 'practice' | 'mistakes'

// ---- "Fix my mistakes" (cycle 16) ----
/** One mistake topic: a skill + a diagnosis code (null = "other mistakes on this skill"). */
export interface MistakeTopic {
  skill_id: number
  skill_key: string
  world_key: string
  skill_title: L10n
  code: string | null
  label: L10n
  count: number
  last_seen: string
  fixed_progress: number
  fixed_target: number
}

export interface MistakesOverview {
  topics: MistakeTopic[]
  open_count: number
  fixed_total: number
  window_days: number
  max_topics: number
  session_size: number
  fixed_target: number
}

/** The topic a mistakes-session question belongs to. */
export interface TopicRef {
  skill_id: number
  code: string | null
}

export interface MistakesQuestion extends Question {
  skill_id: number
  topic: TopicRef
}

export interface MistakesSession {
  session_id: string
  kind: 'mistakes'
  skill_id: number
  total: number
  topics: MistakeTopic[]
  questions: MistakesQuestion[]
}

/** `topic` of an answer in a mistakes session: the topic after this answer. */
export interface AnswerTopic extends TopicRef {
  fixed_progress: number
  fixed_target: number
  fixed: boolean
  just_fixed: boolean
}

export interface FixedTopic {
  skill_id: number
  skill_key: string
  skill_title: L10n
  code: string | null
  label: L10n
}

/** Why a wrong answer is wrong (cycle 7): a typical-error code + a friendly message. */
export interface Diagnosis {
  code: string
  message: L10n
}

export interface AnswerResult {
  correct: boolean
  /** null in exam / daily / duel (the answers are only revealed in the end-of-run review). */
  correct_answer: string | null
  explanation: L10n | null
  answered: number
  correct_count: number
  /** Wrong answers only; null/absent when no heuristic fits. */
  diagnosis?: Diagnosis | null
  /** Mistakes sessions only (cycle 16). */
  topic?: AnswerTopic | null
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
  /**
   * The neighbouring lessons in curriculum order (cycle 17). `null` = none (first / last skill);
   * absent on older APIs (the lesson page then works them out from the curriculum).
   */
  next?: LessonNeighbour | null
  prev?: LessonNeighbour | null
  /** Lessons worth opening from this one (cycle 37), e.g. find_angle → triangle_angle_sum; absent / [] = none. */
  related?: LessonNeighbour[]
  /** "In real life" (cycle 39): 1-2 situations where the topic is used; absent / [] = no card. */
  real_life?: RealLifeEntry[]
  /** Icon key of the "In real life" card (an unknown key shows 💡). */
  real_life_icon?: string | null
}

/** One "In real life" situation; the optional example's answer is hidden until "Show answer". */
export interface RealLifeEntry {
  text: string | Partial<L10n>
  example?: { question: string | Partial<L10n>; answer: string | Partial<L10n> } | null
}

/** Next / previous lesson link (cycle 17). */
export interface LessonNeighbour {
  skill_id: number
  title: L10n
  /** That skill's world (differs from this lesson's world → the next world). */
  world_id?: number
  unlocked: boolean
}

/**
 * One question of `GET /sessions/{id}/review`. Interactive questions (cycle 21) also carry their
 * `kind` and structured data, so the review can show the arrangement of both answers.
 */
export interface ReviewQuestion extends InteractiveFields {
  id?: string
  index?: number
  kind?: QuestionKind
  prompt?: L10n | null
  expression: string
  /** Drawing of the question (cycle 10). */
  figure?: Figure | null
  /** Choice questions (cycle 24): the raw choices and their labels, to show answers as labels. */
  choices?: string[] | null
  choice_labels?: L10n[] | null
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

export interface FinishResult extends WeeklyFinishFields {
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
  /** Since cycle 16. */
  kind?: SessionKind
  /** Mistakes sessions only: topics fixed by this session's answers, in fix order. */
  topics_fixed?: FixedTopic[]
  /** Cycle 40: lockable avatar parts unlocked (announced once), usually empty. */
  new_cosmetics?: string[]
}

// ---- Suggestions (one-way user → team; never shown to other users) ----
export type SuggestionStatus = 'pending' | 'accepted' | 'rejected' | 'applied'
/** `applied` since cycle 19 (only an accepted suggestion becomes applied; final). */
export const SUGGESTION_STATUSES: SuggestionStatus[] = ['pending', 'accepted', 'rejected', 'applied']
/** Max length of `version` for POST /admin/suggestions/{id}/applied. */
export const APPLIED_VERSION_MAX = 40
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
  /** Since cycle 19 (absent on older APIs): set only when `status` is `applied`. */
  applied_at?: string | null
  applied_version?: string | null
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
  /** Cycle 40. Older APIs omit it. */
  avatar?: AvatarSpec | null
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
  avatar?: AvatarSpec | null
}

export interface OutgoingRequest {
  id: number
  username: string
  created_at: string
  avatar?: AvatarSpec | null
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
  avatar?: AvatarSpec | null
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
export type AgentName = 'manager' | 'backend' | 'frontend' | 'tester' | 'infra'
/** Display order of the team on /claude (cycle 31: Infra, Sonnet, joins). */
export const AGENT_NAMES: AgentName[] = ['manager', 'backend', 'frontend', 'tester', 'infra']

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

/** `idea` (cycle 23): tentative, not fixed; any other value is shown as an idea too. */
export type PlanStatus = 'planned' | 'in_progress' | 'done' | 'idea'
export interface Plan {
  id: string | number
  title: string
  description: string
  priority: 'high' | 'medium' | 'low' | string
  status: PlanStatus | string
  /** Done items (cycle 29): when the cycle that finished it was deployed, and which cycle. */
  done_at?: string | null
  cycle?: number | null
  commit?: string | null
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

// ---- Friend duels (cycle 12, docs/API.md "Duels"). No free text between users: only enums. ----
export type DuelStatus = 'pending' | 'active' | 'finished' | 'declined' | 'cancelled' | 'expired'
export type DuelAction = 'respond' | 'play' | 'resume' | 'wait' | 'none'
export type DuelOutcome = 'win' | 'loss' | 'draw'
export type DuelEndReason = 'played' | 'forfeit' | 'declined' | 'cancelled' | 'unfriended' | 'expired'
export type DuelReaction = 'well_played' | 'rematch' | 'good_game'

export interface DuelSide {
  state: 'not_started' | 'playing' | 'finished'
  correct_count: number | null
  duration_ms: number | null
  deadline: string | null
}

export interface DuelSkill {
  id: number
  key: string
  world_key: string
  title: L10n
}

export interface Duel {
  id: string
  status: DuelStatus
  role: 'challenger' | 'challenged'
  friend: { username: string; level: number; avatar?: AvatarSpec | null }
  skill: DuelSkill
  total: number
  created_at: string
  accepted_at: string | null
  expires_at: string | null
  ended_at: string | null
  action: DuelAction
  me: DuelSide
  friend_side: DuelSide
  outcome: DuelOutcome | null
  forfeit: boolean
  end_reason: DuelEndReason | null
  reactions: { me: DuelReaction | null; friend: DuelReaction | null }
  rematch_of: string | null
}

export interface DuelHeadToHead {
  username: string
  avatar?: AvatarSpec | null
  wins: number
  losses: number
  draws: number
}

export interface DuelStats {
  wins: number
  losses: number
  draws: number
  played: number
  head_to_head: DuelHeadToHead[]
}

export interface DuelList {
  duels: Duel[]
  stats: DuelStats
  waiting: number
}

export interface DuelPlay {
  duel_id: string
  total: number
  started_at: string
  deadline: string
  questions: Question[]
}

export interface DuelFinishResult {
  duel: Duel
  correct_count: number
  total: number
  duration_ms: number
  expired: boolean
  new_badges?: Badge[]
}

export interface DuelReviewQuestion extends ReviewQuestion {
  /** The friend's ✓/✗ (only once the duel is finished; null otherwise or when they left it blank). */
  friend_correct?: boolean | null
}

export interface DuelReview {
  duel_id: string
  finished: boolean
  total: number
  answered: number
  correct_count: number
  questions: DuelReviewQuestion[]
}

// ---- Daily challenge (cycle 14, docs/API.md "Daily challenge") ----
export type DailyState = 'new' | 'in_progress' | 'done'

export interface DailyStreak {
  current: number
  best: number
}

/** `GET /daily-challenge`: today's state. */
export interface DailyStatus {
  day: string
  state: DailyState
  challenge_id: string | null
  total: number
  time_limit_minutes: number
  started_at: string | null
  expires_at: string | null
  answered: number
  correct_count: number
  completed: boolean
  expired: boolean
  xp_gained: number | null
  /** Next Madrid midnight: when a new challenge becomes available. */
  next_challenge_at: string
  streak: DailyStreak
  xp_complete: number
  xp_bonus: number
  bonus_threshold: number
}

export interface DailyQuestion extends Question {
  skill_id?: number
}

/** `POST /daily-challenge/start`: today's challenge (new or resumed). */
export interface DailySession {
  challenge_id: string
  day: string
  total: number
  resumed: boolean
  started_at: string
  expires_at: string
  questions: DailyQuestion[]
}

export interface DailyFinishResult {
  challenge_id: string
  day: string
  correct_count: number
  total: number
  completed: boolean
  expired: boolean
  xp_gained: number
  total_xp: number
  level: number
  level_up: boolean
  streak: DailyStreak
  new_badges?: Badge[]
  duration_ms?: number
}

export interface DailyReview {
  challenge_id: string
  day: string
  finished: boolean
  completed: boolean
  expired: boolean
  total: number
  answered: number
  correct_count: number
  xp_gained: number | null
  started_at: string
  expires_at: string
  questions: (ReviewQuestion & { skill_id?: number })[]
}

// ---- Classroom (cycle 33): teacher classes, pupils, assignments. No free text between users. ----
export type ClassLimitName = 'teacher_classes' | 'joined_classes' | 'class_pupils' | 'open_assignments'
export interface TeacherClass {
  id: number
  name: string
  /** null once archived */
  join_code: string | null
  created_at: string
  archived_at: string | null
  /** archived_at + 30 days (deleted for good then); null while active */
  purge_at: string | null
  pupils: number
  open_assignments: number
}
export interface ClassLimits {
  teacher_classes: number
  class_pupils: number
  open_assignments: number
}
export interface WeakSkill {
  skill_id: number
  skill_key: string
  accuracy: number
  answers: number
}
/** Exactly what a teacher sees of a pupil (docs/API.md → Classroom). */
export interface Pupil {
  username: string
  /** Cycle 40. Older APIs omit it. */
  avatar?: AvatarSpec | null
  joined_at: string
  level: number
  stars_total: number
  last_active_date: string | null
  current_world: string | null
  sessions_this_week: number
  weak_skills: WeakSkill[]
}
export interface JoinedClass {
  id: number
  name: string
  teacher: string
  joined_at: string
}
export interface ClassPreview {
  class: { name: string; teacher: string }
  privacy?: Partial<L10n>
  shared?: string[]
}
export type AssignmentStatus = 'not_started' | 'in_progress' | 'done'
export type AssignmentKind = 'skill' | 'exam'
export interface TeacherAssignment {
  id: number
  kind: AssignmentKind
  skill_id: number | null
  skill_key: string | null
  world_key: string
  title: L10n
  due_date: string | null
  created_at: string
  closed_at: string | null
  counts: Record<AssignmentStatus, number>
  pupils: { username: string; status: AssignmentStatus }[]
}
export interface PupilAssignment {
  id: number
  class_id: number
  class_name: string
  kind: AssignmentKind
  skill_id: number | null
  skill_key: string | null
  world_key: string
  title: L10n
  due_date: string | null
  created_at: string
  status: AssignmentStatus
}
export interface WorldOverviewSkill {
  skill_id: number
  skill_key: string
  title: L10n
  /** pupils with exactly 0, 1, 2, 3 best stars */
  stars: [number, number, number, number]
  accuracy: number | null
  answers: number
}
export interface WorldOverview {
  world_key: string
  title: L10n
  pupils: number
  skills: WorldOverviewSkill[]
}
export interface AdminTeacher {
  username: string
  teacher_since: string
  classes: number
}
export type NewAssignment = ({ skill_key: string } | { exam_world_key: string }) & { due_date?: string | null }

// ---- printable worksheets (cycle 38, docs/API.md "Worksheets") ----
export type WorksheetCount = 10 | 20
/** The paper form of a practice question. */
export type WorksheetFormat = 'write' | 'choice' | 'match' | 'order' | 'number_line' | 'matrix'
export interface WorksheetLettered {
  letter: string
  text: string
}
export interface WorksheetChoice extends WorksheetLettered {
  label: L10n | null
}
export interface WorksheetAnswer {
  /** Always present: the printable answer (MathText). */
  text: string
  /** choice: the right option's letter (and its label when the options have labels). */
  letter: string | null
  label: L10n | null
  /** match: the partner letter of each left item; order: the letters in the asked order. */
  letters: string[] | null
}
export interface WorksheetQuestion {
  number: number
  format: WorksheetFormat | string
  input: InputType | null
  prompt: L10n
  instruction: L10n | null
  expression: string
  figure: Figure | null
  choices: WorksheetChoice[] | null
  match: { left: string[]; right: WorksheetLettered[] } | null
  order: { items: WorksheetLettered[]; direction: 'asc' | 'desc' } | null
  number_line: NumberLineData | null
  matrix: MatrixInputData | null
  answer: WorksheetAnswer
  working: L10n | null
}
export interface Worksheet {
  skill_id: number
  skill_key: string
  /** The skill title. */
  title: L10n
  world: { id: number; key: string; title: L10n }
  /** The sheet's code (printed in the footer): same skill + seed + count = same sheet. */
  seed: string
  count: number
  instructions: L10n
  questions: WorksheetQuestion[]
}

// ---- Offline practice (cycle 41, docs/API.md "Offline practice") ----
/** One signed, server-issued session of an offline pack. Questions carry no answers. */
export interface OfflinePackSession {
  offline_session_id: string
  skill_id: number
  total?: number
  questions: Question[]
  /** HMAC from the server: stored and sent back unchanged with the result. */
  signature: string
}

export interface OfflinePack {
  pack_id: string
  issued_at?: string
  /** ISO time: a session must be finished by then (7 days). */
  expires_at: string
  /** ISO time: results are accepted until then (expires_at + 7 days). */
  sync_until?: string
  /** The session must last at least this long per answered question. */
  min_ms_per_answer?: number
  sessions: OfflinePackSession[]
}

export interface OfflineAnswer {
  question_id: string
  answer: string
}

export interface OfflineResultBody {
  offline_session_id: string
  signature: string
  answers: OfflineAnswer[]
  started_at: string
  finished_at: string
}

export interface OfflineSyncBody {
  pack_id: string
  /** 1–9 entries. */
  results: OfflineResultBody[]
}

export type OfflineSyncError =
  | 'already_synced'
  | 'unknown_session'
  | 'bad_signature'
  | 'expired'
  | 'implausible_timing'
  | 'invalid_answers'

/** The outcome of one synced session, in request order. */
export interface OfflineSyncItem {
  offline_session_id: string
  status: 'credited' | 'rejected'
  error?: OfflineSyncError | string | null
  /** The finished practice session (review: GET /sessions/{session_id}/review); also for `already_synced`. */
  session_id?: string | null
  skill_id?: number
  credited_at?: string | null
  backdated?: boolean
  result?: (FinishResult & { credited_on?: string }) | null
}

export interface OfflineSyncResult {
  results: OfflineSyncItem[]
}

/** Answer of a password reset (cycle 47): the password is shown once and never kept. */
export interface PasswordReset {
  username: string
  temporary_password: string
  expires_at: string
}

// ---- Live Match (cycle 51, docs/cycles/cycle-51-contract.md) ----
export type LivePace = 'quick' | 'normal' | 'notebook'
export type LivePhase = 'lobby' | 'countdown' | 'question' | 'reveal' | 'sudden_intro' | 'results'
export type LiveReason = 'started' | 'full' | 'locked' | 'removed'

export interface LiveSettings {
  skill_ids: number[]
  questions: number
  pace: LivePace
  host_plays: boolean
  /** Cycle 52: people without an account may come in, and every name is hidden. Fixed when the room is made. */
  guests?: boolean
  /** Cycle 55: in the list of open rooms. When the room is made; afterwards with the `open` message. */
  open?: boolean
  /** Rooms with guests or made open: P1, P2… except who shows their name. */
  names_hidden?: boolean
}
/** GET /live/open: a room anybody with an account may join. Nothing about who is there. */
export interface LiveOpenRoom {
  code: string
  skill_ids: number[]
  questions: number
  pace: LivePace
  players: number
  max_players: number
}
/** Cycle 52: a topic for somebody without an account, who cannot read the curriculum. */
export interface LiveSkill {
  id: number
  key: string
  world_key: string
  title: L10n
}
/** GET /live/{code}: what somebody sees before joining. */
export interface LivePreview {
  code: string
  host: { name: string; avatar?: AvatarSpec | null }
  phase: LivePhase
  players: number
  max_players: number
  skill_ids: number[]
  questions: number
  pace: LivePace
  can_join: boolean
  /** I am in the room (a reload). */
  member?: boolean
  reason: LiveReason | null
  guests?: boolean
  names_hidden?: boolean
  /** Only without a session. */
  skills?: LiveSkill[] | null
}
/** A room member. `id` is the member's number in the room, never a user id. */
export interface LivePlayer {
  id: number
  name: string
  avatar?: AvatarSpec | null
  host: boolean
  connected: boolean
  plays: boolean
  /** Has no account: only the host of a guest room gets it. */
  guest?: boolean
}
export interface LiveMe {
  id: number
  name?: string
  guest?: boolean
  /** Where names are hidden, the others see mine. */
  shows_name?: boolean
  host: boolean
  plays: boolean
  score: number
  position: number | null
  tries_left: number | null
  done: boolean
  correct: boolean | null
  /** Points of the round: known at the reveal. */
  points: number | null
  in_sudden_death: boolean
}
export interface LiveTopEntry {
  id: number
  name: string
  avatar?: AvatarSpec | null
  score: number
  position: number
}
export interface LiveTopic {
  skill_id: number
  new_to_me: boolean
  /** Players who have not opened it yet: only the host gets it. */
  new_to?: number | null
}
/** The full personal snapshot; the client only draws the last one. Fields outside the phase are null. */
export interface LiveState {
  type: 'state'
  code: string
  phase: LivePhase
  me: LiveMe
  settings: LiveSettings
  locked: boolean
  max_players: number
  player_count: number
  connected_count: number
  players: LivePlayer[] | null
  topics: LiveTopic[] | null
  /** Only for a guest. */
  skills?: LiveSkill[] | null
  /** Nobody with an account is here to run the match: wait. */
  host_away?: boolean
  round: number | null
  sudden_death: boolean
  sudden_round: number | null
  ends_in_ms: number | null
  question: Question | null
  answered: number | null
  answering: number | null
  answer: string | null
  explanation: L10n | null
  round_first: { id: number; name: string } | null
  top: LiveTopEntry[] | null
  top_more?: number | null
  winners: number[] | null
  expires_in_ms: number | null
}
export type LiveServerMessage =
  | LiveState
  | { type: 'progress'; answered: number; answering: number; ends_in_ms: number }
  | { type: 'answer_result'; round: number; correct: boolean; tries_left: number }
  | { type: 'invalid_answer'; round: number }
  | { type: 'reaction'; id: number; name: string; reaction: DuelReaction }
  | { type: 'error'; code: string }
export type LiveClientMessage =
  | { type: 'answer'; round: number; answer: string; elapsed_ms: number }
  | { type: 'start' | 'end' | 'again' | 'leave' }
  | { type: 'lock'; locked: boolean }
  | { type: 'open'; open: boolean }
  | { type: 'show_name'; show: boolean }
  | { type: 'remove'; id: number }
  | ({ type: 'settings' } & LiveSettings)
  | { type: 'reaction'; reaction: DuelReaction }
