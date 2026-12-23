/**
 * Illustrated map of a world (cycle 9): background scenery, path style, node pads and header
 * banner, drawn by WorldScenery / WorldBanner. `generic` is for worlds this build doesn't know.
 */
export type MapScene =
  | 'meadow'
  | 'river'
  | 'orchard'
  | 'bakery'
  | 'market'
  | 'mountain'
  | 'workshop'
  | 'builder'
  | 'city'
  | 'coast'
  | 'observatory'
  | 'fairground'
  | 'harbour'
  | 'summit'
  | 'delta'
  | 'castle'
  | 'mine'
  | 'gliders'
  | 'generic'
export const MAP_SCENES: MapScene[] = [
  'meadow',
  'river',
  'orchard',
  'bakery',
  'market',
  'mountain',
  'workshop',
  'builder',
  'city',
  'coast',
  'observatory',
  'fairground',
  'harbour',
  'summit',
  'delta',
  'castle',
  'mine',
  'gliders',
  'generic',
]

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
  { name: 'plum', icon: 'x' },
  { name: 'ochre', icon: '△' },
  { name: 'crimson', icon: 'f(x)' },
  { name: 'cyan', icon: 'sin' },
  { name: 'indigo', icon: '∫' },
  { name: 'magenta', icon: 'P(A)' },
  { name: 'navy', icon: '(x,y)' },
  { name: 'copper', icon: 'eˣ' },
  { name: 'olive', icon: 'dy/dx' },
  { name: 'slate', icon: 'p∧q' },
  { name: 'umber', icon: 'x⁴' },
  { name: 'petrol', icon: 'f″' },
]

const SCENE_BY_KEY: Record<string, MapScene> = {
  numbers: 'meadow', // meadow with counting stones
  addition_subtraction: 'river', // river with bridges
  multiplication_division: 'orchard', // orchard rows and grid fields
  fractions_decimals: 'bakery', // bakery town with sliced pizzas and cakes
  percent_ratio: 'market', // market with scales
  integers_powers: 'mountain', // mountain above / sea below sea level, power tower
  algebra_1: 'workshop', // puzzle workshop: balance scales, x-boxes, gears (cycle 10)
  geometry: 'builder', // builder's town on blueprint paper: shapes, compasses, rulers (cycle 10)
  algebra_2: 'city', // function city: roads drawn as graphs, towers, f(x) signs (cycle 13)
  trigonometry: 'coast', // lighthouse coast: beam angles, poles and their shadows (cycle 13)
  calculus: 'observatory', // space observatory: telescopes, orbits, comet curves (cycle 13)
  statistics: 'fairground', // carnival of chance: dice, spinners, balloons, bar-chart bunting (cycle 24)
  coordinates: 'harbour', // harbour of navigation: compass rose, grid sea, ships on vectors, beacon beams (cycle 27)
  exp_log: 'summit', // mountain observatory of growth: exponential trail, doubling tree, halving glacier, star sequences (cycle 28)
  adv_calculus: 'delta', // river delta of change: tangent bridges, a reservoir filling like an integral, a boat on its best route (cycle 29)
  logic_matrices: 'castle', // castle of logic: gates with switches, a courtyard tiled as a matrix, Venn fountains (cycle 30)
  algebra_3: 'mine', // mine of roots: tunnels, carts carrying x, √ crystals, ladders stepping down like Ruffini's table (cycle 46)
  function_study: 'gliders', // glider valley: a peak ∩ with its flag, a dip ∪ with a ball at the bottom, a cable that never reaches its wall, a field between two curves (cycle 48)
}

/** Illustrated scene for a world key; unknown (future) worlds get the generic themed map. */
export function worldScene(key: string): MapScene {
  return Object.prototype.hasOwnProperty.call(SCENE_BY_KEY, key) ? SCENE_BY_KEY[key] : 'generic'
}

