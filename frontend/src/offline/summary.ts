import type { L10n } from '@/api/types'
import type { SyncSummary } from './queue'

type T = (key: string, params?: Record<string, unknown>, plural?: number) => string

/** "You got 8/10 in Fractions — 2 stars!" for each credited session (cycle 41 summary toast). */
export function summaryLines(s: SyncSummary | null, t: T, name: (title: L10n | null, skillId: number) => string): string[] {
  if (!s) return []
  return s.sessions.map((x) =>
    t('offline.syncedOne', {
      correct: x.correct,
      total: x.total,
      skill: name(x.title, x.skill_id),
      stars: t('offline.stars', { n: x.stars }, x.stars),
    }),
  )
}

export const summaryXp = (s: SyncSummary | null) => (s ? s.sessions.reduce((a, x) => a + (x.xp || 0), 0) : 0)
