import type { LearnViewPref } from '@/api/types'
import { UNLOCK_STARS } from '@/utils/worlds'

/**
 * World overview with planets (cycle 34, player suggestion #15): the pure rules of the Learn page's
 * two views. "Planets" shows one planet per world and opens that world's map alone
 * (`/learn/world/<key>`); "Map" is the long map of every world (cycles 9–33).
 */

/** Worlds a player must have reached before the overview becomes their automatic view. */
export const AUTO_PLANETS_MIN_WORLDS = 3

type SkillLike = { id: number; unlocked: boolean; stars: number; is_new?: boolean }
type WorldLike = {
  key: string
  unlocked: boolean
  unlocked_by_exam?: boolean
  is_new?: boolean
  exam?: { reason?: string | null; available?: boolean } | null
  skills: SkillLike[]
}

export function isLearnViewPref(v: unknown): v is LearnViewPref {
  return v === 'planets' || v === 'map'
}

/** A world is reached once it is open or any of its skills is (docs/API.md "reached"). */
export function isReached(w: WorldLike): boolean {
  return w.unlocked || w.skills.some((s) => s.unlocked)
}

export function worldsReached(worlds: WorldLike[]): number {
  return worlds.filter(isReached).length
}

/**
 * The view /learn shows: the account's choice when it made one; otherwise (null = automatic) the
 * overview once ≥3 worlds are reached, and the map for new players until then.
 */
export function effectiveLearnView(pref: unknown, worlds: WorldLike[]): LearnViewPref {
  if (isLearnViewPref(pref)) return pref
  return worldsReached(worlds) >= AUTO_PLANETS_MIN_WORLDS ? 'planets' : 'map'
}

export type PlanetState = 'locked' | 'current' | 'completed' | 'open'

export interface PlanetInfo {
  state: PlanetState
  /** Skipped by its own exam (cycle 31): the map's "Skipped by exam" pill. */
  skipped: boolean
  /** New content inside (the world or any of its skills): "New". */
  isNew: boolean
  stars: number
  maxStars: number
  /** 0–100, for the progress ring. */
  percent: number
}

/** Completed: the server says there is nothing left to skip, or every skill has ≥2 stars. */
export function isCompleted(w: WorldLike): boolean {
  if (w.exam?.reason === 'already_unlocked') return true
  return w.skills.length > 0 && w.skills.every((s) => s.stars >= UNLOCK_STARS)
}

/**
 * A planet's look: locked (not reached), current (holds the skill the map's "Play" points at),
 * completed (medal) or simply open. `playId` is `playTargetSkillId` of the whole curriculum.
 */
export function planetInfo(w: WorldLike, playId: number | null): PlanetInfo {
  const stars = w.skills.reduce((a, s) => a + (s.stars || 0), 0)
  const maxStars = w.skills.length * 3
  const reached = isReached(w)
  let state: PlanetState = 'open'
  if (!reached) state = 'locked'
  else if (playId != null && w.skills.some((s) => s.id === playId)) state = 'current'
  else if (isCompleted(w)) state = 'completed'
  return {
    state,
    skipped: !!w.unlocked_by_exam,
    isNew: !!w.is_new || w.skills.some((s) => !!s.is_new),
    stars,
    maxStars,
    percent: maxStars ? Math.round((stars / maxStars) * 100) : 0,
  }
}

/**
 * Where a world's own map scrolls on opening: the "Play" skill when it is in this world, else its
 * first unlocked skill without stars, else its first unlocked skill short of 3 stars, else its last
 * unlocked skill. Null for a locked world (it opens at the top, in its locked state).
 */
export function worldScrollTarget(w: { skills: SkillLike[] }, playId: number | null): number | null {
  if (playId != null && w.skills.some((s) => s.id === playId && s.unlocked)) return playId
  const open = w.skills.filter((s) => s.unlocked)
  return (open.find((s) => s.stars === 0) ?? open.find((s) => s.stars < 3) ?? open[open.length - 1])?.id ?? null
}

/** The worlds before and after `key` in map order (null at either end, both null when unknown). */
export function worldNeighbours<W extends { key: string }>(worlds: W[], key: string): { prev: W | null; next: W | null; index: number } {
  const index = worlds.findIndex((w) => w.key === key)
  if (index < 0) return { prev: null, next: null, index }
  return { prev: worlds[index - 1] ?? null, next: worlds[index + 1] ?? null, index }
}

/**
 * A horizontal swipe on a world's map: -1 = previous world (finger moved right), 1 = next (moved
 * left), 0 = not a swipe (too short, or mostly vertical, i.e. a scroll).
 */
export const SWIPE_MIN_PX = 70
export function swipeDirection(dx: number, dy: number): -1 | 0 | 1 {
  if (Math.abs(dx) < SWIPE_MIN_PX || Math.abs(dx) < 2 * Math.abs(dy)) return 0
  return dx > 0 ? -1 : 1
}
