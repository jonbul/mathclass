/**
 * Avatar art (cycle 40): original, simple, friendly shapes on a 120 × 120 canvas. Nothing here is a
 * known character; the faces are deliberately cartoon-like (round head, dot eyes) and the skin tones
 * span light to deep. Every part is a short list of SVG shapes, so it stays crisp from 24 px (header,
 * lists) up to 160 px (the editor preview): no thin strokes under 3 units and no tiny details that
 * would turn to mush when small.
 *
 * Colours inside the shapes are placeholders swapped at render time:
 *   SKIN, SKIN_SHADE (ears, neck, nose), HAIR, HAIR_SHADE, BG, BG_SOFT, SHIRT.
 * All other colours are literal. The avatar paints its own background, so it reads the same in the
 * light and the dark theme.
 */

export type ShapeTag = 'circle' | 'ellipse' | 'rect' | 'path' | 'polygon'
export interface Shape {
  tag: ShapeTag
  attrs: Record<string, string | number>
}

const c = (cx: number, cy: number, r: number, fill: string, extra: Record<string, string | number> = {}): Shape => ({
  tag: 'circle',
  attrs: { cx, cy, r, fill, ...extra },
})
const e = (cx: number, cy: number, rx: number, ry: number, fill: string, extra: Record<string, string | number> = {}): Shape => ({
  tag: 'ellipse',
  attrs: { cx, cy, rx, ry, fill, ...extra },
})
const p = (d: string, fill: string, extra: Record<string, string | number> = {}): Shape => ({ tag: 'path', attrs: { d, fill, ...extra } })
const r = (x: number, y: number, w: number, h: number, rx: number, fill: string, extra: Record<string, string | number> = {}): Shape => ({
  tag: 'rect',
  attrs: { x, y, width: w, height: h, rx, fill, ...extra },
})
const line = (d: string, color: string, width = 3.6): Shape =>
  p(d, 'none', { stroke: color, 'stroke-width': width, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' })

const INK = '#2a1f3d'
const WHITE = '#ffffff'

// ---------------------------------------------------------------- colours

/** Six skin tones, light to deep: [skin, shade]. */
export const SKIN_TONES: Record<string, [string, string]> = {
  tone_1: ['#ffe3cc', '#f4c4a1'],
  tone_2: ['#f6c9a2', '#e5a979'],
  tone_3: ['#e0a878', '#c98b57'],
  tone_4: ['#c08552', '#a4693b'],
  tone_5: ['#8e5a34', '#774826'],
  tone_6: ['#5f3c25', '#4c2f1c'],
}

/** Eight hair colours: [hair, shade]. Two playful ones (blue, pink) next to the natural ones. */
export const HAIR_COLORS: Record<string, [string, string]> = {
  black: ['#2b2630', '#18151c'],
  brown: ['#6b4226', '#52311b'],
  chestnut: ['#94502c', '#773e20'],
  blonde: ['#ebc66a', '#d2a947'],
  ginger: ['#d76a22', '#b65618'],
  grey: ['#aaa6b4', '#8d8899'],
  blue: ['#3f7fdc', '#2f64b8'],
  pink: ['#ea6fa7', '#cf5289'],
}

/** Backgrounds: [main, soft] and an optional pattern drawn over the main colour. */
export interface BackgroundArt {
  color: string
  soft: string
  shirt: string
  pattern?: Shape[]
}

const dots = (fill: string): Shape[] =>
  [
    [22, 26],
    [96, 20],
    [104, 52],
    [14, 62],
    [30, 96],
    [92, 92],
  ].map(([x, y]) => c(x, y, 4, fill))

const starShape = (cx: number, cy: number, s: number, fill: string): Shape => {
  const pts: string[] = []
  for (let i = 0; i < 10; i++) {
    const rad = i % 2 === 0 ? s : s * 0.45
    const a = -Math.PI / 2 + (i * Math.PI) / 5
    pts.push(`${(cx + rad * Math.cos(a)).toFixed(1)},${(cy + rad * Math.sin(a)).toFixed(1)}`)
  }
  return { tag: 'polygon', attrs: { points: pts.join(' '), fill } }
}

export const BACKGROUNDS: Record<string, BackgroundArt> = {
  sky: { color: '#a9dbff', soft: '#d3edff', shirt: '#5b3df5', pattern: [
    e(26, 30, 14, 7, '#ffffff', { opacity: 0.8 }),
    e(36, 26, 9, 7, '#ffffff', { opacity: 0.8 }),
    e(98, 40, 11, 5.5, '#ffffff', { opacity: 0.7 }),
  ] },
  mint: { color: '#b2ecd0', soft: '#d6f7e7', shirt: '#2f7de1', pattern: dots('#d6f7e7') },
  sun: { color: '#ffe08a', soft: '#fff0bf', shirt: '#e2446f', pattern: [
    p('M60 60 L40 0 L80 0 Z', '#fff0bf'),
    p('M60 60 L120 30 L120 70 Z', '#fff0bf'),
    p('M60 60 L0 30 L0 70 Z', '#fff0bf'),
  ] },
  peach: { color: '#ffc3a1', soft: '#ffdcc8', shirt: '#2f7de1', pattern: [
    p('M0 20 L120 -10 L120 8 L0 38 Z', '#ffdcc8'),
    p('M0 62 L120 32 L120 50 L0 80 Z', '#ffdcc8'),
    p('M0 104 L120 74 L120 92 L0 122 Z', '#ffdcc8'),
  ] },
  lilac: { color: '#cfbcff', soft: '#e4d9ff', shirt: '#e2446f', pattern: [
    c(14, 20, 16, '#e4d9ff'),
    c(110, 30, 12, '#e4d9ff'),
  ] },
  rose: { color: '#ffb3cb', soft: '#ffd3e1', shirt: '#5b3df5', pattern: [
    p('M20 34 C14 26 4 30 8 38 L20 48 L32 38 C36 30 26 26 20 34 Z', '#ffd3e1'),
    p('M100 22 C96 17 89 20 92 25 L100 32 L108 25 C111 20 104 17 100 22 Z', '#ffd3e1'),
  ] },
  ocean: { color: '#7fcbd9', soft: '#b0e2ea', shirt: '#ffc61a', pattern: [
    p('M0 40 Q15 32 30 40 T60 40 T90 40 T120 40 L120 50 Q105 42 90 50 T60 50 T30 50 T0 50 Z', '#b0e2ea'),
    p('M0 14 Q15 6 30 14 T60 14 T90 14 T120 14 L120 22 Q105 14 90 22 T60 22 T30 22 T0 22 Z', '#b0e2ea'),
  ] },
  night: { color: '#2e3a66', soft: '#46548a', shirt: '#ffc61a', pattern: [
    starShape(22, 26, 6, '#ffe27a'),
    starShape(98, 22, 4.5, '#ffe27a'),
    starShape(104, 64, 3.5, '#ffe27a'),
    c(16, 70, 2.5, '#ffe27a'),
  ] },
}

/**
 * The "planet" backgrounds, one per world (`planet_<world_key>`), earned by finishing it: a deep
 * sky with a small ringed planet in the corner, in that world's own colour.
 */
export const PLANET_WORLDS = [
  'numbers',
  'addition_subtraction',
  'multiplication_division',
  'fractions_decimals',
  'percent_ratio',
  'integers_powers',
  'algebra_1',
  'geometry',
  'algebra_2',
  'trigonometry',
  'calculus',
  'statistics',
  'coordinates',
  'exp_log',
  'adv_calculus',
  'logic_matrices',
  'algebra_3',
  'function_study',
]
const PLANET_COLORS = [
  '#7ccf6a',
  '#4fb6e8',
  '#f2994a',
  '#f2c94c',
  '#ef6fa8',
  '#9b7cf2',
  '#3fc1a5',
  '#e86b5a',
  '#6f8cf2',
  '#c9a26b',
  '#5fd0d8',
  '#f28fd0',
  '#a7d36a',
  '#ffb35c',
  '#8fa4ff',
  '#e7e07a',
  '#d3a679',
  '#b9cfe0',
]
/** The planet background of a world key (an unknown world gets the first colour). */
export function planetBackground(worldKey: string): BackgroundArt {
  const i = Math.max(0, PLANET_WORLDS.indexOf(worldKey))
  const col = PLANET_COLORS[i % PLANET_COLORS.length]
  const ringed = i % 2 === 0
  return {
    color: '#221c58',
    soft: '#3a338a',
    shirt: col,
    pattern: [
      c(14, 44, 2.2, '#ffffff', { opacity: 0.85 }),
      c(30, 14, 2.6, '#ffffff', { opacity: 0.85 }),
      c(108, 76, 2.2, '#ffffff', { opacity: 0.75 }),
      c(10, 82, 1.8, '#ffffff', { opacity: 0.7 }),
      c(92, 26, 15, col),
      c(87, 21, 5, '#ffffff', { opacity: 0.35 }),
      c(97, 32, 3, '#000000', { opacity: 0.15 }),
      ...(ringed
        ? [p('M70 34 Q92 22 116 16', 'none', { stroke: '#ffffff', 'stroke-width': 3.5, 'stroke-linecap': 'round', opacity: 0.85 })]
        : [c(110, 8, 4, '#e8e4ff')]),
    ],
  }
}

// ---------------------------------------------------------------- the body

/** Head centre and size: everything else is placed around these. */
const HX = 60
const HY = 60

export const BODY: Shape[] = [
  // shoulders and shirt (clipped by the round background)
  p('M16 124 C16 100 36 92 60 92 C84 92 104 100 104 124 Z', 'SHIRT'),
  // neck
  r(51, 80, 18, 16, 6, 'SKIN_SHADE'),
  // collar
  p('M48 93 Q60 104 72 93', 'none', { stroke: '#ffffff', 'stroke-width': 3.5, 'stroke-linecap': 'round', opacity: 0.55 }),
  // ears
  c(31, HY + 3, 7, 'SKIN_SHADE'),
  c(89, HY + 3, 7, 'SKIN_SHADE'),
]
export const HEAD: Shape[] = [
  e(HX, HY, 29, 31, 'SKIN'),
  // cheeks
  c(42, 71, 4.5, '#ff7a90', { opacity: 0.32 }),
  c(78, 71, 4.5, '#ff7a90', { opacity: 0.32 }),
  // nose
  e(HX, 66, 3, 2.4, 'SKIN_SHADE'),
]

// ---------------------------------------------------------------- hair

/** Hair has a back layer (behind the head) and a front layer (over the forehead). */
export interface HairArt {
  back: Shape[]
  front: Shape[]
}

export const HAIR: Record<string, HairArt> = {
  none: { back: [], front: [] },
  short: {
    back: [],
    front: [p('M30 58 C28 36 42 26 60 26 C80 26 93 38 90 58 C86 48 80 42 70 41 C62 46 46 46 40 44 C34 47 32 52 30 58 Z', 'HAIR')],
  },
  curly: {
    back: [c(34, 52, 10, 'HAIR'), c(86, 52, 10, 'HAIR')],
    front: [
      c(38, 40, 11, 'HAIR'),
      c(52, 32, 12, 'HAIR'),
      c(68, 32, 12, 'HAIR'),
      c(82, 40, 11, 'HAIR'),
      c(60, 40, 9, 'HAIR'),
      c(46, 38, 7, 'HAIR_SHADE'),
      c(74, 38, 7, 'HAIR_SHADE'),
    ],
  },
  long: {
    back: [p('M26 60 C24 34 40 24 60 24 C80 24 96 34 94 60 L96 100 C90 104 82 104 78 100 L78 70 L42 70 L42 100 C38 104 30 104 24 100 Z', 'HAIR')],
    front: [p('M31 58 C30 38 44 28 60 28 C76 28 90 38 89 58 C84 46 72 40 60 40 C48 40 36 46 31 58 Z', 'HAIR')],
  },
  bun: {
    back: [c(60, 22, 12, 'HAIR'), r(52, 28, 16, 5, 2.5, 'HAIR_SHADE')],
    front: [p('M31 56 C30 38 44 29 60 29 C76 29 90 38 89 56 C84 45 72 41 60 41 C48 41 36 45 31 56 Z', 'HAIR')],
  },
  spiky: {
    back: [],
    front: [p('M30 56 L28 38 L38 42 L40 24 L50 34 L58 18 L66 32 L76 22 L80 38 L92 36 L90 56 C84 46 74 42 60 42 C46 42 36 46 30 56 Z', 'HAIR')],
  },
  afro: {
    back: [c(60, 46, 38, 'HAIR')],
    front: [p('M31 54 C34 42 46 36 60 36 C74 36 86 42 89 54 C82 48 72 46 60 46 C48 46 38 48 31 54 Z', 'HAIR_SHADE')],
  },
  ponytail: {
    back: [p('M84 40 C104 40 108 64 100 86 C96 94 90 90 92 82 C96 66 94 54 84 52 Z', 'HAIR')],
    front: [p('M31 56 C30 37 44 28 60 28 C78 28 91 38 89 56 C82 44 66 38 50 42 C42 44 34 50 31 56 Z', 'HAIR'), c(87, 44, 5, '#ff5d8f')],
  },
}

// ---------------------------------------------------------------- face

const EY = 57
export const EYES: Record<string, Shape[]> = {
  round: [c(48, EY, 4.5, INK), c(72, EY, 4.5, INK), c(49.6, EY - 1.6, 1.5, WHITE), c(73.6, EY - 1.6, 1.5, WHITE)],
  happy: [line(`M42 ${EY + 2} Q48 ${EY - 5} 54 ${EY + 2}`, INK, 3.8), line(`M66 ${EY + 2} Q72 ${EY - 5} 78 ${EY + 2}`, INK, 3.8)],
  wink: [c(48, EY, 4.5, INK), c(49.6, EY - 1.6, 1.5, WHITE), line(`M66 ${EY + 1} Q72 ${EY + 5} 78 ${EY + 1}`, INK, 3.8)],
  sparkle: [
    e(48, EY, 5.5, 6.5, INK),
    e(72, EY, 5.5, 6.5, INK),
    c(50, EY - 2.5, 2.2, WHITE),
    c(74, EY - 2.5, 2.2, WHITE),
    c(46.5, EY + 2.5, 1, WHITE),
    c(70.5, EY + 2.5, 1, WHITE),
  ],
  sleepy: [
    p(`M42.5 ${EY} A5.5 5.5 0 0 0 53.5 ${EY} Z`, INK),
    p(`M66.5 ${EY} A5.5 5.5 0 0 0 77.5 ${EY} Z`, INK),
    line(`M41 ${EY} L55 ${EY}`, INK, 3),
    line(`M65 ${EY} L79 ${EY}`, INK, 3),
  ],
}

const MY = 75
export const MOUTHS: Record<string, Shape[]> = {
  smile: [line(`M51 ${MY - 1} Q60 ${MY + 7} 69 ${MY - 1}`, INK, 3.6)],
  grin: [p(`M49 ${MY - 3} Q60 ${MY - 2} 71 ${MY - 3} Q70 ${MY + 9} 60 ${MY + 9} Q50 ${MY + 9} 49 ${MY - 3} Z`, INK), p(`M52 ${MY - 2.2} L68 ${MY - 2.2} L67 ${MY + 1.5} L53 ${MY + 1.5} Z`, WHITE)],
  open: [e(60, MY + 1, 4.5, 5.5, INK), e(60, MY + 3.5, 3, 2, '#ff7a90')],
  tongue: [
    p(`M50 ${MY - 2} Q60 ${MY + 10} 70 ${MY - 2} Z`, INK),
    p(`M55 ${MY + 2} Q60 ${MY + 12} 65 ${MY + 2} Z`, '#ff6f8e'),
  ],
  calm: [line(`M52 ${MY + 1} Q62 ${MY + 4} 69 ${MY - 3}`, INK, 3.6)],
}

// ---------------------------------------------------------------- accessories

/** Accessories are drawn last (over hair). `back` pieces go behind the head (e.g. headband). */
export interface AccessoryArt {
  back?: Shape[]
  front: Shape[]
}

const GOLD = '#ffc61a'
const GOLD_DARK = '#e0a200'

export const ACCESSORIES: Record<string, AccessoryArt> = {
  none: { front: [] },
  glasses: {
    front: [
      c(48, EY, 9, '#ffffff', { opacity: 0.25, stroke: INK, 'stroke-width': 3.2 }),
      c(72, EY, 9, '#ffffff', { opacity: 0.25 }),
      c(72, EY, 9, 'none', { stroke: INK, 'stroke-width': 3.2 }),
      c(48, EY, 9, 'none', { stroke: INK, 'stroke-width': 3.2 }),
      line(`M57 ${EY - 1} Q60 ${EY - 3} 63 ${EY - 1}`, INK, 3),
      line(`M39 ${EY - 2} L31 ${EY - 4}`, INK, 3),
      line(`M81 ${EY - 2} L89 ${EY - 4}`, INK, 3),
    ],
  },
  sunglasses: {
    front: [
      p(`M37 ${EY - 6} L58 ${EY - 6} L57 ${EY + 3} Q55 ${EY + 8} 48 ${EY + 8} Q40 ${EY + 8} 38 ${EY + 3} Z`, '#2b2b4a'),
      p(`M62 ${EY - 6} L83 ${EY - 6} L82 ${EY + 3} Q80 ${EY + 8} 72 ${EY + 8} Q65 ${EY + 8} 63 ${EY + 3} Z`, '#2b2b4a'),
      r(56, EY - 6, 8, 3.5, 1.5, '#2b2b4a'),
      line(`M37 ${EY - 4} L31 ${EY - 5}`, '#2b2b4a', 3),
      line(`M83 ${EY - 4} L89 ${EY - 5}`, '#2b2b4a', 3),
      p(`M41 ${EY - 3} L46 ${EY - 3} L42 ${EY + 3} Z`, '#ffffff', { opacity: 0.45 }),
      p(`M66 ${EY - 3} L71 ${EY - 3} L67 ${EY + 3} Z`, '#ffffff', { opacity: 0.45 }),
    ],
  },
  cap: {
    front: [
      p('M29 48 C29 24 44 15 60 15 C76 15 91 24 91 48 Z', '#2f7de1'),
      p('M60 15 C52 22 50 36 51 48 L47 48 C46 34 50 22 60 15 Z', '#5b9cf0'),
      p('M58 44 L100 44 Q112 46 106 53 L58 53 Z', '#1f5fbf'),
      r(29, 44, 62, 6, 3, '#1f5fbf'),
      c(60, 15.5, 3.8, '#ffc61a'),
    ],
  },
  bow: {
    front: [
      p('M70 30 L84 22 Q88 30 84 38 Z', '#ff5d8f'),
      p('M98 30 L84 22 Q80 30 84 38 Z', '#ff5d8f'),
      p('M70 30 L84 22 L84 38 Z', '#ff5d8f'),
      c(84, 30, 4.5, '#d63f73'),
    ],
  },
  flower: {
    front: [
      ...[0, 72, 144, 216, 288].map((deg) => {
        const a = (deg * Math.PI) / 180
        return c(+(82 + 6 * Math.cos(a)).toFixed(1), +(32 + 6 * Math.sin(a)).toFixed(1), 5, '#ffffff')
      }),
      c(82, 32, 4.5, GOLD),
    ],
  },
  headphones: {
    back: [p('M27 60 C24 26 42 16 60 16 C78 16 96 26 93 60', 'none', { stroke: '#3b3f8f', 'stroke-width': 6, 'stroke-linecap': 'round' })],
    front: [
      r(20, 50, 15, 24, 7, '#5b3df5'),
      r(85, 50, 15, 24, 7, '#5b3df5'),
      r(24, 54, 7, 16, 3.5, '#8f7bff'),
      r(89, 54, 7, 16, 3.5, '#8f7bff'),
    ],
  },
  crown: {
    front: [
      p('M36 38 L38 16 L49 28 L60 12 L71 28 L82 16 L84 38 Z', GOLD),
      r(35, 34, 50, 8, 3, GOLD_DARK),
      c(60, 24, 3.5, '#e2446f'),
      c(45, 31, 2.5, '#2fb4e8'),
      c(75, 31, 2.5, '#2fb4e8'),
    ],
  },
  star_clip: {
    front: [starShape(82, 32, 12, GOLD), starShape(82, 32, 5, '#fff3b0')],
  },
}

// ---------------------------------------------------------------- frame

export const FRAMES: Record<string, Shape[]> = {
  none: [],
  gold: [
    c(60, 60, 56, 'none', { stroke: GOLD, 'stroke-width': 8 }),
    c(60, 60, 56, 'none', { stroke: GOLD_DARK, 'stroke-width': 2, 'stroke-dasharray': '4 8' }),
    starShape(60, 6, 7, GOLD),
    starShape(60, 6, 3, '#fff3b0'),
  ],
}
