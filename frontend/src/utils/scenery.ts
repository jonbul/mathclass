import { MAP, nodeX, nodeY, pathHeight, segmentAtY, type MapScene } from './worlds'

/**
 * Layout of the decorative scenery behind a world's path (cycle 9). Pure and deterministic, so the
 * map looks the same on every visit and the SVG stays small: a few motifs per path step, placed in
 * the gutters beside the 300px path column. Coordinates are in the 600px-wide scene space (the
 * path column is its middle third, see MAP.SCENE_W).
 */
export interface Decor {
  kind: string
  x: number
  y: number
  /** Small variant number (e.g. how many counting stones, tree grid size). */
  v: number
  /** Mirror horizontally. */
  flip: boolean
  /**
   * Not wholly inside the narrowest phone map (cycle 32): a sprite the edge of a 410–600px map would
   * cut in half (the desktop grid's 410–506px cards, tablets), so it is drawn only where the whole
   * 600px scene is visible (WorldScenery hides it below 640px and from 900px).
   */
  wide: boolean
}

/** A horizontal river (river scene) and the bridge where the path crosses it. */
export interface River {
  y: number
  /** River half-height. */
  h: number
  d: string
  bridge: { x: number; y: number; angle: number }
}

export interface SceneLayout {
  width: number
  height: number
  /** Node pads (scene space). */
  pads: { x: number; y: number }[]
  decor: Decor[]
  /** Night-only sparkles (fireflies, stars, lit windows…). */
  night: { x: number; y: number; v: number }[]
  rivers: River[]
  /** Sea level (mountain scene), else null. */
  seaY: number | null
}

const SHIFT = (MAP.SCENE_W - MAP.COL_W) / 2

/** Motifs per scene, cycled through the gutter slots. */
export const MOTIFS: Record<MapScene, string[]> = {
  meadow: ['stones', 'flower', 'tuft', 'bush', 'stones', 'mushroom', 'flower', 'tuft'],
  river: ['reeds', 'rock', 'tuft', 'reeds', 'duck', 'rock'],
  orchard: ['trees', 'field', 'fence', 'trees', 'basket', 'field'],
  bakery: ['house', 'pizza', 'cake', 'house', 'tart', 'bunting'],
  market: ['stall', 'scale', 'crate', 'tag', 'stall', 'lantern'],
  mountain: ['peak', 'cloud', 'bird', 'peak'],
  workshop: ['balance', 'xbox', 'gear', 'puzzle', 'bench', 'xbox', 'lamp', 'gear'],
  builder: ['crane', 'blocks', 'compass', 'setsquare', 'cone', 'blocks', 'protractor', 'compass'],
  // cycle 13: function city (roads drawn as graphs), lighthouse coast, space observatory
  city: ['tower', 'parabola', 'fsign', 'car', 'tower', 'lineroad', 'streetlamp', 'parabola'],
  coast: ['lighthouse', 'sailboat', 'shadowpole', 'gull', 'buoy', 'cliff', 'sailboat', 'shadowpole'],
  observatory: ['telescope', 'orbit', 'comet', 'dome', 'planet', 'telescope', 'orbit', 'starburst'],
  // cycle 24: carnival of chance (statistics & probability): a pie-chart Ferris wheel, dice,
  // balloons, spinners, a striped tent, bunting whose flags form a bar chart, a bag of marbles
  fairground: ['ferris', 'dice', 'balloons', 'spinner', 'tent', 'barflags', 'marbles', 'dice'],
  // cycle 27: harbour of navigation (coordinates & vectors): a compass rose, ships sailing along
  // their vector arrows, a beacon whose beams are straight lines, sonar circles around a point,
  // a sea chart where two moves add up (vector addition), an anchor, cargo stacked on a grid
  harbour: ['compassrose', 'vectorship', 'beacon', 'sonar', 'anchor', 'seachart', 'vectorship', 'cargo'],
  // cycle 28: mountain observatory of growth (exponentials, logarithms & series): a trail that
  // climbs like y = 2^x with flags where the height doubles, a tree whose branches double at each
  // fork, a glacier melting by halves, a square cut in halves of halves (1/2 + 1/4 + … → 1), a
  // signpost with a logarithmic scale (1, 10, 100, 1000 equally spaced), stars growing in a
  // geometric sequence, a little summit observatory
  summit: ['growthtrail', 'doublingtree', 'glacier', 'halvingsquare', 'summithut', 'starseq', 'logsign', 'doublingtree'],
  // cycle 29: river delta of change (advanced calculus): a plank bridge that touches the curved bank
  // at one point (a tangent), a field under a curve cut into strips (the area as a sum), a paper
  // boat on its shortest route across, a reservoir filling up (the integral of the inflow), lily
  // pads that grow in proportion to their size (dy/dx = ky), the net of an open box (optimisation),
  // a delta fanning out into channels
  delta: ['tangentbridge', 'riemannfield', 'routeboat', 'reservoir', 'lilypads', 'openbox', 'deltafan', 'routeboat'],
  // cycle 30: castle of logic (logic, sets & matrices): a gate whose lamp lights only when both
  // switches are up (p ∧ q), a courtyard tiled as a 3 × 3 matrix between big brackets, two round
  // fountains that overlap like a Venn diagram (the shared basin is the intersection), a tower
  // with its pennant, a row of levers with the lamp of their truth-table row, an archway shaped
  // like matrix brackets, a banner with the set symbol ∩
  castle: ['logicgate', 'matrixyard', 'vennfountain', 'castletower', 'leverrow', 'bracketarch', 'setbanner', 'vennfountain'],
  // cycle 46: mine of roots (algebra III): a tunnel with its rails, a cart carrying a crate of x,
  // crystals in the shape of a root sign, a ladder that steps down like Ruffini's table, a hanging
  // lamp, a pickaxe on its rock, a board with x⁴
  mine: ['minetunnel', 'minecart', 'rootcrystal', 'mineladder', 'minelamp', 'pickaxe', 'powerboard', 'rootcrystal'],
  // cycle 48: glider valley (the study of functions): a glider with its dashed trail ∩, a hill with a
  // flag at its maximum, a dip with a ball at its minimum, a curve that climbs beside a wall and
  // never touches it (an asymptote), a field between two curves, a windsock, a board with f″
  gliders: ['gliderarc', 'peakflag', 'dipball', 'asymwall', 'areafield', 'windsock', 'curveboard', 'gliderarc'],
  generic: ['hill', 'spark', 'cloud', 'spark'],
}
/** Below sea level (mountain scene). */
export const DEEP_MOTIFS = ['fish', 'weed', 'bubbles', 'coral', 'fish', 'jelly']

