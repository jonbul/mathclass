import { gearPath } from '@/utils/scenery'

/**
 * World-themed reward icons (cycle 21, suggestion #5): the 1–3 "stars" of a skill are drawn as
 * the world's own reward — flowers in the meadow, shells on the coast, planets in the
 * observatory… Same meaning everywhere (0–3, aria-label "N of 3 stars"); only the picture
 * changes. Inline SVG paths (CSP: no external images). Unknown (future) worlds get stars.
 */
export type RewardKind =
  | 'star'
  | 'flower'
  | 'drop'
  | 'apple'
  | 'cupcake'
  | 'coin'
  | 'gem'
  | 'gear'
  | 'brick'
  | 'bolt'
  | 'shell'
  | 'planet'
  | 'die'
  | 'compass'
  | 'snowflake'
  | 'boat'
  | 'shield'
  | 'lamp'
  | 'glider'

export const REWARD_BY_WORLD: Record<string, RewardKind> = {
  numbers: 'flower', // meadow
  addition_subtraction: 'drop', // river
  multiplication_division: 'apple', // orchard
  fractions_decimals: 'cupcake', // bakery
  percent_ratio: 'coin', // market
  integers_powers: 'gem', // mountain
  algebra_1: 'gear', // workshop
  geometry: 'brick', // builder's town
  algebra_2: 'bolt', // function city
  trigonometry: 'shell', // lighthouse coast
  calculus: 'planet', // observatory
  statistics: 'die', // carnival of chance (cycle 24)
  coordinates: 'compass', // harbour of navigation (cycle 27)
  exp_log: 'snowflake', // mountain observatory of growth (cycle 28)
  adv_calculus: 'boat', // river delta of change (cycle 29)
  logic_matrices: 'shield', // castle of logic (cycle 30)
  algebra_3: 'lamp', // mine of roots (cycle 46)
  function_study: 'glider', // glider valley (cycle 48)
}

/** The reward icon of a world key (stars for unknown worlds or none). */
export function rewardFor(worldKey: string | null | undefined): RewardKind {
  return worldKey && Object.prototype.hasOwnProperty.call(REWARD_BY_WORLD, worldKey) ? REWARD_BY_WORLD[worldKey] : 'star'
}

/**
 * One part of an icon (viewBox 0 0 24 24). `fill: null` = an outline only. Earned icons use the
 * colours given; empty slots grey every part (`detail` parts a shade darker).
 */
export interface RewardShape {
  d: string
  fill: string | null
  stroke: string
  width?: number
  detail?: boolean
  transform?: string
}

const circle = (cx: number, cy: number, r: number) =>
  `M${cx - r} ${cy}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0z`

const petals = Array.from({ length: 5 }, (_, k) => {
  const a = -Math.PI / 2 + (k * 2 * Math.PI) / 5
  return circle(Number((12 + Math.cos(a) * 5.6).toFixed(2)), Number((12 + Math.sin(a) * 5.6).toFixed(2)), 4.2)
}).join('')

/** Compass (cycle 27): a round case with a two-coloured needle, north (red) pointing up-right. */
const needleN = 'M12 12L10.4 11.1 15.6 4.8 13.6 12.9z'
const needleS = 'M12 12L13.6 12.9 8.4 19.2 10.4 11.1z'

/**
 * Snowflake (cycle 28): six arms, each with a pair of side branches — the same shape again at a
 * smaller scale, like a geometric series — around a filled hexagon.
 */
const f2 = (n: number) => Number(n.toFixed(2))
const flakeArms = Array.from({ length: 6 }, (_, k) => {
  const a = -Math.PI / 2 + (k * Math.PI) / 3
  const p = (r: number, da = 0) => `${f2(12 + Math.cos(a + da) * r)} ${f2(12 + Math.sin(a + da) * r)}`
  const at = (r: number) => [12 + Math.cos(a) * r, 12 + Math.sin(a) * r]
  const [bx, by] = at(6)
  const br = (s: number) => `${f2(bx + Math.cos(a + s) * 3.4)} ${f2(by + Math.sin(a + s) * 3.4)}`
  return `M${p(2.6)}L${p(10)}M${f2(bx)} ${f2(by)}L${br(Math.PI / 4)}M${f2(bx)} ${f2(by)}L${br(-Math.PI / 4)}`
}).join('')
export const FLAKE_ARMS = 6
const flakeHex = `M${Array.from({ length: 6 }, (_, k) => {
  const a = (k * Math.PI) / 3
  return `${f2(12 + Math.cos(a) * 3.2)} ${f2(12 + Math.sin(a) * 3.2)}`
}).join('L')}z`

