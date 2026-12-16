import type { LearnViewPref } from '@/api/types'
import { UNLOCK_STARS } from '@/utils/worlds'

/**
 * World overview with planets (cycle 34, player suggestion #15): the pure rules of the Learn page's
 * two views. "Planets" shows one planet per world and opens that world's map alone
 * (`/learn/world/<key>`); "Map" is the long map of every world (cycles 9–33).
 */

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
 * The view /learn shows (owner decision, cycle 34): the planets for everyone; only an explicit
 * "map" on the account shows the long map. Null (automatic) or anything unknown = planets.
 */
export function effectiveLearnView(pref: unknown): LearnViewPref {
  return pref === 'map' ? 'map' : 'planets'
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
 * The planet the rocket sits on: the furthest reached world that is neither completed nor skipped
 * by its exam (a skipped world never attracts the rocket). -1 when there is none.
 */
export function currentWorldIndex(worlds: WorldLike[]): number {
  for (let i = worlds.length - 1; i >= 0; i--) {
    const w = worlds[i]
    if (isReached(w) && !isCompleted(w) && !w.unlocked_by_exam) return i
  }
  return -1
}

/** A planet's look: locked (not reached), current (see `currentWorldIndex`), completed (medal) or open. */
export function planetInfo(w: WorldLike, current: boolean): PlanetInfo {
  const stars = w.skills.reduce((a, s) => a + (s.stars || 0), 0)
  const maxStars = w.skills.length * 3
  const reached = isReached(w)
  let state: PlanetState = 'open'
  if (!reached) state = 'locked'
  else if (current) state = 'current'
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

// ---------------------------------------------------------------- the space map (cycle 34 redesign)
/**
 * Planet sizes along the journey (the current one is always the biggest). Horizontal positions are
 * CSS classes `slot-<i % 8>` (even slots on the left half, odd ones on the right at every width),
 * so the trail zig-zags on phones and winds wider on desktop.
 */
export type PlanetSize = 's' | 'm' | 'l' | 'xl'
const SIZES: PlanetSize[] = ['m', 's', 'l', 'm', 'l', 's', 'm', 'l']
export const SPACE_SLOTS = 8
export function planetSize(i: number, state: PlanetState): PlanetSize {
  return state === 'current' ? 'xl' : SIZES[i % SIZES.length]
}
export const spaceSlot = (i: number) => i % SPACE_SLOTS
/** Planets on the left half (even slots): their decoration goes to the right edge, and vice versa. */
export const onLeft = (i: number) => spaceSlot(i) % 2 === 0

/** Far-away scenery beside some planets, on the edge opposite the planet (never on the trail). */
export type SpaceDeco = 'galaxy' | 'comet' | 'nebula' | 'ringed' | 'cluster'
const DECOS: (SpaceDeco | null)[] = ['galaxy', null, 'comet', 'nebula', null, 'ringed', 'cluster', null]
export function decoFor(i: number): SpaceDeco | null {
  return DECOS[i % DECOS.length]
}

/**
 * The dotted flight path through the planets' centres: one curve per hop that leaves a planet
 * sideways (towards the next one, so it never runs under the planet's own label, which hangs
 * below it) and comes down onto the next planet from above.
 */
export function trailSegments(points: { x: number; y: number }[]): string[] {
  const out: string[] = []
  for (let i = 0; i + 1 < points.length; i++) {
    const a = points[i]
    const b = points[i + 1]
    const c1 = { x: a.x + (b.x - a.x) * 0.75, y: a.y }
    const c2 = { x: b.x, y: a.y + (b.y - a.y) * 0.3 }
    out.push(`M ${r1(a.x)} ${r1(a.y)} C ${r1(c1.x)} ${r1(c1.y)}, ${r1(c2.x)} ${r1(c2.y)}, ${r1(b.x)} ${r1(b.y)}`)
  }
  return out
}
const r1 = (n: number) => Math.round(n * 10) / 10

/** "All worlds" from a world's map: the overview gives focus back to that world's planet. */
export const planetReturn: { key: string | null } = { key: null }