/** Tiny deterministic hash → [0, 1). */
function rand(n: number): number {
  const x = Math.sin(n * 12.9898 + 78.233) * 43758.5453
  return x - Math.floor(x)
}

/** Wavy band path from x=0 to x=width around `y` (half-height `h`). */
export function riverPath(y: number, h: number, width: number, seed: number): string {
  const a = 4 + rand(seed) * 4
  const top = `M 0 ${y - h} C ${width * 0.25} ${y - h - a}, ${width * 0.5} ${y - h + a}, ${width * 0.75} ${y - h} S ${width} ${y - h - a}, ${width} ${y - h}`
  const bottom = `L ${width} ${y + h} C ${width * 0.75} ${y + h + a}, ${width * 0.5} ${y + h - a}, ${width * 0.25} ${y + h} S 0 ${y + h + a}, 0 ${y + h} Z`
  return `${top} ${bottom}`
}

/** Half-size of the box a gutter sprite is assumed to fill (scene units). */
export const DECOR_HALF = 26

/**
 * Boxes (x0, y0, x1, y1; scene space) that scenery must stay clear of: every node circle, its
 * lesson button (40px, right of the circle) and its label. Exported so a test can check clearance.
 */
export function protectedBoxes(count: number): [number, number, number, number][] {
  const out: [number, number, number, number][] = []
  for (let i = 0; i < Math.max(0, count); i++) {
    const cx = nodeX(i) + SHIFT
    const cy = nodeY(i)
    out.push([cx - 44, cy - 44, cx + 44, cy + 50], [cx + 38, cy - 46, cx + 86, cy], [cx - 75, cy + 44, cx + 75, cy + 100])
  }
  return out
}

/**
 * How far a drawn sprite reaches from its centre against nodes, buttons and labels (cycle 30): the
 * biggest ones (scaled lily pads…) reach about 33, so the old ±26 let one touch a label by ~9px;
 * 3px of margin on top.
 */
export const DECOR_CLEAR = 36
/**
 * Sprites that rise higher above their centre than DECOR_CLEAR (cycle 32: the castle's bracket arch
 * reaches 37 and its ivy sat right under a label): clearance above the centre, measured in Chromium
 * (bounding box + 5px margin). Everything else keeps the symmetric DECOR_CLEAR.
 */
