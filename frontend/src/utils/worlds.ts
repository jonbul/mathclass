/** Visual identity of each world on the map: a colour theme (CSS class) and a badge symbol. */
export interface WorldTheme {
  /** CSS class suffix: `.world.theme-<name>` sets --w-main / --w-soft / --w-dark. */
  name: string
  /** Short symbol shown in the world badge (decorative, aria-hidden). */
  icon: string
}

export const WORLD_THEMES: WorldTheme[] = [
  { name: 'violet', icon: '123' },
  { name: 'teal', icon: '+−' },
  { name: 'orange', icon: '×÷' },
  { name: 'pink', icon: '½' },
  { name: 'green', icon: '%' },
  { name: 'blue', icon: '±' },
]

const BY_KEY: Record<string, number> = {
  numbers: 0,
  addition_subtraction: 1,
  multiplication_division: 2,
  fractions_decimals: 3,
  percent_ratio: 4,
  integers_powers: 5,
}

/** Theme for a world: by its key, or by its position for worlds this build doesn't know yet. */
export function worldTheme(key: string, index: number): WorldTheme {
  const i = BY_KEY[key] ?? index
  return WORLD_THEMES[((i % WORLD_THEMES.length) + WORLD_THEMES.length) % WORLD_THEMES.length]
}

type SkillLike = { id: number; unlocked: boolean; stars: number }

/**
 * The skill the "Play" marker points at: the first unlocked skill with 0 stars (curriculum order,
 * across worlds). When every unlocked skill has stars, the one blocking progress: the first
 * unlocked skill with fewer than 2 stars whose next skill is still locked. Null when neither
 * exists (everything unlocked is done, or nothing is unlocked).
 */
export function playTargetSkillId(worlds: { skills: SkillLike[] }[]): number | null {
  const flat = worlds.flatMap((w) => w.skills)
  const fresh = flat.find((s) => s.unlocked && s.stars === 0)
  if (fresh) return fresh.id
  for (let i = 0; i < flat.length; i++) {
    const s = flat[i]
    const next = flat[i + 1]
    if (s.unlocked && s.stars < UNLOCK_STARS && next && !next.unlocked) return s.id
  }
  return null
}

/**
 * Skill the map scrolls to on load: the "Play" target (see playTargetSkillId); without one, the
 * last unlocked skill. Null without unlocked skills.
 */
export function scrollTargetSkillId(worlds: { skills: SkillLike[] }[]): number | null {
  const target = playTargetSkillId(worlds)
  if (target != null) return target
  let lastUnlocked: number | null = null
  for (const w of worlds) for (const s of w.skills) if (s.unlocked) lastUnlocked = s.id
  return lastUnlocked
}

/**
 * Move keyboard focus to the target node? Only when focus already left the page start (e.g. the
 * user navigated from the nav): on a fresh load focus is on <body>, and the first Tab must still
 * reach the skip link.
 */
export function shouldMoveFocus(active: Element | null, body: Element | null): boolean {
  if (!active || active === body) return false
  return !active.classList.contains('skip-link')
}

/** Stars a skill needs before the next one unlocks (cycle 6: ≥80% = 2 stars). */
export const UNLOCK_STARS = 2

/**
 * The skill after `id` in curriculum order: the next one in its world, or the first skill of the
 * next world. `null` when `id` is the last skill; `undefined` when `id` is unknown.
 */
export function nextSkillAfter<S extends { id: number }>(worlds: { skills: S[] }[], id: number): S | null | undefined {
  const flat = worlds.flatMap((w) => w.skills)
  const i = flat.findIndex((s) => s.id === id)
  if (i < 0) return undefined
  return flat[i + 1] ?? null
}

/**
 * Results hint "Get 2 stars to unlock the next skill": the session got 1 star and the next skill
 * (as known when the session started) is still locked. No hint for the very last skill.
 */
export function showUnlockHint(stars: number, next: { unlocked: boolean } | null | undefined): boolean {
  if (stars !== 1 || next === null) return false
  return next === undefined || !next.unlocked
}