const BY_KEY: Record<string, number> = {
  numbers: 0,
  addition_subtraction: 1,
  multiplication_division: 2,
  fractions_decimals: 3,
  percent_ratio: 4,
  integers_powers: 5,
  algebra_1: 6,
  geometry: 7,
  algebra_2: 8,
  trigonometry: 9,
  calculus: 10,
  statistics: 11,
  coordinates: 12,
  exp_log: 13,
  adv_calculus: 14,
  logic_matrices: 15,
  algebra_3: 16,
  function_study: 17,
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
 * "Next: <skill>" on the practice results (cycle 32): the skill after `id` in curriculum order
 * (`nextSkillAfter`), when it is unlocked after the session, i.e. unlocked in the refreshed
 * curriculum or listed in the finish's `unlocked_skill_ids`. Null when it is locked, when `id` is
 * the very last skill, or when `id` is unknown.
 */
export function nextTopicSkill<S extends { id: number; unlocked: boolean }>(
  worlds: { skills: S[] }[],
  id: number,
  justUnlocked: readonly number[] = [],
): S | null {
  const next = nextSkillAfter(worlds, id)
  if (!next) return null
  return next.unlocked || justUnlocked.includes(next.id) ? next : null
}

/**
 * Results hint "Get 2 stars to unlock the next skill": the session got 1 star and the next skill
 * (as known when the session started) is still locked. No hint for the very last skill.
 */
export function showUnlockHint(stars: number, next: { unlocked: boolean } | null | undefined): boolean {
  if (stars !== 1 || next === null) return false
  return next === undefined || !next.unlocked
}

// ---------------------------------------------------------------- map geometry
/** Winding path geometry (px) within a fixed 300px column; the scenery is 600px wide, centred. */
export const MAP = { COL_W: 300, STEP: 150, TOP: 56, SCENE_W: 600 } as const
const OFFSETS = [0, 72, 0, -72]
/** Horizontal column (0–3) of node `i`: the CSS class `col-<n>` places it. */
export const nodeCol = (i: number) => i % OFFSETS.length
export const nodeX = (i: number) => MAP.COL_W / 2 + OFFSETS[nodeCol(i)]
export const nodeY = (i: number) => MAP.TOP + i * MAP.STEP
export const pathHeight = (n: number) => MAP.TOP + Math.max(0, n - 1) * MAP.STEP + 110

type Pt = { x: number; y: number }
function controls(i: number): [Pt, Pt, Pt, Pt] {
  const x0 = nodeX(i)
  const y0 = nodeY(i)
  const x1 = nodeX(i + 1)
  const y1 = nodeY(i + 1)
  return [
    { x: x0, y: y0 },
    { x: x0, y: y0 + MAP.STEP / 2 },
    { x: x1, y: y1 - MAP.STEP / 2 },
    { x: x1, y: y1 },
  ]
}

/** SVG path of the curve from node i to node i+1 (column coordinates). */
export function segment(i: number): string {
  const [a, b, c, d] = controls(i)
  return `M ${a.x} ${a.y} C ${b.x} ${b.y}, ${c.x} ${c.y}, ${d.x} ${d.y}`
}

/** Point and direction (degrees, 0 = rightwards) of segment i at parameter t ∈ [0, 1]. */
export function segmentPoint(i: number, t: number): { x: number; y: number; angle: number } {
  const [p0, p1, p2, p3] = controls(i)
  const u = 1 - t
  const x = u * u * u * p0.x + 3 * u * u * t * p1.x + 3 * u * t * t * p2.x + t * t * t * p3.x
  const y = u * u * u * p0.y + 3 * u * u * t * p1.y + 3 * u * t * t * p2.y + t * t * t * p3.y
  const dx = 3 * u * u * (p1.x - p0.x) + 6 * u * t * (p2.x - p1.x) + 3 * t * t * (p3.x - p2.x)
  const dy = 3 * u * u * (p1.y - p0.y) + 6 * u * t * (p2.y - p1.y) + 3 * t * t * (p3.y - p2.y)
  return { x, y, angle: (Math.atan2(dy, dx) * 180) / Math.PI }
}

/** Where segment i crosses the horizontal line `y` (y grows monotonically along a segment). */
export function segmentAtY(i: number, y: number): { x: number; y: number; angle: number } {
  let lo = 0
  let hi = 1
  for (let k = 0; k < 30; k++) {
    const mid = (lo + hi) / 2
    if (segmentPoint(i, mid).y < y) lo = mid
    else hi = mid
  }
  return segmentPoint(i, (lo + hi) / 2)
}