export const CLEAR_UP: Record<string, number> = { bracketarch: 44 }
const hits = (x: number, y: number, b: number[], m = DECOR_CLEAR, up = m) => x + m > b[0] && x - m < b[2] && y + m > b[1] && y - up < b[3]

/**
 * Visible scene x-range on narrow phones: the 600-unit scene is centred in the map, which is
 * (viewport − 38)px wide (page padding 2 × 16px, card border 2 × 3px) — 322px at 360, 352px at 390.
 */
export const PHONE_VIEWS: [number, number][] = [
  [139, 461],
  [124, 476],
]
/** Viewport widths (px) the maps must be clean at (cycle 30: every width between, not just 360 and 390). */
export const PHONE_WIDTHS: [number, number] = [340, 430]
const viewAt = (w: number): [number, number] => [300 - (w - 38) / 2, 300 + (w - 38) / 2]
/** Left edge of the visible range sweeps over [LEFT_EDGE[0], LEFT_EDGE[1]] as the viewport goes 430 → 340px. */
const LEFT_EDGE = [viewAt(PHONE_WIDTHS[1])[0], viewAt(PHONE_WIDTHS[0])[0]]
const RIGHT_EDGE = [viewAt(PHONE_WIDTHS[0])[1], viewAt(PHONE_WIDTHS[1])[1]]
/** How far a scaled sprite really reaches from its centre (drawings span about ±30 × 1.2, beams more). */
export const SPRITE_REACH = 40

/**
 * Would a sprite at x be cut by the edge of a phone-width map (partly in view, partly out) at any
 * viewport width from 340 to 430px? It must be wholly inside the narrowest view or wholly outside
 * the widest one, on both edges.
 */
export function croppedOnPhone(x: number, reach = SPRITE_REACH): boolean {
  const l = x - reach
  const r = x + reach
  return !(l >= LEFT_EDGE[1] || r <= LEFT_EDGE[0]) || !(r <= RIGHT_EDGE[0] || l >= RIGHT_EDGE[1])
}

/** Wholly inside the narrowest phone map (340px), so inside every wider one too. */
export function insidePhoneView(x: number, reach = SPRITE_REACH): boolean {
  return x - reach >= LEFT_EDGE[1] && x + reach <= RIGHT_EDGE[0]
}

/**
 * Nearest free spot for a sprite wanted at (x, y): same place if clear, else nudged up/down, then
 * outwards; never on a node, button or label, never half cut by a phone's edge (cycle 29), never
 * outside the map. Null when there is no such spot (the sprite is left out).
 */
function clearSpot(kind: string, x: number, y: number, boxes: number[][], placed: { x: number; y: number }[], width: number, height: number) {
  const free = (px: number, py: number) =>
    px - DECOR_HALF >= 0 &&
    px + DECOR_HALF <= width &&
    py - DECOR_HALF >= 0 &&
    py + DECOR_HALF <= height &&
    !croppedOnPhone(px) &&
    !boxes.some((b) => hits(px, py, b, DECOR_CLEAR, CLEAR_UP[kind])) &&
    !placed.some((d) => Math.abs(d.x - px) < 2 * DECOR_HALF && Math.abs(d.y - py) < 2 * DECOR_HALF)
  if (free(x, y)) return { x, y }
  const dir = x < width / 2 ? -1 : 1
  for (let dx = 0; dx <= 120; dx += 12) {
    for (let dy = 0; dy <= 100; dy += 10) {
      for (const sy of dy === 0 ? [1] : [-1, 1]) if (free(x + dir * dx, y + sy * dy)) return { x: x + dir * dx, y: y + sy * dy }
    }
  }
  return null
}