/**
 * Paper boat (cycle 29, river delta of change): a folded hull, a triangular sail and the water
 * line under it, a gentle curve — the boat that finds its best route across the delta.
 */
const boatHull = 'M3 13.5h18l-3.4 4.6H6.4z'
const boatSail = 'M12.6 3v9.4H5.4z'
const boatJib = 'M13.6 5.4l5 7H13.6z'
const boatWave = 'M2 20.6q2.5-1.6 5 0t5 0 5 0 5 0'

/**
 * Castle shield (cycle 30, castle of logic): a heater shield whose emblem is a two-set Venn diagram —
 * two overlapping rings with the shared lens filled (A ∩ B).
 */
const shieldBody = 'M12 2.6l7.6 2.6v6.2c0 5-3.4 8.4-7.6 10-4.2-1.6-7.6-5-7.6-10V5.2z'
const shieldRings = `${circle(10, 11.4, 3.6)}${circle(14, 11.4, 3.6)}`
/** The lens of the two rings (centres 10 and 14, r 3.6): crossing points at x = 12, y = 11.4 ± √(3.6² − 2²). */
const lensH = f2(Math.sqrt(3.6 * 3.6 - 4))
const shieldLens = `M12 ${f2(11.4 - lensH)}A3.6 3.6 0 0 1 12 ${f2(11.4 + lensH)}A3.6 3.6 0 0 1 12 ${f2(11.4 - lensH)}z`

/** Miner's lamp (cycle 46, mine of roots): a handle, a cap, the glowing glass and its base. */
const lampHandle = 'M8 7.6a4 4.4 0 0 1 8 0'
const lampGlass = 'M7.6 10h8.8l1 7.4H6.6z'
const lampFlame = 'M12 11.2c1.5 1.7 2 2.6 2 3.6a2 2 0 0 1-4 0c0-1 .5-1.9 2-3.6z'
const lampMetal = 'M7 7.4h10V10H7zM5.8 17.4h12.4v3.4H5.8z'

/** Paper glider (cycle 48, glider valley): two wings and the fold in the middle. */
const gliderWings = 'M2.8 11.6L21.2 3.4L14.6 20.4L10.6 14.2z'
const gliderFold = 'M10.6 14.2L21.2 3.4L9.4 19.6z'
const gliderTrail = 'M2.6 19.4q2.2-1.6 4.4-.6'

const pips = [circle(8, 8, 1.8), circle(12, 12, 1.8), circle(16, 16, 1.8)].join('')

