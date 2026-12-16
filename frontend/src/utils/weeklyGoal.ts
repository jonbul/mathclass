import type { User, WeeklyFinishFields, WeeklyGoal, WeeklyGoalKind, WeeklyHistoryWeek } from '@/api/types'

/**
 * Weekly goals & streak shields (cycle 36). The week runs Monday to Sunday in UTC days, like the
 * practice streak (docs/API.md). Pure helpers: the components and the auth store use them.
 */

/** The choices of the goal sheet, in order. */
export const GOAL_CHOICES: Record<WeeklyGoalKind, readonly number[]> = {
  sessions: [3, 5, 7],
  stars: [5, 10, 20],
}
/** What the "Set a weekly goal" prompt suggests. */
export const SUGGESTED_GOAL: WeeklyGoal = { kind: 'sessions', target: 3 }
/** The bonus when the API does not say (docs: suggested 30 XP). */
export const WEEKLY_BONUS_XP = 30
/** At most this many shields are held. */
export const MAX_SHIELDS = 2
/** Weeks shown on the Profile. */
export const HISTORY_WEEKS = 8

export function isGoalKind(v: unknown): v is WeeklyGoalKind {
  return v === 'sessions' || v === 'stars'
}

/** A goal from the API, or null when missing / not one of the choices. */
export function validGoal(g: unknown): WeeklyGoal | null {
  if (!g || typeof g !== 'object') return null
  const { kind, target } = g as Partial<WeeklyGoal>
  if (!isGoalKind(kind) || typeof target !== 'number' || !Number.isInteger(target) || target <= 0) return null
  return { kind, target }
}

export function sameGoal(a: WeeklyGoal | null | undefined, b: WeeklyGoal | null | undefined): boolean {
  if (!a || !b) return !a && !b
  return a.kind === b.kind && a.target === b.target
}

/** `YYYY-MM-DD` of the Monday (UTC) of the week holding `d`. */
export function weekStartOf(d: Date): string {
  const day = (d.getUTCDay() + 6) % 7 // Monday 0 … Sunday 6
  const m = new Date(Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate() - day))
  return m.toISOString().slice(0, 10)
}

export interface GoalState {
  goal: WeeklyGoal
  value: number
  /** What the text shows: the value, at most the target ("3/3" once reached, not "4/3"). */
  shown: number
  target: number
  /** 0…1 for the ring. */
  ratio: number
  reached: boolean
}

/**
 * The progress to show for `user`'s goal, or null when there is no goal. A `weekly_progress` of an
 * older week (the page stayed open over Sunday night) counts as 0 for the new week.
 */
export function goalState(user: Pick<User, 'weekly_goal' | 'weekly_progress'> | null | undefined, now = new Date()): GoalState | null {
  const goal = validGoal(user?.weekly_goal)
  if (!goal) return null
  const p = user?.weekly_progress
  const current = !!p && (!p.week_start || p.week_start >= weekStartOf(now))
  const value = current ? Math.max(0, Math.floor(Number(p.value) || 0)) : 0
  const reached = current && (!!p.reached || value >= goal.target)
  return { goal, value, shown: Math.min(value, goal.target), target: goal.target, ratio: Math.min(1, value / goal.target), reached }
}

/** Shields held, clamped to 0…MAX_SHIELDS (0 for older APIs). */
export function shieldCount(user: Pick<User, 'streak_shields'> | null | undefined): number {
  const n = Math.floor(Number(user?.streak_shields) || 0)
  return Math.max(0, Math.min(MAX_SHIELDS, n))
}

/** Streak days the spent shield saved (the one-time notice), or 0 when there is none. */
export function shieldNotice(user: Pick<User, 'shield_used_notice'> | null | undefined): number {
  const n = Math.floor(Number(user?.shield_used_notice) || 0)
  return n > 0 ? n : 0
}

/** The user fields a finish response changes (only the ones it carries). */
export function weeklyPatch(r: WeeklyFinishFields | null | undefined): Partial<Pick<User, 'weekly_progress' | 'weekly_goal' | 'streak_shields'>> {
  const out: Partial<Pick<User, 'weekly_progress' | 'weekly_goal' | 'streak_shields'>> = {}
  if (!r) return out
  if (r.weekly_progress && typeof r.weekly_progress === 'object') out.weekly_progress = r.weekly_progress
  if (r.weekly_goal !== undefined) out.weekly_goal = validGoal(r.weekly_goal)
  if (typeof r.streak_shields === 'number') out.streak_shields = r.streak_shields
  return out
}