export function sceneLayout(scene: MapScene, count: number): SceneLayout {
  const n = Math.max(0, count)
  const height = pathHeight(Math.max(1, n))
  const width = MAP.SCENE_W
  const pads = Array.from({ length: n }, (_, i) => ({ x: nodeX(i) + SHIFT, y: nodeY(i) + 34 }))
  const seaY = scene === 'mountain' ? Math.round(height * 0.46) : null
  const motifs = MOTIFS[scene] ?? MOTIFS.generic

  const decor: Decor[] = []
  const boxes = protectedBoxes(n)
  const night: SceneLayout['night'] = []
  let k = 0
  for (let i = 0; i < n; i++) {
    const y = nodeY(i)
    const odd = i % 2 === 1
    // Two gutter slots per step (always visible on a phone), two far slots (wide cards only).
    const slots = [
      // phone slots wholly inside a 340px map; wide-only slots wholly outside a 430px one (cycle 30)
      { x: 192 + (rand(i * 7 + 1) - 0.5) * 6, y: y + (odd ? 46 : -6) },
      { x: 408 + (rand(i * 7 + 2) - 0.5) * 6, y: y + (odd ? -6 : 46) },
      { x: 28 + rand(i * 7 + 3) * 34, y: y + 20 + rand(i * 7 + 4) * 40 },
      { x: 572 - rand(i * 7 + 5) * 34, y: y - 10 + rand(i * 7 + 6) * 40 },
      // two more wide-only slots between the others (cycle 30: the stricter phone rule leaves fewer near ones)
      { x: 30 + rand(i * 7 + 8) * 32, y: y - 56 + rand(i * 7 + 9) * 16 },
      { x: 570 - rand(i * 7 + 10) * 32, y: y + 56 + rand(i * 7 + 11) * 16 },
    ]
    for (const s of slots) {
      const deep = seaY != null && s.y > seaY + 30
      const list = deep ? DEEP_MOTIFS : motifs
      // Mountains only above the sea; keep the slot free right at the waterline.
      if (seaY != null && Math.abs(s.y - seaY) <= 30) {
        k++
        continue
      }
      const kind = list[(k + i) % list.length]
      const at = clearSpot(kind, Math.round(s.x), Math.round(s.y), boxes, decor, width, height)
      if (!at) {
        k++
        continue
      }
      decor.push({ kind, x: Math.round(at.x), y: Math.round(at.y), v: k % 5, flip: rand(k + 11) > 0.5, wide: !insidePhoneView(Math.round(at.x)) })
      k++
    }
    night.push({ x: Math.round(130 + rand(i * 5 + 9) * 90), y: Math.round(y - 30 + rand(i * 3 + 2) * 60), v: i % 3 })
    night.push({ x: Math.round(390 + rand(i * 5 + 4) * 90), y: Math.round(y + 10 + rand(i * 3 + 8) * 60), v: (i + 1) % 3 })
  }

  const rivers: River[] =
    scene === 'river'
      ? Array.from({ length: Math.max(0, n - 1) }, (_, i) => {
          // Between the label of node i and node i+1; alternate wide river / narrow stream.
          const ry = nodeY(i) + 106
          const h = i % 2 === 0 ? 17 : 12
          const p = segmentAtY(i, ry)
          return { y: ry, h, d: riverPath(ry, h, width, i + 1), bridge: { x: Math.round(p.x + SHIFT), y: ry, angle: Math.round(p.angle) } }
        })
      : []

  return { width, height, pads, decor, night, rivers, seaY }
}

/** SVG path of one pizza slice (`k` of `of`) of radius r, centred at 0,0. */
export function slicePath(k: number, of: number, r: number): string {
  const a0 = (k / of) * Math.PI * 2 - Math.PI / 2
  const a1 = ((k + 1) / of) * Math.PI * 2 - Math.PI / 2
  const p = (a: number) => `${(Math.cos(a) * r).toFixed(1)} ${(Math.sin(a) * r).toFixed(1)}`
  return `M 0 0 L ${p(a0)} A ${r} ${r} 0 0 1 ${p(a1)} Z`
}

/**
 * Depth ruler of the mountain scene (world 6). The labels sit LEFT of the ruler line (right-aligned)
 * and the line hugs the path column's left edge, so on a 390px phone the labels never run into the
 * node labels (each up to 150px wide, centred on its node; the leftmost column's labels start at
 * scene x = SHIFT + nodeX(3) − 75 = 153). Marks every 75px around sea level.
 */
export const RULER = {
  /** Ruler line x (scene space): just left of the path column. */
  x: SHIFT - 3,
  /** Labels end this far left of the line (text-anchor: end). */
  labelDx: -6,
  /** Widest label ("+3", "−3") at 11px heavy ≈ 15px; 16 for safety. */
  labelW: 16,
  /** Label font size (px). */
  font: 11,
} as const

export function rulerMarks(seaY: number | null, height: number): { y: number; label: string }[] {
  if (seaY == null) return []
  const marks: { y: number; label: string }[] = []
  for (let k = -3; k <= 3; k++) {
    const y = seaY + k * 75
    if (y < 24 || y > height - 12) continue
    marks.push({ y, label: k === 0 ? '0' : k < 0 ? `+${-k}` : `−${k}` })
  }
  return marks
}