export const REWARD_SHAPES: Record<RewardKind, RewardShape[]> = {
  star: [{ d: 'M12 2.6l2.9 6 6.5.8-4.8 4.5 1.2 6.5L12 17.3l-5.8 3.1 1.2-6.5L2.6 9.4l6.5-.8z', fill: '#ffc61a', stroke: '#d69e00' }],
  flower: [
    { d: petals, fill: '#ff7eb3', stroke: '#c93a76' },
    { d: circle(12, 12, 3.4), fill: '#ffc61a', stroke: '#c48f00', detail: true },
  ],
  drop: [
    { d: 'M12 2.5C8.2 7.6 5.5 11.3 5.5 15a6.5 6.5 0 0 0 13 0c0-3.7-2.7-7.4-6.5-12.5z', fill: '#38a8f5', stroke: '#1373b8' },
    { d: 'M9 15.2a3 3 0 0 0 2.2 3', fill: null, stroke: '#d6f0ff', width: 1.8, detail: true },
  ],
  apple: [
    {
      d: 'M12 8c-1.7-1.3-5.9-1.7-7.1 2.2-1.1 3.7.9 8.9 3.7 10.5 1.4.8 2.4.2 3.4.2s2 .6 3.4-.2c2.8-1.6 4.8-6.8 3.7-10.5C17.9 6.3 13.7 6.7 12 8z',
      fill: '#ef3b4f',
      stroke: '#b01d31',
    },
    { d: 'M12.6 7c.3-2.3 1.9-4 4.4-4.2-.2 2.5-1.9 4.1-4.4 4.2z', fill: '#2fb36b', stroke: '#1d7a46', detail: true },
  ],
  cupcake: [
    { d: 'M6.2 12.5h11.6l-1.9 8.3H8.1z', fill: '#ffb347', stroke: '#c46f0a', detail: true },
    { d: 'M4.8 12.5c-.4-3.6 2.6-6.4 7.2-6.4s7.6 2.8 7.2 6.4z', fill: '#ff8fc0', stroke: '#c9447f' },
    { d: circle(12, 4.6, 1.9), fill: '#e0294a', stroke: '#9e1530', detail: true },
  ],
  coin: [
    { d: circle(12, 12, 9.2), fill: '#ffc61a', stroke: '#b98500' },
    { d: circle(12, 12, 5.6), fill: null, stroke: '#b98500', width: 1.6, detail: true },
  ],
  gem: [
    { d: 'M7 4h10l4.2 5.2L12 21 2.8 9.2z', fill: '#2ec9c0', stroke: '#13827c' },
    { d: 'M2.8 9.2h18.4M9.4 4 8 9.2 12 21l4-11.8L14.6 4', fill: null, stroke: '#0d625d', width: 1.3, detail: true },
  ],
  gear: [
    { d: gearPath(8, 10.4, 7.6), fill: '#9aa7b8', stroke: '#5b6878', transform: 'translate(12 12)' },
    { d: circle(12, 12, 3), fill: '#e8edf3', stroke: '#5b6878', detail: true },
  ],
  brick: [
    { d: 'M2.5 13.5h9v7h-9zM12.5 13.5h9v7h-9z', fill: '#e2704a', stroke: '#9c3f1f' },
    { d: 'M7.5 5.5h9v7h-9z', fill: '#f08c5e', stroke: '#9c3f1f', detail: true },
  ],
  bolt: [{ d: 'M13.8 2 5 13.6h6.1L9.6 22 19 9.9h-6.1z', fill: '#ffc61a', stroke: '#b07a00' }],
  shell: [
    {
      d: 'M12 21 5 18.3C2.5 15.3 2.6 10.3 4.9 7.4 6.9 4.7 9.4 3.5 12 3.5s5.1 1.2 7.1 3.9c2.3 2.9 2.4 7.9-.1 10.9z',
      fill: '#ffb38f',
      stroke: '#c0623c',
    },
    { d: 'M12 21V4.2M12 21 7.6 5.4M12 21l4.4-15.6M12 21 4.4 9M12 21l7.6-12', fill: null, stroke: '#c0623c', width: 1.2, detail: true },
  ],
  planet: [
    { d: circle(12, 12, 6.6), fill: '#9b7bff', stroke: '#5a3fc4' },
    {
      d: 'M1.5 12a10.5 3.4 0 1 0 21 0a10.5 3.4 0 1 0-21 0',
      fill: null,
      stroke: '#ff9a3c',
      width: 1.9,
      detail: true,
      transform: 'rotate(-18 12 12)',
    },
  ],
  die: [
    { d: 'M6.5 3h11A3.5 3.5 0 0 1 21 6.5v11a3.5 3.5 0 0 1-3.5 3.5h-11A3.5 3.5 0 0 1 3 17.5v-11A3.5 3.5 0 0 1 6.5 3z', fill: '#ff4f8b', stroke: '#a3164a' },
    { d: pips, fill: '#ffffff', stroke: '#ffffff', width: 0.6, detail: true },
  ],
  compass: [
    { d: circle(12, 12, 9.2), fill: '#ffffff', stroke: '#2c5fa8', width: 2.2 },
    { d: 'M12 3.6v1.8M12 18.6v1.8M3.6 12h1.8M18.6 12h1.8', fill: null, stroke: '#2c5fa8', width: 1.2, detail: true },
    { d: needleS, fill: '#5d6c84', stroke: '#3c4a62', width: 0.6, detail: true },
    { d: needleN, fill: '#e8434f', stroke: '#a8202b', width: 0.6 },
  ],
  snowflake: [
    { d: flakeArms, fill: null, stroke: '#3a8fd0', width: 2.2 },
    { d: flakeHex, fill: '#bfe6ff', stroke: '#3a8fd0', width: 1.2, detail: true },
  ],
  boat: [
    { d: boatWave, fill: null, stroke: '#2f8fc4', width: 1.4, detail: true },
    { d: boatSail, fill: '#fff6dc', stroke: '#6a7a1c', width: 1.1 },
    { d: boatJib, fill: '#ffd36b', stroke: '#6a7a1c', width: 1.1, detail: true },
    { d: boatHull, fill: '#7d9a2a', stroke: '#4a5c12', width: 1.2 },
  ],
  shield: [
    { d: shieldBody, fill: '#5b7fa6', stroke: '#2c3f5c', width: 1.3 },
    { d: shieldRings, fill: null, stroke: '#ffffff', width: 1.3 },
    { d: shieldLens, fill: '#ffd36b', stroke: '#ffd36b', width: 0.6, detail: true },
  ],
  lamp: [
    { d: lampHandle, fill: null, stroke: '#5a3a1c', width: 1.6 },
    { d: lampGlass, fill: '#ffe08a', stroke: '#5a3a1c', width: 1.2 },
    { d: lampFlame, fill: '#ff8a1f', stroke: '#c4520a', width: 0.8, detail: true },
    { d: lampMetal, fill: '#a8703c', stroke: '#5a3a1c', width: 1.2 },
  ],
  glider: [
    { d: gliderWings, fill: '#e6f4f6', stroke: '#1f5f68', width: 1.4 },
    { d: gliderFold, fill: '#5fb3bd', stroke: '#1f5f68', width: 1.1 },
    { d: gliderTrail, fill: null, stroke: '#1f5f68', width: 1.2, detail: true },
  ],
}

