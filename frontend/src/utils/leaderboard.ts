import type { LeaderboardEntry } from '@/api/types'

export const LEADERBOARD_TZ = 'Europe/Madrid'

/** Offset (ms) of `tz` wall-clock time from UTC at `date`. */
export function tzOffsetMs(date: Date, tz: string): number {
  const parts = new Intl.DateTimeFormat('en-US', {
    timeZone: tz,
    hourCycle: 'h23',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  }).formatToParts(date)
  const get = (type: string) => Number(parts.find((p) => p.type === type)?.value ?? 0)
  const asUtc = Date.UTC(get('year'), get('month') - 1, get('day'), get('hour') % 24, get('minute'), get('second'))
  return asUtc - Math.floor(date.getTime() / 1000) * 1000
}

/** Next Monday 00:00 in Europe/Madrid (the weekly leaderboard reset, see docs/API.md), DST-aware. */
export function nextWeekReset(now: Date, tz = LEADERBOARD_TZ): Date {
  try {
    const off = tzOffsetMs(now, tz)
    const wall = new Date(now.getTime() + off)
    const sinceMonday = (wall.getUTCDay() + 6) % 7
    const target = Date.UTC(wall.getUTCFullYear(), wall.getUTCMonth(), wall.getUTCDate() + 7 - sinceMonday)
    const guess = target - off
    return new Date(target - tzOffsetMs(new Date(guess), tz))
  } catch {
    // No time-zone data: assume CET (UTC+1).
    const wall = new Date(now.getTime() + 3600_000)
    const sinceMonday = (wall.getUTCDay() + 6) % 7
    return new Date(Date.UTC(wall.getUTCFullYear(), wall.getUTCMonth(), wall.getUTCDate() + 7 - sinceMonday) - 3600_000)
  }
}

/** Whole days / hours / minutes until `target` (rounded up to the minute, never negative). */
export function countdownParts(now: Date, target: Date): { d: number; h: number; m: number } {
  const mins = Math.max(0, Math.ceil((target.getTime() - now.getTime()) / 60_000))
  return { d: Math.floor(mins / 1440), h: Math.floor((mins % 1440) / 60), m: mins % 60 }
}

/** Should the user's own rank be pinned under the list (ranked, but not among the shown entries)? */
export function needsPinnedRow(
  entries: LeaderboardEntry[],
  me: { rank: number } | null,
  username: string | undefined,
): boolean {
  if (!me) return false
  return !entries.some((e) => e.username === username)
}