/** Closed gear outline (`teeth` square-ish teeth) centred at 0,0: one path keeps the SVG small. */
export function gearPath(teeth: number, rOut: number, rIn: number): string {
  const pts: string[] = []
  const step = (Math.PI * 2) / teeth
  const f = (a: number, r: number) => `${(Math.cos(a) * r).toFixed(1)} ${(Math.sin(a) * r).toFixed(1)}`
  for (let k = 0; k < teeth; k++) {
    const a = k * step
    pts.push(f(a - step * 0.3, rIn), f(a - step * 0.18, rOut), f(a + step * 0.18, rOut), f(a + step * 0.3, rIn))
  }
  return `M ${pts.join(' L ')} Z`
}

/**
 * A road drawn as the graph of a function inside a w × h box centred at 0,0 (scene motif of the
 * function city): `kind` "parabola" = y = x² over x ∈ [−1, 1], "line" = y = x over [−1, 1]. Points
 * are sampled from the formula itself, so the road really is the graph (y up → screen y down).
 */
export function roadGraph(kind: 'parabola' | 'line', w: number, h: number, samples = 12): string {
  const pts: string[] = []
  for (let i = 0; i <= samples; i++) {
    const x = -1 + (2 * i) / samples
    const y = kind === 'parabola' ? x * x * 2 - 1 : x
    pts.push(`${((x * w) / 2).toFixed(1)} ${((-y * h) / 2).toFixed(1)}`)
  }
  return `M ${pts.join(' L ')}`
}

/** Elliptic orbit (radii rx, ry) around 0,0 as one closed path (observatory; rotate it with a transform). */
export function orbitPath(rx: number, ry: number): string {
  return `M ${-rx} 0 A ${rx} ${ry} 0 1 0 ${rx} 0 A ${rx} ${ry} 0 1 0 ${-rx} 0 Z`
}

/** Tick marks of a protractor of radius r (every 15°, longer every 45°), centred at 0,0, opening up. */
export function protractorTicks(r: number): string {
  const out: string[] = []
  for (let deg = 0; deg <= 180; deg += 15) {
    const a = Math.PI + (deg * Math.PI) / 180
    const len = deg % 45 === 0 ? 5 : 3
    const p = (rr: number) => `${(Math.cos(a) * rr).toFixed(1)} ${(Math.sin(a) * rr).toFixed(1)}`
    out.push(`M ${p(r)} L ${p(r - len)}`)
  }
  return out.join(' ')
}

/** Pips of a die face 1–6 (offsets from the face centre, face ±9). */
export const DIE_PIPS: [number, number][][] = [
  [[0, 0]],
  [[-4.5, -4.5], [4.5, 4.5]],
  [[-4.5, -4.5], [0, 0], [4.5, 4.5]],
  [[-4.5, -4.5], [4.5, -4.5], [-4.5, 4.5], [4.5, 4.5]],
  [[-4.5, -4.5], [4.5, -4.5], [0, 0], [-4.5, 4.5], [4.5, 4.5]],
  [[-4.5, -4.5], [4.5, -4.5], [-4.5, 0], [4.5, 0], [-4.5, 4.5], [4.5, 4.5]],
]

/**
 * Bunting of the fairground (cycle 24) that is really a bar chart: `n` flags hanging from a rope
 * between x = −w/2 and w/2, each `heights[k]` long. Returns the flag rectangles (x, width, top,
 * height) so the scene and the tests use the same numbers.
 */
export function barFlags(heights: number[], w: number, ropeY: number): { x: number; w: number; y: number; h: number }[] {
  const n = heights.length
  const slot = w / n
  return heights.map((h, k) => ({ x: Number((-w / 2 + k * slot + slot * 0.15).toFixed(1)), w: Number((slot * 0.7).toFixed(1)), y: ropeY, h }))
}

/**
 * Compass rose of the harbour (cycle 27), centred at 0,0: `main` = the four long points (N, E, S, W;
 * N first, pointing up, tip at radius r), `minor` = the four short diagonal points (radius 0.6 r).
 * Each point is a kite (centre, side, tip, side), so one path per set keeps the SVG small.
 */
export function compassRose(r: number): { main: string; north: string; minor: string; tips: [number, number][] } {
  const p = (a: number, rr: number) => `${(Math.cos(a) * rr).toFixed(1)} ${(Math.sin(a) * rr).toFixed(1)}`
  const kite = (a: number, rr: number) => `M 0 0 L ${p(a - Math.PI / 4, rr * 0.22)} L ${p(a, rr)} L ${p(a + Math.PI / 4, rr * 0.22)} Z`
  const kites = (offset: number, rr: number) => Array.from({ length: 4 }, (_, k) => kite(offset + (k * Math.PI) / 2, rr)).join(' ')
  const tips = Array.from({ length: 4 }, (_, k) => {
    const a = -Math.PI / 2 + (k * Math.PI) / 2
    return [Number((Math.cos(a) * r).toFixed(1)), Number((Math.sin(a) * r).toFixed(1))] as [number, number]
  })
  return { main: kites(-Math.PI / 2, r), north: kite(-Math.PI / 2, r), minor: kites(-Math.PI / 4, r * 0.6), tips }
}