/**
 * How the world celebration moves (results screen): rising, falling, spinning, twinkling, (cycle
 * 24, dice) rolling across and bouncing to a stop, or (cycle 27, compasses) swinging back and forth
 * until the needle settles, or (cycle 28, snowflakes) growing exponentially: doubling in size at
 * equal time steps, or (cycle 29, paper boats) sailing along a curve, always pointing along its
 * tangent (the slope of the route at that moment), or (cycle 30, castle shields) flipping over like
 * a switch: true, false, true, false — half a turn at every equal time step.
 */
export type CelebrationStyle = 'rise' | 'fall' | 'spin' | 'twinkle' | 'roll' | 'swing' | 'grow' | 'sail' | 'flip'
export const CELEBRATION_STYLE: Record<RewardKind, CelebrationStyle> = {
  star: 'twinkle',
  flower: 'fall',
  drop: 'rise',
  apple: 'fall',
  cupcake: 'rise',
  coin: 'spin',
  gem: 'twinkle',
  gear: 'spin',
  brick: 'fall',
  bolt: 'twinkle',
  shell: 'rise',
  planet: 'spin',
  die: 'roll',
  compass: 'swing',
  snowflake: 'grow',
  boat: 'sail',
  shield: 'flip',
  lamp: 'swing',
  glider: 'sail',
}

/**
 * The sailing route of the boat celebration (cycle 29): keyframes along y = −k·x·(1 − x) (a
 * parabolic arc, in px), each with the boat turned to the tangent's angle (atan of dy/dx), so the
 * bow always points where the route goes. Used to check WorldCelebration's `cele-sail` keyframes.
 */
export function sailKeyframes(width = 60, height = 28, steps = 4): { pct: number; x: number; y: number; deg: number }[] {
  return Array.from({ length: steps + 1 }, (_, i) => {
    const t = i / steps
    const x = width * t
    const y = -4 * height * t * (1 - t)
    const slope = (-4 * height * (1 - 2 * t)) / width
    return { pct: Math.round(t * 100), x: Math.round(x) || 0, y: Math.round(y) || 0, deg: Math.round((Math.atan(slope) * 180) / Math.PI) || 0 }
  })
}

/**
 * The flipping shields (cycle 30): a toggle switch read as truth values — every step turns the
 * shield half a turn about its vertical axis, so the face shown alternates true (front), false
 * (back), true… Used to check WorldCelebration's `cele-flip` keyframes.
 */
export function flipKeyframes(steps = 4): { pct: number; deg: number; front: boolean }[] {
  return Array.from({ length: steps + 1 }, (_, i) => ({ pct: Math.round((i / steps) * 100), deg: 180 * i, front: i % 2 === 0 }))
}
