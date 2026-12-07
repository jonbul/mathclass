/**
 * Daily challenge (cycle 14, docs/API.md "Daily challenge"): pure helpers for the Learn card, the
 * nav dot and the play / result screen. A day is a Europe/Madrid calendar day.
 */
import type { DailyStatus, User } from '@/api/types'
import { LEADERBOARD_TZ, tzOffsetMs } from '@/utils/leaderboard'

export const DAILY_TOTAL = 8
export const DAILY_MINUTES = 15
export const DAILY_XP = 30
export const DAILY_BONUS_XP = 20
export const DAILY_BONUS_AT = 7
/** Daily-streak badge thresholds (`daily_3`, `daily_7`, `daily_30`). */
export const DAILY_MILESTONES = [3, 7, 30] as const

/** Next 00:00 in Europe/Madrid after `now`, DST-aware (23 h / 25 h days included). */
export function nextMadridMidnight(now: Date, tz = LEADERBOARD_TZ): Date {
  try {
    const off = tzOffsetMs(now, tz)
    const wall = new Date(now.getTime() + off)
    const target = Date.UTC(wall.getUTCFullYear(), wall.getUTCMonth(), wall.getUTCDate() + 1)
    // the offset at midnight may differ from now's (DST switches happen at 02:00/03:00, never at
    // midnight in Madrid, but compute it properly anyway)
    const guess = target - off
    return new Date(target - tzOffsetMs(new Date(guess), tz))
  } catch {
    // No time-zone data: assume CET (UTC+1).
    const wall = new Date(now.getTime() + 3600_000)
    return new Date(Date.UTC(wall.getUTCFullYear(), wall.getUTCMonth(), wall.getUTCDate() + 1) - 3600_000)
  }
}

/** Countdown target for the next challenge: the server's `next_challenge_at`, else computed here. */
export function nextChallengeAt(status: Pick<DailyStatus, 'next_challenge_at'> | null | undefined, now: Date): Date {
  const t = status?.next_challenge_at ? Date.parse(status.next_challenge_at) : NaN
  return Number.isFinite(t) && t > now.getTime() - 60_000 ? new Date(t) : nextMadridMidnight(now)
}

/** What the Learn card shows. `expired`: in progress on the server but the clock ran out (reload). */
export type DailyCardState = 'new' | 'in_progress' | 'expired' | 'done'

export function dailyCardState(s: DailyStatus | null | undefined, now = Date.now()): DailyCardState | null {
  if (!s) return null
  if (s.state === 'done') return 'done'
  if (s.state === 'in_progress') {
    const t = s.expires_at ? Date.parse(s.expires_at) : NaN
    return Number.isFinite(t) && t <= now ? 'expired' : 'in_progress'
  }
  return 'new'
}

/** Flame size for a daily streak: out (0), spark (1–2), flame (3–6), blaze (7–29), inferno (30+). */
export type FlameTier = 'out' | 'spark' | 'flame' | 'blaze' | 'inferno'
export function flameTier(streak: number): FlameTier {
  const n = Number.isFinite(streak) ? Math.max(0, Math.floor(streak)) : 0
  if (n === 0) return 'out'
  if (n < 3) return 'spark'
  if (n < 7) return 'flame'
  if (n < 30) return 'blaze'
  return 'inferno'
}

/** The next streak badge still to reach (null after 30). */
export function nextMilestone(streak: number): number | null {
  return DAILY_MILESTONES.find((m) => m > streak) ?? null
}

/** Will today's challenge keep the streak alive (the streak counts from yesterday until today is done)? */
export function streakAtRisk(s: Pick<DailyStatus, 'state' | 'streak'> | null | undefined): boolean {
  return !!s && s.state !== 'done' && (s.streak?.current ?? 0) > 0
}

/** XP of a finished challenge split into the completion reward and the bonus. */
export function xpParts(xp: number | null | undefined, base = DAILY_XP): { base: number; bonus: number } {
  const x = Math.max(0, xp ?? 0)
  if (x === 0) return { base: 0, bonus: 0 }
  const b = Math.min(x, base)
  return { base: b, bonus: x - b }
}

/** Headline of the result: perfect, bonus (≥ 7), completed, or nothing answered. */
export type DailyMood = 'perfect' | 'bonus' | 'done' | 'empty'
export function dailyMood(r: { correct_count: number; total: number; completed: boolean }, bonusAt = DAILY_BONUS_AT): DailyMood {
  if (!r.completed) return 'empty'
  if (r.total > 0 && r.correct_count >= r.total) return 'perfect'
  if (r.correct_count >= bonusAt) return 'bonus'
  return 'done'
}

/** Nav dot: today's challenge is still waiting (from the user object; older APIs: no dot). */
export function dailyPending(u: Pick<User, 'daily_challenge_pending'> | null | undefined): boolean {
  return u?.daily_challenge_pending === true
}

/** Size class of the flame's day number (cycle 15): `fl-d1`/`fl-d2` normal, `fl-d3` and `fl-d4` (4+ digits) shrink. */
export function flameDigitsClass(streak: number): 'fl-d1' | 'fl-d2' | 'fl-d3' | 'fl-d4' {
  const n = Number.isFinite(streak) ? Math.max(0, Math.floor(streak)) : 0
  const d = String(n).length
  return d <= 1 ? 'fl-d1' : d === 2 ? 'fl-d2' : d === 3 ? 'fl-d3' : 'fl-d4'
}