/**
 * A vector arrow (cycle 27) from (x0, y0) to (x0 + dx, y0 + dy), screen space: the shaft stops at
 * the base of the head, and the head's tip is exactly the end point (so arrows that add up really
 * meet tip to tail). `head` = head length.
 */
export function vectorArrow(dx: number, dy: number, x0 = 0, y0 = 0, head = 6): { shaft: string; head: string; tip: [number, number] } {
  const L = Math.hypot(dx, dy) || 1
  const ux = dx / L
  const uy = dy / L
  const h = Math.min(head, L * 0.6)
  const tip: [number, number] = [x0 + dx, y0 + dy]
  const bx = tip[0] - ux * h
  const by = tip[1] - uy * h
  const w = h * 0.55
  const f = (n: number) => n.toFixed(1)
  return {
    shaft: `M ${f(x0)} ${f(y0)} L ${f(bx)} ${f(by)}`,
    head: `M ${f(tip[0])} ${f(tip[1])} L ${f(bx - uy * w)} ${f(by + ux * w)} L ${f(bx + uy * w)} ${f(by - ux * w)} Z`,
    tip,
  }
}

/**
 * The sea chart of the harbour (cycle 27): two moves u and v sailed one after the other, and the
 * direct route u + v (dashed), in grid cells of `cell` px, starting at (x0, y0); y up on the chart,
 * so the screen y is flipped. Variant `v` picks the moves.
 */
export const CHART_MOVES: [[number, number], [number, number]][] = [
  [[2, 1], [1, 2]],
  [[3, 0], [-1, 2]],
  [[1, 2], [2, -1]],
]
export function seaChart(v: number, cell: number, x0: number, y0: number) {
  const [u, w] = CHART_MOVES[((v % CHART_MOVES.length) + CHART_MOVES.length) % CHART_MOVES.length]
  const a = vectorArrow(u[0] * cell, -u[1] * cell, x0, y0, 5)
  const b = vectorArrow(w[0] * cell, -w[1] * cell, a.tip[0], a.tip[1], 5)
  const sum = vectorArrow((u[0] + w[0]) * cell, -(u[1] + w[1]) * cell, x0, y0, 5)
  return { u, v: w, arrows: [a, b], sum }
}

// ---- mountain observatory of growth (cycle 28, world 14)

/**
 * The growth trail (cycle 28): y = a·2^x drawn in screen space from x = 0 to x = `steps` (one step =
 * `dx` px), starting `y0` px above the base line and doubling every step (screen y up = negative).
 * `flags` = the points at whole steps, where the height has doubled again.
 */
export function growthTrail(steps: number, dx: number, y0: number, x0 = 0, base = 0): { d: string; flags: [number, number][] } {
  const pts: string[] = []
  const N = steps * 6
  for (let i = 0; i <= N; i++) {
    const t = (i / N) * steps
    pts.push(`${(x0 + t * dx).toFixed(1)} ${(base - y0 * 2 ** t).toFixed(1)}`)
  }
  const flags = Array.from({ length: steps + 1 }, (_, k) => [Number((x0 + k * dx).toFixed(1)), Number((base - y0 * 2 ** k).toFixed(1))] as [number, number])
  return { d: `M ${pts.join(' L ')}`, flags }
}

/**
 * A doubling tree (cycle 28): a trunk that forks in two at every level, so level k has 2^k
 * branches; `tips` = the 2^levels branch ends (where the leaves go). Screen space, trunk foot at 0,0.
 */
export function doublingTree(levels: number, trunk: number): { d: string; tips: [number, number][] } {
  const segs: string[] = []
  let ends: [number, number, number][] = [[0, -trunk, -Math.PI / 2]]
  segs.push(`M 0 0 L 0 ${-trunk}`)
  let len = trunk * 0.72
  for (let k = 0; k < levels; k++) {
    const next: [number, number, number][] = []
    const spread = 0.55 - k * 0.06
    for (const [x, y, a] of ends) {
      for (const da of [-spread, spread]) {
        const b = a + da
        const nx = x + Math.cos(b) * len
        const ny = y + Math.sin(b) * len
        segs.push(`M ${x.toFixed(1)} ${y.toFixed(1)} L ${nx.toFixed(1)} ${ny.toFixed(1)}`)
        next.push([nx, ny, b])
      }
    }
    ends = next
    len *= 0.7
  }
  return { d: segs.join(' '), tips: ends.map(([x, y]) => [Number(x.toFixed(1)), Number(y.toFixed(1))] as [number, number]) }
}

