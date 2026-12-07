import type { L10n, MistakeTopic, MistakesOverview, TopicRef } from '@/api/types'
import { XP_PER_CORRECT_MASTERED } from '@/utils/level'

/** "Fix my mistakes" (cycle 16, docs/API.md "Mistakes practice"). */

/** Correct answers in a row that fix a topic (the server sends `fixed_target`; this is the fallback). */
export const FIXED_TARGET = 2
/** Questions in a mistakes session (fallback for `session_size`). */
export const MISTAKES_SESSION_SIZE = 10
/** XP per correct answer in a mistakes session (like replays of mastered skills, no bonus). */
export const MISTAKES_XP = XP_PER_CORRECT_MASTERED
/** How many topic labels the Learn card shows. */
export const CARD_TOPICS = 3

/** Stable key of a topic (skill + diagnosis code; null code = "other mistakes"). */
export function topicKey(t: TopicRef): string {
  return `${t.skill_id}:${t.code ?? ''}`
}

/** The Learn card shows only when there is something to fix. */
export function showMistakesCard(o: Pick<MistakesOverview, 'topics'> | null | undefined): boolean {
  return !!o && Array.isArray(o.topics) && o.topics.length > 0
}

/** The first `n` topics for the card (the server already sorts them). */
export function topTopics<T>(topics: T[], n = CARD_TOPICS): T[] {
  return topics.slice(0, Math.max(0, n))
}

/** Open topics not shown in the card / list ("+2 more"). */
export function hiddenCount(openCount: number, shown: number): number {
  return Math.max(0, (openCount || 0) - shown)
}

/**
 * One-line name of a topic. A diagnosis label ("Forgot to carry") speaks for itself; the generic
 * "Other mistakes" label needs its skill to mean anything.
 */
export function topicName(t: Pick<MistakeTopic, 'code' | 'label' | 'skill_title'>, l: (v: Partial<L10n> | null | undefined) => string): string {
  const label = l(t.label)
  if (t.code) return label || l(t.skill_title)
  const skill = l(t.skill_title)
  return skill && label ? `${skill}: ${label}` : skill || label
}

/** Progress dots (true = filled ●), `target` long; progress is clamped to 0..target. */
export function progressDots(progress: number, target: number = FIXED_TARGET): boolean[] {
  const tgt = Math.max(1, Math.floor(target || FIXED_TARGET))
  const p = Math.max(0, Math.min(tgt, Math.floor(progress || 0)))
  return Array.from({ length: tgt }, (_, i) => i < p)
}

/** Text form of the dots ("●○") for compact places. */
export function dotsText(progress: number, target: number = FIXED_TARGET): string {
  return progressDots(progress, target)
    .map((d) => (d ? '●' : '○'))
    .join('')
}

/** Correct answers still needed to fix a topic. */
export function remainingToFix(progress: number, target: number = FIXED_TARGET): number {
  return Math.max(0, (target || FIXED_TARGET) - Math.max(0, progress || 0))
}

/** Topics fixed still needed for the "Bug fixer" badge (10), or 0 once reached. */
export const BUG_FIXER_TARGET = 10
export function toBugFixer(fixedTotal: number): number {
  return Math.max(0, BUG_FIXER_TARGET - Math.max(0, fixedTotal || 0))
}