export interface GoalCelebration {
  /** Week the goal was reached in (one celebration per week). */
  week: string
  bonusXp: number
  shieldEarned: boolean
}

/**
 * The only thing kept in the browser: the "Set a weekly goal" prompt was closed
 * (`mc_goal_prompt.<user id>`, named in the privacy note). Celebrations are remembered for this
 * visit only: the server already reports a reached goal once per week.
 */
const PROMPT_KEY = 'mc_goal_prompt.'
const celebrated = new Map<number, string>()

function readStore(key: string): string | null {
  try {
    return localStorage.getItem(key)
  } catch {
    return null
  }
}
function writeStore(key: string, v: string) {
  try {
    localStorage.setItem(key, v)
  } catch {
    /* storage unavailable: the prompt only stays closed for this visit */
  }
}

/**
 * The celebration to show after a finish, or null. Shown once: only when the server says the goal
 * was reached by this very finish, and never twice for the same user and week in this visit
 * (a retried request).
 */
export function celebrationFor(userId: number | undefined, r: WeeklyFinishFields | null | undefined, now = new Date()): GoalCelebration | null {
  if (!r?.weekly_goal_reached_now) return null
  const week = r.weekly_progress?.week_start || weekStartOf(now)
  const who = userId ?? 0
  if (celebrated.get(who) === week) return null
  celebrated.set(who, week)
  const bonus = typeof r.weekly_bonus_xp === 'number' && r.weekly_bonus_xp >= 0 ? r.weekly_bonus_xp : WEEKLY_BONUS_XP
  return { week, bonusXp: bonus, shieldEarned: !!r.shield_earned }
}

/** The "Set a weekly goal" prompt was closed by this user on this device. */
const dismissedHere = new Set<number>()
export function promptDismissed(userId: number | undefined): boolean {
  return dismissedHere.has(userId ?? 0) || readStore(`${PROMPT_KEY}${userId ?? 0}`) === '1'
}
export function dismissPrompt(userId: number | undefined) {
  dismissedHere.add(userId ?? 0)
  writeStore(`${PROMPT_KEY}${userId ?? 0}`, '1')
}
/** Tests: forget what this visit remembered. */
export function resetWeeklyMemory() {
  celebrated.clear()
  dismissedHere.clear()
}

function addDays(ymd: string, days: number): string {
  const d = new Date(`${ymd}T00:00:00Z`)
  d.setUTCDate(d.getUTCDate() + days)
  return d.toISOString().slice(0, 10)
}

/**
 * The Profile's history row: exactly `HISTORY_WEEKS` weeks, oldest first, ending with this week.
 * Weeks the API did not list are shown as "no goal".
 */
export function historyRow(weeks: WeeklyHistoryWeek[], now = new Date()): WeeklyHistoryWeek[] {
  const byWeek = new Map<string, WeeklyHistoryWeek>()
  for (const w of weeks) if (w && typeof w.week_start === 'string') byWeek.set(w.week_start, w)
  const last = weekStartOf(now)
  const out: WeeklyHistoryWeek[] = []
  for (let i = HISTORY_WEEKS - 1; i >= 0; i--) {
    const ws = addDays(last, -7 * i)
    const w = byWeek.get(ws)
    const goal = validGoal(w?.goal)
    const value = Math.max(0, Math.floor(Number(w?.value) || 0))
    out.push({ week_start: ws, goal, value, reached: !!w?.reached && !!goal })
  }
  return out
}

/** 0…1 bar height of a history week (a small stub for "no goal"). */
export function historyRatio(w: WeeklyHistoryWeek): number {
  if (!w.goal) return 0
  return Math.min(1, w.value / w.goal.target)
}


type Translate = (key: string, named?: Record<string, unknown>) => string
/** What screen readers hear with the results: "Weekly goal reached! +30 XP bonus. Shield earned." */
export function celebrationText(t: Translate, c: GoalCelebration): string {
  const parts = [t('goals.celebrateTitle'), t('goals.celebrateXp', { xp: c.bonusXp })]
  parts.push(c.shieldEarned ? t('goals.shieldEarned') : t('goals.shieldsFull', { n: MAX_SHIELDS }))
  return parts.map((p) => (/[.!?]$/.test(p) ? p : `${p}.`)).join(' ')
}