/**
 * The halving square (cycle 28): a `size` square cut into pieces of 1/2, 1/4, 1/8 … of it (each
 * piece half of what is left, alternating vertical and horizontal cuts), `n` pieces; together they
 * fill 1 − 1/2^n of the square — the infinite geometric series 1/2 + 1/4 + … = 1. Top-left at x0, y0.
 */
export function halvingSquare(size: number, n: number, x0 = 0, y0 = 0): { x: number; y: number; w: number; h: number }[] {
  const out: { x: number; y: number; w: number; h: number }[] = []
  let x = x0
  let y = y0
  let w = size
  let h = size
  for (let k = 0; k < n; k++) {
    if (k % 2 === 0) {
      out.push({ x, y, w: w / 2, h })
      x += w / 2
      w /= 2
    } else {
      out.push({ x, y, w, h: h / 2 })
      y += h / 2
      h /= 2
    }
  }
  return out.map((r) => ({ x: Number(r.x.toFixed(2)), y: Number(r.y.toFixed(2)), w: Number(r.w.toFixed(2)), h: Number(r.h.toFixed(2)) }))
}

/** Marks of the logarithmic signpost (cycle 28): 1, 10, 100, 1000 equally spaced (log₁₀), `gap` px apart. */
export function logScaleMarks(gap: number, y0 = 0): { y: number; label: string }[] {
  return [1, 10, 100, 1000].map((v) => ({ y: Number((y0 - Math.log10(v) * gap).toFixed(1)), label: String(v) }))
}

/** Five-pointed star of outer radius r centred at x, y (one path). */
export function starPath(r: number, x = 0, y = 0): string {
  const pts = Array.from({ length: 10 }, (_, k) => {
    const a = -Math.PI / 2 + (k * Math.PI) / 5
    const rr = k % 2 ? r * 0.45 : r
    return `${(x + Math.cos(a) * rr).toFixed(1)} ${(y + Math.sin(a) * rr).toFixed(1)}`
  })
  return `M ${pts.join(' L ')} Z`
}

// ---- river delta of change (cycle 29, world 15)

/**
 * A curved river bank y = −a·x² (screen y down = negative is up) sampled from −span to span, and
 * the plank bridge tangent to it at x = `at`: through (at, −a·at²) with slope −2a·at, `half` px
 * long on each side. Screen space, the bank's top at 0,0 shifted by (x0, y0).
 */
export function tangentBridge(a: number, at: number, span: number, half: number, x0 = 0, y0 = 0) {
  const f = (x: number) => -a * x * x
  const pts: string[] = []
  const N = 16
  for (let i = 0; i <= N; i++) {
    const x = -span + (2 * span * i) / N
    pts.push(`${(x0 + x).toFixed(1)} ${(y0 - f(x)).toFixed(1)}`)
  }
  const m = -2 * a * at
  const touch: [number, number] = [Number((x0 + at).toFixed(1)), Number((y0 - f(at)).toFixed(1))]
  const dx = half / Math.hypot(1, m)
  const end = (s: number): [number, number] => [Number((touch[0] + s * dx).toFixed(1)), Number((touch[1] - s * dx * m).toFixed(1))]
  return { bank: `M ${pts.join(' L ')}`, bridge: [end(-1), end(1)] as [[number, number], [number, number]], touch, slope: m }
}

/**
 * The strips under a curve (cycle 29): `n` rectangles of equal width between x0 and x0 + width,
 * each as tall as the curve h(t) at its middle (t in 0…1), standing on the base line `base`
 * (screen space, up = negative). Their total area approaches the area under the curve.
 */
export function riemannStrips(n: number, width: number, h: (t: number) => number, x0 = 0, base = 0): { x: number; y: number; w: number; h: number }[] {
  const w = width / n
  return Array.from({ length: n }, (_, i) => {
    const hh = h((i + 0.5) / n)
    return { x: Number((x0 + i * w).toFixed(2)), y: Number((base - hh).toFixed(2)), w: Number(w.toFixed(2)), h: Number(hh.toFixed(2)) }
  })
}

/** Lily pads growing in proportion to their size (dy/dx = ky, cycle 29): radii r0·g^k. */
export function lilyRadii(n: number, r0: number, g: number): number[] {
  return Array.from({ length: n }, (_, k) => Number((r0 * g ** k).toFixed(2)))
}

/**
 * The net of an open box (cycle 29, optimisation): a `size` square with a `cut` square removed from
 * every corner (one closed outline, a plus shape), and the fold lines of the base. Centred on 0,0.
 * The box it folds into has volume (size − 2·cut)²·cut.
 */
export function openBoxNet(size: number, cut: number): { outline: string; folds: string; volume: number } {
  const h = size / 2
  const c = h - cut
  const p: [number, number][] = [
    [-c, -h], [c, -h], [c, -c], [h, -c], [h, c], [c, c], [c, h], [-c, h], [-c, c], [-h, c], [-h, -c], [-c, -c],
  ]
  const outline = `M ${p.map(([x, y]) => `${x} ${y}`).join(' L ')} Z`
  const folds = `M ${-c} ${-c} H ${c} V ${c} H ${-c} Z`
  return { outline, folds, volume: (size - 2 * cut) ** 2 * cut }
}

// ---- castle of logic (cycle 30, world 16)

/** Logic gates of the castle (cycle 30): the lamp of a gate with switches a and b. */
export type GateOp = 'and' | 'or' | 'xor' | 'implies' | 'iff'
export function gateLamp(op: GateOp, a: boolean, b: boolean): boolean {
  switch (op) {
    case 'and':
      return a && b
    case 'or':
      return a || b
    case 'xor':
      return a !== b
    case 'implies':
      return !a || b
    case 'iff':
      return a === b
  }
}

/**
 * The lever rows of the castle (cycle 30): variant v → the switches (up = true) of one row of a
 * truth table for `op`, and its lamp. The four rows TT, TF, FT, FF in truth-table order.
 */
export const LEVER_ROWS: [boolean, boolean][] = [
  [true, true],
  [true, false],
  [false, true],
  [false, false],
]
export function leverRow(v: number, op: GateOp = 'and'): { a: boolean; b: boolean; lamp: boolean } {
  const [a, b] = LEVER_ROWS[((v % 4) + 4) % 4]
  return { a, b, lamp: gateLamp(op, a, b) }
}

/**
 * Two overlapping round basins (the Venn fountain, cycle 30): centres (cx ∓ d, cy), radius r
 * (d < r). `lens` is the closed path of the shared water — the intersection A ∩ B, bounded by the
 * two circles between their crossing points (cx, cy ∓ h), h = √(r² − d²).
 */
export function vennLens(r: number, d: number, cx = 0, cy = 0): { a: [number, number]; b: [number, number]; h: number; lens: string } {
  const h = Math.sqrt(Math.max(0, r * r - d * d))
  const f = (n: number) => Number(n.toFixed(2))
  const top = `${f(cx)} ${f(cy - h)}`
  const bottom = `${f(cx)} ${f(cy + h)}`
  return {
    a: [f(cx - d), f(cy)],
    b: [f(cx + d), f(cy)],
    h: f(h),
    lens: `M ${top} A ${r} ${r} 0 0 1 ${bottom} A ${r} ${r} 0 0 1 ${top} Z`,
  }
}

/**
 * The matrix courtyard (cycle 30): `rows` × `cols` square tiles of side `cell` with `gap` between
 * them, centred on 0,0, and the two big brackets [ ] around them (one path each, `lip` px serifs).
 */
export function matrixTiles(rows: number, cols: number, cell: number, gap: number, lip = 4) {
  const W = cols * cell + (cols - 1) * gap
  const H = rows * cell + (rows - 1) * gap
  const x0 = -W / 2
  const y0 = -H / 2
  const tiles = Array.from({ length: rows * cols }, (_, k) => {
    const r = Math.floor(k / cols)
    const c = k % cols
    return { r, c, x: x0 + c * (cell + gap), y: y0 + r * (cell + gap), w: cell, h: cell }
  })
  const m = gap + 2
  const left = `M ${x0 - m + lip} ${y0 - m} H ${x0 - m} V ${y0 + H + m} H ${x0 - m + lip}`
  const right = `M ${x0 + W + m - lip} ${y0 - m} H ${x0 + W + m} V ${y0 + H + m} H ${x0 + W + m - lip}`
  return { tiles, brackets: `${left} ${right}`, width: W + 2 * m, height: H + 2 * m }
}
