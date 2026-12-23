/**
 * Question figures (cycle 10, docs/API.md "Figures"): a small JSON description of a drawing
 * (rectangle, triangle, circle, angles, cuboid, L-shape) turned into a render model — SVG paths
 * with CSS classes and text labels — that components/FigureView.vue draws. Pure and deterministic
 * so the geometry is unit-tested; no inline styles anywhere (CSP style-src 'self').
 *
 * Drawing space: px-like units, y grows DOWN. Shapes are drawn to scale inside a box of about
 * 220 × 150 units (extremely thin shapes get a minimum thickness so they stay readable at 390px);
 * the viewBox is then fitted around every path and label, so nothing is ever cut off.
 */
import type { Locale } from '@/api/types'
import { localizeDecimals } from '@/utils/math'

export type Highlight = 'area' | 'perimeter'
type Labels<K extends string> = Partial<Record<K, string>>

export interface RectFigure {
  type: 'rect'
  w: number
  h: number
  equal_sides?: boolean
  highlight?: Highlight | null
  labels?: Labels<'w' | 'h'>
  /** Since cycle 30: that side is a wall, not a fence (a thick hatched line); absent = none. */
  wall?: RectSide | null
}
export type RectSide = 'top' | 'bottom' | 'left' | 'right'
export type Vertex = 'A' | 'B' | 'C'
export interface TriangleFigure {
  type: 'triangle'
  points: [[number, number], [number, number], [number, number]]
  right_angle?: Vertex | null
  height?: boolean
  highlight?: Highlight | null
  labels?: Labels<'AB' | 'BC' | 'CA' | 'h'>
  /** Angle labels by vertex (cycle 13, trigonometry): `{"A": "θ"}`, `{"A": "35°", "C": "x"}`. */
  angles?: Labels<Vertex>
  /** Write the vertex letters A, B, C (and D at the end of the exterior ray) beside the corners (cycle 37). */
  names?: boolean
  /** Sides drawn with one tick mark each: `["BC", "CA"]` (cycle 37). */
  equal_sides?: ('AB' | 'BC' | 'CA')[]
  /** Exterior angle (cycle 37): side AB extended beyond `at` (always B) to D, the angle arc outside with `label`. */
  exterior?: { at: 'B'; label: string } | null
}
export interface CircleFigure {
  type: 'circle'
  r: number
  highlight?: Highlight | null
  labels?: Labels<'r' | 'd'>
}
export type AnglesKind = 'straight' | 'point' | 'triangle' | 'vertical'
export interface AnglesFigure {
  type: 'angles'
  kind: AnglesKind
  known: number[]
  unknown?: string
  position?: 'opposite' | 'adjacent'
}
export interface CuboidFigure {
  type: 'cuboid'
  l: number
  w: number
  h: number
  labels?: Labels<'l' | 'w' | 'h'>
}
export type LEdge = 'bottom' | 'right' | 'step_h' | 'step_v' | 'top' | 'left'
export const L_EDGES: LEdge[] = ['bottom', 'right', 'step_h', 'step_v', 'top', 'left']
export interface LShapeFigure {
  type: 'lshape'
  w: number
  h: number
  cut_w: number
  cut_h: number
  highlight?: Highlight | null
  labels?: Labels<LEdge>
}
export interface GraphPoint {
  x: number
  y: number
  label?: string
}
/** Coordinate grid with a curve (cycle 13, docs/API.md "Figures" → `graph`). */
export interface GraphFigure {
  type: 'graph'
  x_range: [number, number]
  y_range: [number, number]
  x_step: number
  y_step: number
  /** y = poly[0] + poly[1]·x + poly[2]·x² + poly[3]·x³ (2–4 coefficients); absent = no curve. */
  poly?: number[]
  points: GraphPoint[]
  /** Draw the tangent to `poly` at this x; absent = no tangent. */
  tangent_at?: number
  /** Outlines on the grid (cycle 26, `polygons`: a triangle for transformations), corners named. */
  shapes?: GraphShape[]
  /** Straight lines across the window (cycle 26: a mirror line x = k or y = k), drawn dashed. */
  lines?: GraphLine[]
  /** Circles on the grid (cycle 27, `circles`): centre and radius, clipped to the window. */
  circles?: GraphCircle[]
  /** Vector arrows on the grid (cycle 27, `vectors`): tail → tip, optional name (`u`, `AB`). */
  vectors?: GraphVector[]
  /**
   * Sampled curves (cycle 28, `curves`: world 14 growth and decay): a polyline through the points
   * in order (x increasing), drawn like `poly`, clipped to the window.
   */
  curves?: GraphCurve[]
  /**
   * Shaded regions (cycle 29, `areas`: world 15 area under a curve / between two curves): a closed
   * polygon each, filled translucently under the curves; `from`/`to` are its x-limits.
   */
  areas?: GraphArea[]
  /**
   * Borders of half-planes (cycle 49, `borders`: linear programming), from edge to edge of the
   * window: solid when the border belongs to the solutions, dashed when it does not. The shaded
   * area is then hatched too, so that it is read without its colour.
   */
  borders?: GraphBorder[]
}
export interface GraphBorder {
  from: [number, number]
  to: [number, number]
  dashed: boolean
}
export interface GraphCurve {
  points: [number, number][]
}
export interface GraphArea {
  from: number
  to: number
  points: [number, number][]
}
export interface GraphCircle {
  cx: number
  cy: number
  r: number
}
export interface GraphVector {
  from: [number, number]
  to: [number, number]
  label?: string
}
export interface GraphShape {
  points: [number, number][]
  /** Corner names (`A`, `B`, `C`), '' = none. */
  labels: string[]
}
export interface GraphLine {
  /** Vertical line x = k (exactly one of `x` / `y`). */
  x?: number
  /** Horizontal line y = k; with `slope`, the line y = slope·x + k (cycle 48: oblique asymptotes). */
  y?: number
  slope?: number
  /** Text written at its end (`"x = 2"`); absent = the client writes `x = k` / `y = k`. */
  label?: string
}
/** One bar / sector of a chart (cycle 24): its name (an emoji or a number), size, printed text. */
export interface ChartItem {
  label: string
  /** Bar value or sector angle (degrees). Always used to draw, never printed by itself. */
  value: number
  /** Text printed on the drawing for it (`"90°"`, `"25%"`, `"12"`); null = nothing printed. */
  shown: string | null
  /** Optional localized name from the API (a string, or a message per locale); absent = emoji only. */
  name?: Localized
}
/** A name as the API may send it: plain text or one text per locale. */
export type Localized = string | Partial<Record<string, string>>
/**
 * Bar chart or pictogram (cycle 24, docs/API.md "Figures" → `bar_chart`): vertical bars on a scale
 * from 0 to `max` in steps of `step`, the category under its bar, values never printed. With a
 * `glyph` it is a pictogram: one row per category, the glyph once per `glyph_value` (a remainder
 * is a part-glyph: its left part), and a key "⭐ = 2".
 */
export interface BarChartFigure {
  type: 'bar_chart'
  bars: ChartItem[]
  max: number
  step: number
  glyph: string | null
  glyph_value: number
}
/** Pie chart or spinner (cycle 24, `pie_chart`): sectors clockwise from 12 o'clock, each named. */
export interface PieChartFigure {
  type: 'pie_chart'
  sectors: ChartItem[]
  spinner: boolean
}
/** Frequency table (cycle 24, `table`): category | frequency, drawn as a real HTML table. */
export interface TableFigure {
  type: 'table'
  rows: { label: string; value: number; name?: Localized }[]
}
/**
 * Ruffini's table (cycle 46, world 17, `ruffini`): `root` = the number on the left, and three rows of
 * cells (coefficients, products, sums) as text; '' = still empty, '?' = the asked one. Drawn as a real
 * HTML table.
 */
export interface RuffiniFigure {
  type: 'ruffini'
  root: number
  rows: string[][]
}
/** Two to four small graphs to choose from (cycle 48, world 18, `graphs`), named A, B, C, D in order. */
export interface GraphsFigure {
  type: 'graphs'
  graphs: GraphFigure[]
}
export const GRAPH_NAMES = ['A', 'B', 'C', 'D'] as const
/**
 * Analogue clock (cycle 26, `clock`): a 12-hour face with the numbers 1–12, minute marks, and the
 * hour and minute hands at `hour`:`minute` (the hour hand moves on between the numbers).
 */
export interface ClockFigure {
  type: 'clock'
  /** 1–12 (0 and 13–23 are read on a 12-hour face). */
  hour: number
  /** 0–59. */
  minute: number
}
/** Euro coins and notes (cycle 26, `coins`): values in cents, largest first; never a total. */
export interface CoinsFigure {
  type: 'coins'
  items: number[]
}
/**
 * Venn diagram (cycle 30, world 16, docs/API.md "Figures" → `venn`): a rectangle (the universal set
 * `U`) with 2 or 3 overlapping circles named by `sets`. The API keys `regions` / `shaded` by the
 * names of the circles a region is inside, in `sets` order (`"A"` only A, `"AB"` both, `""`
 * outside); here they become the letters `a`, `b`, `c` (set 1, 2, 3) and `none`. The asked region
 * holds `"?"`; a shaded-region question has `shaded` and no counts. Never the answer.
 */
export interface VennFigure {
  type: 'venn'
  sets: string[]
  universe: string
  regions: Partial<Record<VennRegion, string>>
  shaded: VennRegion[]
}
export type VennRegion = 'a' | 'b' | 'c' | 'ab' | 'ac' | 'bc' | 'abc' | 'none'
/** Regions of a 2- and a 3-set diagram, in reading order (the description follows it). */
export const VENN_REGIONS: Record<2 | 3, VennRegion[]> = {
  2: ['a', 'ab', 'b', 'none'],
  3: ['a', 'b', 'c', 'ab', 'ac', 'bc', 'abc', 'none'],
}

export type Figure =
  | VennFigure
  | ClockFigure
  | CoinsFigure
  | RectFigure
  | TriangleFigure
  | CircleFigure
  | AnglesFigure
  | CuboidFigure
  | LShapeFigure
  | GraphFigure
  | BarChartFigure
  | PieChartFigure
  | TableFigure
  | RuffiniFigure
  | GraphsFigure
export const FIGURE_TYPES = ['rect', 'triangle', 'circle', 'angles', 'cuboid', 'lshape', 'graph', 'bar_chart', 'pie_chart', 'table', 'clock', 'coins', 'venn', 'ruffini', 'graphs'] as const

// ---------------------------------------------------------------- validation
const isObj = (v: unknown): v is Record<string, unknown> => !!v && typeof v === 'object' && !Array.isArray(v)
const pos = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v) && v > 0
const fin = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v)
const hl = (v: unknown): Highlight | null => (v === 'area' || v === 'perimeter' ? v : null)
function labelsOf<K extends string>(v: unknown, keys: readonly K[]): Labels<K> {
  const out: Labels<K> = {}
  if (!isObj(v)) return out
  for (const k of keys) {
    const s = v[k]
    if (typeof s === 'string' && s.trim()) out[k] = s.trim()
  }
  return out
}

/**
 * A figure from untrusted JSON: the known shape with only the documented fields, or null for
 * anything else (missing, unknown `type`, impossible numbers). Null = draw nothing, never an error.
 */
export function toFigure(raw: unknown): Figure | null {
  if (!isObj(raw)) return null
  switch (raw.type) {
    case 'rect':
      if (!pos(raw.w) || !pos(raw.h)) return null
      return {
        type: 'rect',
        w: raw.w,
        h: raw.h,
        equal_sides: raw.equal_sides === true,
        highlight: hl(raw.highlight),
        labels: labelsOf(raw.labels, ['w', 'h']),
        // the wall (cycle 30) only when there is one, so earlier figures keep their exact shape
        ...(raw.wall === 'top' || raw.wall === 'bottom' || raw.wall === 'left' || raw.wall === 'right' ? { wall: raw.wall } : {}),
      }
    case 'triangle': {
      const p = raw.points
      if (!Array.isArray(p) || p.length !== 3) return null
      if (!p.every((q) => Array.isArray(q) && q.length >= 2 && fin(q[0]) && fin(q[1]))) return null
      const pts = p.map((q) => [q[0], q[1]] as [number, number]) as TriangleFigure['points']
      // non-degenerate (twice the signed area)
      const area2 = (pts[1][0] - pts[0][0]) * (pts[2][1] - pts[0][1]) - (pts[2][0] - pts[0][0]) * (pts[1][1] - pts[0][1])
      if (Math.abs(area2) < 1e-9) return null
      const ra = raw.right_angle
      const ext = raw.exterior as { at?: unknown; label?: unknown } | null | undefined
      return {
        type: 'triangle',
        points: pts,
        right_angle: ra === 'A' || ra === 'B' || ra === 'C' ? ra : null,
        height: raw.height === true,
        highlight: hl(raw.highlight),
        labels: labelsOf(raw.labels, ['AB', 'BC', 'CA', 'h']),
        angles: labelsOf(raw.angles, ['A', 'B', 'C']),
        // cycle 37 extras, only when present so earlier figures keep their exact shape
        ...(raw.names === true ? { names: true } : {}),
        ...(Array.isArray(raw.equal_sides) && raw.equal_sides.some((s: unknown) => s === 'AB' || s === 'BC' || s === 'CA')
          ? { equal_sides: raw.equal_sides.filter((s: unknown) => s === 'AB' || s === 'BC' || s === 'CA') }
          : {}),
        ...(ext && ext.at === 'B' && typeof ext.label === 'string' && ext.label.trim() ? { exterior: { at: 'B' as const, label: ext.label } } : {}),
      }
    }
    case 'circle':
      if (!pos(raw.r)) return null
      return { type: 'circle', r: raw.r, highlight: hl(raw.highlight), labels: labelsOf(raw.labels, ['r', 'd']) }
    case 'angles': {
      const kind = raw.kind
      if (kind !== 'straight' && kind !== 'point' && kind !== 'triangle' && kind !== 'vertical') return null
      if (!Array.isArray(raw.known) || !raw.known.length || !raw.known.every(pos)) return null
      const known = raw.known as number[]
      const total = kind === 'point' ? 360 : 180
      if (kind === 'vertical') {
        if (known[0] >= 180) return null
      } else {
        if (kind === 'triangle' && known.length !== 2) return null
        if (known.reduce((a, b) => a + b, 0) >= total) return null
      }
      const unknown = typeof raw.unknown === 'string' && raw.unknown.trim() ? raw.unknown.trim() : 'x'
      const f: AnglesFigure = { type: 'angles', kind, known: [...known], unknown }
      if (kind === 'vertical') f.position = raw.position === 'adjacent' ? 'adjacent' : 'opposite'
      return f
    }
    case 'cuboid':
      if (!pos(raw.l) || !pos(raw.w) || !pos(raw.h)) return null
      return { type: 'cuboid', l: raw.l, w: raw.w, h: raw.h, labels: labelsOf(raw.labels, ['l', 'w', 'h']) }
    case 'lshape':
      if (![raw.w, raw.h, raw.cut_w, raw.cut_h].every(pos)) return null
      if ((raw.cut_w as number) >= (raw.w as number) || (raw.cut_h as number) >= (raw.h as number)) return null
      return {
        type: 'lshape',
        w: raw.w as number,
        h: raw.h as number,
        cut_w: raw.cut_w as number,
        cut_h: raw.cut_h as number,
        highlight: hl(raw.highlight),
        labels: labelsOf(raw.labels, L_EDGES),
      }
    case 'clock':
      return toClock(raw)
    case 'coins': {
      const it = raw.items
      if (!Array.isArray(it) || it.length < 1 || it.length > MAX_COINS || !it.every((v) => EURO_VALUES.includes(v as number))) return null
      return { type: 'coins', items: [...(it as number[])] }
    }
    case 'graph':
      return toGraph(raw)
    case 'bar_chart':
      return toBarChart(raw)
    case 'pie_chart':
      return toPieChart(raw)
    case 'table':
      return toTable(raw)
    case 'venn':
      return toVenn(raw)
    case 'ruffini':
      return toRuffini(raw)
    case 'graphs': {
      const list = Array.isArray(raw.graphs) ? raw.graphs.map((g) => (isObj(g) && g.type === 'graph' ? toGraph(g) : null)) : []
      // one broken graph would move the letters of the others: draw all or nothing
      return list.length >= 2 && list.length <= 4 && list.every((g) => !!g) ? { type: 'graphs', graphs: list as GraphFigure[] } : null
    }
    default:
      return null
  }
}

// ---- Venn diagram (cycle 30)
/**
 * A region key of the API (`"A"`, `"AB"`, `"ABC"`, `""` = outside; names of the circles the region
 * is inside, in `sets` order — any order and the letters a/b/c are accepted too) → our key, or null.
 */
export function vennRegionKey(k: string, sets: string[]): VennRegion | null {
  const t = k.trim()
  if (t === '' || /^(none|out|outside|neither)$/i.test(t)) return 'none'
  const idx = new Set<number>()
  let rest = t
  while (rest) {
    // set names (one letter each in the API; longer names matched whole)
    const i = sets.findIndex((n) => rest.startsWith(n))
    const j = i >= 0 ? i : 'abc'.indexOf(rest[0].toLowerCase()) < sets.length ? 'abc'.indexOf(rest[0].toLowerCase()) : -1
    if (j < 0 || idx.has(j)) return null
    idx.add(j)
    rest = rest.slice(i >= 0 ? sets[i].length : 1)
  }
  return [...idx].sort().map((i) => 'abc'[i]).join('') as VennRegion
}
function toVenn(raw: Record<string, unknown>): VennFigure | null {
  const sets = raw.sets
  if (!Array.isArray(sets) || (sets.length !== 2 && sets.length !== 3)) return null
  if (!sets.every((x) => typeof x === 'string' && x.trim() && x.trim().length <= 16)) return null
  const names = (sets as string[]).map((x) => x.trim())
  if (new Set(names).size !== names.length) return null
  const regions: VennFigure['regions'] = {}
  if (isObj(raw.regions)) {
    for (const [k, v] of Object.entries(raw.regions)) {
      const key = vennRegionKey(k, names)
      const text = typeof v === 'number' && Number.isFinite(v) ? String(v) : typeof v === 'string' ? v.trim() : ''
      if (key && text && text.length <= 24) regions[key] = text
    }
  }
  const shaded: VennRegion[] = []
  if (Array.isArray(raw.shaded)) {
    for (const k of raw.shaded) {
      const key = typeof k === 'string' ? vennRegionKey(k, names) : null
      if (key && !shaded.includes(key)) shaded.push(key)
    }
  }
  const order = VENN_REGIONS[names.length as 2 | 3]
  shaded.sort((a, b) => order.indexOf(a) - order.indexOf(b))
  const u = typeof raw.universe === 'string' && raw.universe.trim() ? raw.universe.trim().slice(0, 8) : 'U'
  return { type: 'venn', sets: names, universe: u, regions, shaded }
}

// ---- clock (cycle 26)
const whole = (v: unknown): number | null => (typeof v === 'number' && Number.isInteger(v) ? v : null)
function toClock(raw: Record<string, unknown>): ClockFigure | null {
  const h = whole(raw.hour ?? raw.hours ?? raw.h)
  const m = whole(raw.minute ?? raw.minutes ?? raw.m ?? 0)
  if (h == null || m == null || h < 0 || h > 23 || m < 0 || m > 59) return null
  return { type: 'clock', hour: h % 12 === 0 ? 12 : h % 12, minute: m }
}

// ---- coins (cycle 26)
/** Euro coins (1 c … 2 €) and notes (5 € … 50 €) in cents. */
export const EURO_COINS = [1, 2, 5, 10, 20, 50, 100, 200] as const
export const EURO_NOTES = [500, 1000, 2000, 5000] as const
const EURO_VALUES: readonly number[] = [...EURO_COINS, ...EURO_NOTES]
const MAX_COINS = 12
/** Printed value: `50 c`, `2 €`, `10 €`. */
export const euroText = (cents: number) => (cents < 100 ? `${cents} c` : `${cents / 100} €`)

// ---- statistics figures (cycle 24)
const label = (v: unknown): string | null =>
  typeof v === 'number' && Number.isFinite(v) ? String(v) : typeof v === 'string' && v.trim() ? v.trim() : null
/** Most categories / sectors drawn (the API sends 2–6 categories, 2–8 sectors). */
export const MAX_ITEMS = 12
/** `categories` + `values` (same length, values ≥ 0) → items; null when broken. */
function categoryValues(raw: Record<string, unknown>): { label: string; value: number; name?: Localized }[] | null {
  const c = raw.categories
  const v = raw.values
  if (!Array.isArray(c) || !Array.isArray(v) || c.length !== v.length || c.length < 1 || c.length > MAX_ITEMS) return null
  const names = Array.isArray(raw.names) ? raw.names : Array.isArray(raw.category_names) ? raw.category_names : []
  const out: { label: string; value: number; name?: Localized }[] = []
  for (let i = 0; i < c.length; i++) {
    const l = label(c[i])
    const n = v[i]
    if (!l || !fin(n) || n < 0) return null
    const name = toLocalized(names[i])
    out.push(name ? { label: l, value: n, name } : { label: l, value: n })
  }
  return out
}
/** A name given as text or as `{en, es, …}`; anything else = no name. */
function toLocalized(v: unknown): Localized | null {
  if (typeof v === 'string') return v.trim() ? v.trim() : null
  if (!isObj(v)) return null
  const out: Record<string, string> = {}
  for (const [k, x] of Object.entries(v)) if (typeof x === 'string' && x.trim()) out[k] = x.trim()
  return Object.keys(out).length ? out : null
}
/** The name in `locale` (else English, else any), null = none. Short names only are drawn. */
export function nameOf(it: { name?: Localized }, locale: Locale): string | null {
  const n = it.name
  if (!n) return null
  if (typeof n === 'string') return n
  return n[locale] ?? n.en ?? Object.values(n)[0] ?? null
}
/** "🍎 apple": the emoji and its name for descriptions and data tables. */
export const itemText = (it: ChartItem, locale: Locale): string => {
  const n = nameOf(it, locale)
  return n ? `${it.label} ${n}` : it.label
}
/** A "nice" step for a scale up to `max` (1, 2, 5 × 10ⁿ, about 5–8 ticks). */
export function niceStep(max: number): number {
  if (!(max > 0)) return 1
  const raw = max / 8
  const p = 10 ** Math.floor(Math.log10(raw))
  for (const m of [1, 2, 5, 10]) if (m * p >= raw) return m * p
  return 10 * p
}
function toBarChart(raw: Record<string, unknown>): BarChartFigure | null {
  const items = categoryValues(raw)
  if (!items) return null
  const top = Math.max(...items.map((b) => b.value))
  const glyph = label(raw.glyph)
  const glyph_value = pos(raw.glyph_value) ? raw.glyph_value : 1
  if (glyph && top / glyph_value > 24) return null
  let s = pos(raw.axis_step) ? raw.axis_step : niceStep(pos(raw.axis_max) ? raw.axis_max : top)
  let m = pos(raw.axis_max) ? raw.axis_max : Math.max(s, Math.ceil(top / s) * s)
  // never a bar past the end of the scale; at most MAX_TICKS steps
  if (m < top) m = Math.ceil(top / s) * s
  while (m / s > MAX_TICKS) s *= 2
  // the scale always ends on a tick: axis_max is a multiple of the step (also after doubling it)
  m = Math.round(Math.ceil(m / s - 1e-9) * s * 1e6) / 1e6
  return { type: 'bar_chart', bars: items.map((b) => ({ ...b, shown: null })), max: m, step: s, glyph, glyph_value }
}
function toPieChart(raw: Record<string, unknown>): PieChartFigure | null {
  const v = raw.sectors
  if (!Array.isArray(v) || v.length < 1 || v.length > MAX_ITEMS) return null
  const sectors: ChartItem[] = []
  for (const it of v) {
    if (!isObj(it)) return null
    const l = label(it.label)
    if (!l || !pos(it.angle)) return null
    const name = toLocalized(it.name)
    sectors.push(name ? { label: l, value: it.angle, shown: label(it.text), name } : { label: l, value: it.angle, shown: label(it.text) })
  }
  return { type: 'pie_chart', sectors, spinner: raw.spinner === true }
}
function toRuffini(raw: Record<string, unknown>): RuffiniFigure | null {
  const rows = raw.rows
  const ok = (r: unknown) => Array.isArray(r) && r.length >= 2 && r.length <= 6 && r.every((c) => typeof c === 'string')
  if (!Number.isInteger(raw.root) || !Array.isArray(rows) || rows.length !== 3 || !rows.every(ok)) return null
  const cells = rows as string[][]
  return cells.every((r) => r.length === cells[0].length) ? { type: 'ruffini', root: raw.root as number, rows: cells.map((r) => [...r]) } : null
}
function toTable(raw: Record<string, unknown>): TableFigure | null {
  const rows = categoryValues(raw)
  return rows ? { type: 'table', rows } : null
}

/** Most ticks per axis (a finer `step` is coarsened to a multiple so labels stay readable). */
export const MAX_TICKS = 16
const range = (v: unknown): [number, number] | null =>
  Array.isArray(v) && v.length >= 2 && fin(v[0]) && fin(v[1]) && v[0] < v[1] ? [v[0], v[1]] : null

/** Most points of one sampled curve (docs/API.md says at most 81; a little room). */
export const MAX_CURVE_POINTS = 201
/** Most points of one shaded region (docs/API.md says at most 100; a little room). */
export const MAX_AREA_POINTS = 241
function toGraph(raw: Record<string, unknown>): GraphFigure | null {
  const xr = range(raw.x_range)
  const yr = range(raw.y_range)
  if (!xr || !yr) return null
  // a step that would give too many ticks is replaced by a whole multiple of itself
  const step = (v: unknown, r: [number, number]) => {
    let s = pos(v) ? v : 1
    while ((r[1] - r[0]) / s > MAX_TICKS) s *= 2
    return s
  }
  const f: GraphFigure = { type: 'graph', x_range: xr, y_range: yr, x_step: step(raw.x_step, xr), y_step: step(raw.y_step, yr), points: [] }
  if (Array.isArray(raw.poly) && raw.poly.length >= 2 && raw.poly.length <= 4 && raw.poly.every(fin)) f.poly = [...(raw.poly as number[])]
  if (Array.isArray(raw.points)) {
    for (const p of raw.points) {
      if (!isObj(p) || !fin(p.x) || !fin(p.y)) continue
      // only dots inside the window (a hair of tolerance for rounding)
      if (p.x < xr[0] - 1e-9 || p.x > xr[1] + 1e-9 || p.y < yr[0] - 1e-9 || p.y > yr[1] + 1e-9) continue
      const q: GraphPoint = { x: p.x, y: p.y }
      if (typeof p.label === 'string' && p.label.trim()) q.label = p.label.trim()
      f.points.push(q)
    }
  }
  if (f.poly && fin(raw.tangent_at) && raw.tangent_at >= xr[0] && raw.tangent_at <= xr[1]) f.tangent_at = raw.tangent_at
  const inX = (x: number) => x >= xr[0] - 1e-9 && x <= xr[1] + 1e-9
  const inY = (y: number) => y >= yr[0] - 1e-9 && y <= yr[1] + 1e-9
  // cycle 26 (transformations): triangles with named corners and mirror lines x = k / y = k
  if (Array.isArray(raw.polygons)) {
    for (const pg of raw.polygons.slice(0, 4)) {
      const pts = isObj(pg) ? pg.points : null
      if (!Array.isArray(pts) || pts.length < 2 || pts.length > 8) continue
      if (!pts.every((q) => isObj(q) && fin(q.x) && fin(q.y) && inX(q.x) && inY(q.y))) continue
      ;(f.shapes ??= []).push({
        points: pts.map((q) => [q.x, q.y] as [number, number]),
        labels: pts.map((q) => (typeof q.label === 'string' ? q.label.trim() : '')),
      })
    }
  }
  if (Array.isArray(raw.lines)) {
    for (const ln of raw.lines.slice(0, 4)) {
      if (!isObj(ln) || !fin(ln.at)) continue
      const l: GraphLine = {}
      if (ln.kind === 'vertical' && inX(ln.at)) l.x = ln.at
      else if (ln.kind === 'horizontal' && inY(ln.at)) l.y = ln.at
      else if (ln.kind === 'oblique' && fin(ln.slope)) {
        l.y = ln.at
        l.slope = ln.slope
      }
      else continue
      if (typeof ln.label === 'string' && ln.label.trim()) l.label = ln.label.trim()
      ;(f.lines ??= []).push(l)
    }
  }
  // cycle 27 (coordinates & vectors): circles (clipped to the window when drawn) and vector arrows
  // (kept only when both ends are inside the window, so an arrowhead is never cut off)
  const ptOf = (v: unknown): [number, number] | null =>
    isObj(v) && fin(v.x) && fin(v.y) ? [v.x, v.y] : Array.isArray(v) && v.length === 2 && fin(v[0]) && fin(v[1]) ? [v[0], v[1]] : null
  const name = (v: unknown) => (typeof v === 'string' && v.trim() ? v.trim() : undefined)
  if (Array.isArray(raw.circles)) {
    for (const c of raw.circles.slice(0, 4)) {
      if (!isObj(c)) continue
      const ctr = fin(c.cx) && fin(c.cy) ? [c.cx, c.cy] : ptOf(c.center ?? c.centre)
      if (!ctr || !pos(c.r)) continue
      const [cx, cy] = ctr as [number, number]
      // clipped to the window when drawn; one wholly outside it is dropped
      if (cx + c.r < xr[0] || cx - c.r > xr[1] || cy + c.r < yr[0] || cy - c.r > yr[1]) continue
      ;(f.circles ??= []).push({ cx, cy, r: c.r })
    }
  }
  if (Array.isArray(raw.vectors)) {
    for (const vv of raw.vectors.slice(0, 6)) {
      if (!isObj(vv)) continue
      const a = ptOf(vv.from) ?? (fin(vv.x1) && fin(vv.y1) ? ([vv.x1, vv.y1] as [number, number]) : null)
      const b = ptOf(vv.to) ?? (fin(vv.x2) && fin(vv.y2) ? ([vv.x2, vv.y2] as [number, number]) : null)
      if (!a || !b || (a[0] === b[0] && a[1] === b[1])) continue
      if (!inX(a[0]) || !inY(a[1]) || !inX(b[0]) || !inY(b[1])) continue
      const g: GraphVector = { from: a, to: b }
      const l = name(vv.label)
      if (l) g.label = l
      ;(f.vectors ??= []).push(g)
    }
  }
  // cycle 28 (world 14): sampled curves, `[[x, y], …]` with x increasing (a point that breaks the
  // order or is not a number drops the whole curve: never draw a wrong shape)
  if (Array.isArray(raw.curves)) {
    for (const c of raw.curves.slice(0, 4)) {
      const pts = isObj(c) ? c.points : null
      if (!Array.isArray(pts) || pts.length < 2 || pts.length > MAX_CURVE_POINTS) continue
      const q = pts.map(ptOf)
      if (q.some((p) => !p)) continue
      const ok = (q as [number, number][]).every((p, i, a) => i === 0 || p[0] > a[i - 1][0])
      if (!ok) continue
      ;(f.curves ??= []).push({ points: q as [number, number][] })
    }
  }
  // cycle 29 (world 15): shaded regions, a polygon each with its x-limits `from` < `to` (a broken
  // entry is dropped, never drawn half: the region is what the question is about)
  if (Array.isArray(raw.areas)) {
    for (const a of raw.areas.slice(0, 4)) {
      if (!isObj(a) || !fin(a.from) || !fin(a.to) || a.from >= a.to) continue
      const pts = a.points
      if (!Array.isArray(pts) || pts.length < 3 || pts.length > MAX_AREA_POINTS) continue
      const q = pts.map(ptOf)
      if (q.some((p) => !p)) continue
      ;(f.areas ??= []).push({ from: a.from, to: a.to, points: q as [number, number][] })
    }
  }
  // cycle 49 (linear programming): borders of half-planes
  if (Array.isArray(raw.borders)) {
    for (const b of raw.borders.slice(0, 6)) {
      const from = isObj(b) ? ptOf(b.from) : null
      const to = isObj(b) ? ptOf(b.to) : null
      if (!isObj(b) || !from || !to || (from[0] === to[0] && from[1] === to[1])) continue
      ;(f.borders ??= []).push({ from, to, dashed: b.dashed === true })
    }
  }
  return f
}

/** The first and the last whole points of a border inside the window (cycle 49): what a player reads on it. */
export function borderPoints(b: GraphBorder, xr: [number, number], yr: [number, number]): [number, number][] {
  const [dx, dy] = [b.to[0] - b.from[0], b.to[1] - b.from[1]]
  const len = Math.hypot(dx, dy)
  const on: [number, number][] = []
  for (let x = Math.ceil(xr[0]); x <= xr[1]; x++)
    for (let y = Math.ceil(yr[0]); y <= yr[1]; y++) if (Math.abs(dx * (y - b.from[1]) - dy * (x - b.from[0])) / len < 1e-3) on.push([x, y])
  return on.length > 1 ? [on[0], on[on.length - 1]] : [b.from, b.to]
}

/** Do the points lie on one straight line (a sampled line, cycle 29)? */
export function isStraight(pts: [number, number][]): boolean {
  if (pts.length < 2) return false
  const [x0, y0] = pts[0]
  const [x1, y1] = pts[pts.length - 1]
  const len = Math.hypot(x1 - x0, y1 - y0)
  if (len === 0) return false
  return pts.every(([x, y]) => Math.abs((x1 - x0) * (y - y0) - (y1 - y0) * (x - x0)) / len < 0.02)
}

/** A curve with one turning point inside the window (cycle 48: a branch beside an oblique asymptote). */
export function curveTurn(pts: [number, number][], yr: [number, number]): 'min' | 'max' | null {
  const ys = pts.map((p) => p[1]).filter((y) => y >= yr[0] && y <= yr[1])
  const signs = ys.slice(1).map((y, i) => Math.sign(y - ys[i])).filter((v) => v !== 0)
  const turns = signs.filter((v, i) => i > 0 && v !== signs[i - 1])
  return turns.length === 1 ? (turns[0] > 0 ? 'min' : 'max') : null
}

/** y = poly(x), ascending coefficients. */
export function polyAt(poly: number[], x: number): number {
  let y = 0
  for (let i = poly.length - 1; i >= 0; i--) y = y * x + poly[i]
  return y
}
/** Coefficients of the derivative (ascending). */
export function polyDerivative(poly: number[]): number[] {
  return poly.slice(1).map((c, i) => c * (i + 1))
}
/** Tangent line to `poly` at x = a as [intercept, slope]. */
export function tangentLine(poly: number[], a: number): [number, number] {
  const m = polyAt(polyDerivative(poly), a)
  return [polyAt(poly, a) - m * a, m]
}

// ---------------------------------------------------------------- render model
export type Pt = [number, number]
export interface FigPath {
  d: string
  /** CSS classes (see FigureView.vue): fill, line, bold, dash, mark, arc, arc-x, dot, face-*. */
  cls: string
}
export interface FigLabel {
  x: number
  y: number
  text: string
  anchor: 'start' | 'middle' | 'end'
  /** `lbl` (a given length / angle) or `lbl lbl-x` (the unknown). */
  cls: string
}
export interface FigModel {
  type: Figure['type']
  viewBox: string
  width: number
  height: number
  paths: FigPath[]
  labels: FigLabel[]
  /** Main outline in drawing space (tests check proportions on it). */
  outline: Pt[]
  /** Graphs: data → drawing space mapping (X = x0 + kx·x, Y = y0 − ky·y; tests invert paths). */
  frame?: { x0: number; y0: number; kx: number; ky: number }
  /** Bar charts: drawn length per unit of value (tests measure the bars with it). */
  unit?: number
  /** Tables (cycle 24): category | frequency rows as text, drawn as an HTML table instead of SVG. */
  table?: { rows: string[][]; names?: (string | null)[] }
  /** Ruffini's table (cycle 46): the number on the left and the three rows, drawn as an HTML table. */
  ruffini?: { root: string; rows: string[][] }
  /** Several small graphs (cycle 48): each one is drawn by its own FigureView, under its letter. */
  graphs?: { name: string; figure: GraphFigure }[]
  /** Bar charts / pictograms (cycle 24): the data as drawn, for a visually hidden table (screen readers). */
  data?: { glyph: string | null; rows: { label: string; name: string | null; value: string; count: string | null }[] }
  /**
   * Venn diagrams (cycle 30): the universal box (x, y, w, h), the circles, the outlines drawn last,
   * and each shaded region as the circles it is inside of and outside of.
   */
  venn?: {
    box: [number, number, number, number]
    circles: { cx: number; cy: number; r: number }[]
    outlines: string[]
    shaded: { key: VennRegion; inside: number[]; outside: number[] }[]
  }
  /** Pictograms (cycle 24): the glyph, its font size and pitch, and where each copy goes (`frac` < 1 = its left part). */
  glyph?: { text: string; size: number; pitch: number; items: { x: number; y: number; frac: number }[] }
}

/** Label font size (units) and an upper bound of one character's width at that size. */
export const FONT = 14
/** Small caption under a chart emoji (its localized name; CSS .lbl-cap). */
const CAP_FONT = 12
const CHAR_W = 8.6
const GAP = 7
/** Drawing box for shapes and the smallest drawn side. */
const BOX_W = 220
const BOX_H = 150
const MIN_SIDE = 36

const f1 = (n: number) => String(Math.round(n * 10) / 10)
const poly = (pts: Pt[], close = true) => `M ${pts.map((p) => `${f1(p[0])} ${f1(p[1])}`).join(' L ')}${close ? ' Z' : ''}`
const line = (a: Pt, b: Pt) => poly([a, b], false)
const add = (a: Pt, b: Pt): Pt => [a[0] + b[0], a[1] + b[1]]
const sub = (a: Pt, b: Pt): Pt => [a[0] - b[0], a[1] - b[1]]
const mul = (a: Pt, k: number): Pt => [a[0] * k, a[1] * k]
const len = (a: Pt) => Math.hypot(a[0], a[1])
const unit = (a: Pt): Pt => {
  const l = len(a) || 1
  return [a[0] / l, a[1] / l]
}
const mid = (a: Pt, b: Pt): Pt => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]
/** Width of a label's text at FONT size (an emoji counts about one em, cycle 24). */
export const textWidth = (s: string) => {
  let w = 0
  for (const ch of s.replace(/[\uFE0F\u200D]/g, '')) w += /\p{Extended_Pictographic}/u.test(ch) ? FONT * 1.15 : CHAR_W
  return w
}
/** Chart category / sector names are drawn bigger (CSS .lbl-cat 19px, .lbl-sec 18px): their boxes scale with them. */
const labelScale = (l: FigLabel) => (l.cls.includes('lbl-coin') ? 12 / FONT : l.cls.includes('lbl-note') ? 16 / FONT : l.cls.includes('lbl-cat') ? 19 / FONT : l.cls.includes('lbl-sec') ? 18 / FONT : l.cls.includes('lbl-cap') ? CAP_FONT / FONT : 1)

const isX = (s: string) => /^[a-zA-Z]$/.test(s.trim())
/** The unknown of an angle mark: a letter or "?" (cycle 37). */
const isUnknown = (s: string) => isX(s) || s.trim() === '?'
function lbl(at: Pt, text: string, anchor: FigLabel['anchor'] = 'middle', unknown = isX(text)): FigLabel {
  return { x: Math.round(at[0] * 10) / 10, y: Math.round(at[1] * 10) / 10, text, anchor, cls: unknown ? 'lbl lbl-x' : 'lbl' }
}

/**
 * A label just outside an edge: from the edge midpoint along the outward normal `n`, pushed so
 * the whole text box (not just its centre) clears the edge.
 */
function edgeLabel(a: Pt, b: Pt, n: Pt, text: string, extra = 0): FigLabel {
  const m = mid(a, b)
  const u = unit(n)
  const w = textWidth(text)
  // distance from the edge to the label centre: the gap plus the text box's half-extent along n
  const off = GAP + extra + Math.abs(u[0]) * (w / 2) + Math.abs(u[1]) * (FONT / 2)
  return lbl(add(m, mul(u, off)), text)
}

/** Small right-angle square at `p` between unit directions u and v. */
function rightMark(p: Pt, u: Pt, v: Pt, s = 11): FigPath {
  const a = add(p, mul(unit(u), s))
  const c = add(p, mul(unit(v), s))
  const b = add(a, mul(unit(v), s))
  return { d: poly([a, b, c], false), cls: 'mark' }
}

/** Equal-side tick across the midpoint of a→b. */
function tick(a: Pt, b: Pt, s = 6): FigPath {
  const m = mid(a, b)
  const d = unit(sub(b, a))
  const n: Pt = [-d[1], d[0]]
  return { d: line(add(m, mul(n, s)), add(m, mul(n, -s))), cls: 'mark' }
}

function fit(w: number, h: number, boxW = BOX_W, boxH = BOX_H): number {
  return Math.min(boxW / w, boxH / h)
}
const atLeast = (v: number) => Math.max(MIN_SIDE, v)

function shapeClasses(highlight: Highlight | null | undefined): { fill: string; line: string } {
  return {
    fill: highlight === 'area' ? 'fill area' : 'fill',
    line: highlight === 'perimeter' ? 'line bold' : 'line',
  }
}

function finish(type: Figure['type'], paths: FigPath[], labels: FigLabel[], outline: Pt[], extra: Pt[] = [], skipPaths = false): FigModel {
  let x0 = Infinity
  let y0 = Infinity
  let x1 = -Infinity
  let y1 = -Infinity
  const take = (x: number, y: number) => {
    x0 = Math.min(x0, x)
    y0 = Math.min(y0, y)
    x1 = Math.max(x1, x)
    y1 = Math.max(y1, y)
  }
  for (const p of [...outline, ...extra]) take(p[0], p[1])
  for (const p of skipPaths ? [] : paths) {
    const nums = p.d.match(/-?\d+(?:\.\d+)?/g)?.map(Number) ?? []
    // only M/L paths carry plain point lists; arcs add their end points (radius flags are small)
    if (!/[AC]/.test(p.d)) for (let i = 0; i + 1 < nums.length; i += 2) take(nums[i], nums[i + 1])
  }
  for (const l of labels) {
    const k = labelScale(l)
    const w = textWidth(l.text) * k
    const left = l.anchor === 'start' ? l.x : l.anchor === 'end' ? l.x - w : l.x - w / 2
    take(left, l.y - (FONT * k) / 2 - 2)
    take(left + w, l.y + (FONT * k) / 2 + 2)
  }
  const pad = 4
  const vx = Math.floor(x0 - pad)
  const vy = Math.floor(y0 - pad)
  const width = Math.ceil(x1 + pad) - vx
  const height = Math.ceil(y1 + pad) - vy
  return { type, viewBox: `${vx} ${vy} ${width} ${height}`, width, height, paths, labels, outline }
}

// ---- rect
function rectModel(f: RectFigure): FigModel {
  const k = fit(f.w, f.h)
  const W = atLeast(f.w * k)
  const H = atLeast(f.h * k)
  const A: Pt = [0, H]
  const B: Pt = [W, H]
  const C: Pt = [W, 0]
  const D: Pt = [0, 0]
  const pts = [A, B, C, D]
  const c = shapeClasses(f.highlight)
  const paths: FigPath[] = [
    { d: poly(pts), cls: c.fill },
    { d: poly(pts), cls: c.line },
  ]
  if (f.equal_sides) paths.push(tick(A, B), tick(B, C), tick(C, D), tick(D, A))
  const extraPts: Pt[] = []
  if (f.wall) {
    // the wall (cycle 30): a thick line on that side and short hatch strokes behind it (outside)
    const [p, q, out]: [Pt, Pt, Pt] =
      f.wall === 'top' ? [D, C, [0, -1]] : f.wall === 'bottom' ? [A, B, [0, 1]] : f.wall === 'left' ? [D, A, [-1, 0]] : [C, B, [1, 0]]
    paths.push({ d: line(p, q), cls: 'wall' })
    const L = len(sub(q, p))
    const u = unit(sub(q, p))
    const hatch: string[] = []
    for (let s = 4; s <= L - 2; s += 10) {
      const a = add(p, mul(u, s))
      const b = add(add(a, mul(out, 9)), mul(u, -6))
      hatch.push(line(a, b))
      extraPts.push(b)
    }
    paths.push({ d: hatch.join(' '), cls: 'wall-hatch' })
  }
  const labels: FigLabel[] = []
  // equal-side ticks stick out 6 units: keep the labels clear of them
  const extra = f.equal_sides ? 5 : 0
  if (f.labels?.w) labels.push(edgeLabel(A, B, [0, 1], f.labels.w, extra + (f.wall === 'bottom' ? 10 : 0)))
  // a label on the wall side would sit on the hatching: pushed out past it
  if (f.labels?.h) labels.push(edgeLabel(D, A, [-1, 0], f.labels.h, extra + (f.wall === 'left' ? 10 : 0)))
  return finish('rect', paths, labels, pts, extraPts)
}

// ---- triangle
function triangleModel(f: TriangleFigure): FigModel {
  // the exterior ray (cycle 37): AB extended beyond B by half its length, to D
  const dData: [number, number] | null = f.exterior
    ? [f.points[1][0] + (f.points[1][0] - f.points[0][0]) / 2, f.points[1][1] + (f.points[1][1] - f.points[0][1]) / 2]
    : null
  const all = dData ? [...f.points, dData] : f.points
  const xs = all.map((p) => p[0])
  const ys = all.map((p) => p[1])
  const minX = Math.min(...xs)
  const maxY = Math.max(...ys)
  const k = fit(Math.max(...xs) - minX || 1, maxY - Math.min(...ys) || 1)
  // y axis up in the data → down on screen
  const P = f.points.map((p) => [(p[0] - minX) * k, (maxY - p[1]) * k] as Pt)
  const [A, B, C] = P
  const D: Pt | null = dData ? [(dData[0] - minX) * k, (maxY - dData[1]) * k] : null
  const centroid: Pt = [(A[0] + B[0] + C[0]) / 3, (A[1] + B[1] + C[1]) / 3]
  const c = shapeClasses(f.highlight)
  const paths: FigPath[] = [
    { d: poly(P), cls: c.fill },
    { d: poly(P), cls: c.line },
  ]
  const at: Record<Vertex, [Pt, Pt, Pt]> = { A: [A, B, C], B: [B, C, A], C: [C, A, B] }
  if (f.right_angle) {
    const [p, q, r] = at[f.right_angle]
    paths.push(rightMark(p, sub(q, p), sub(r, p)))
  }
  const labels: FigLabel[] = []
  const outward = (a: Pt, b: Pt): Pt => {
    const d = unit(sub(b, a))
    let n: Pt = [-d[1], d[0]]
    if ((mid(a, b)[0] - centroid[0]) * n[0] + (mid(a, b)[1] - centroid[1]) * n[1] < 0) n = mul(n, -1)
    return n
  }
  const sides: ['AB' | 'BC' | 'CA', Pt, Pt][] = [
    ['AB', A, B],
    ['BC', B, C],
    ['CA', C, A],
  ]
  for (const [key, a, b] of sides) {
    const t = f.labels?.[key]
    if (t) labels.push(edgeLabel(a, b, outward(a, b), t))
  }
  if (f.height) {
    const foot: Pt = [C[0], A[1]]
    paths.push({ d: line(C, foot), cls: 'line dash' })
    // defensive: a foot beyond the base (obtuse at A or B) gets the base extended, dotted
    const lo = Math.min(A[0], B[0])
    const hi = Math.max(A[0], B[0])
    if (foot[0] < lo - 0.5) paths.push({ d: line(foot, [lo, A[1]]), cls: 'line dash thin' })
    if (foot[0] > hi + 0.5) paths.push({ d: line([hi, A[1]], foot), cls: 'line dash thin' })
    // the foot's square opens towards the larger part of the base
    const toward: Pt = foot[0] - Math.min(A[0], B[0]) > Math.max(A[0], B[0]) - foot[0] ? [-1, 0] : [1, 0]
    paths.push(rightMark(foot, [0, -1], toward, 9))
    const t = f.labels?.h
    if (t) labels.push(heightLabel(P, foot, toward, t, paths, labels))
  }
  if (f.angles) {
    for (const v of ['A', 'B', 'C'] as const) {
      const text = f.angles[v]
      if (!text || v === f.right_angle) continue
      const [p, q, r] = at[v]
      vertexAngle(p, q, r, text, paths, labels)
    }
  }
  for (const s of f.equal_sides ?? []) {
    const [a, b] = s === 'AB' ? [A, B] : s === 'BC' ? [B, C] : [C, A]
    paths.push(tick(a, b))
  }
  if (D && f.exterior) {
    paths.push({ d: line(B, D), cls: c.line })
    const a0 = dirDeg(B, D)
    const span = normDeg(dirDeg(B, C) - a0)
    const text = f.exterior.label
    sector(B, a0, a0 + span, text, isUnknown(text), paths, labels, 26)
  }
  if (f.names) {
    const named: [string, Pt][] = [['A', A], ['B', B], ['C', C]]
    for (const [name, p] of named) {
      // outside the corner, away from the middle of the triangle
      // B with an exterior ray: straight below the A-B-D line, away from the triangle and the arc
      const away = name === 'B' && D ? ([0, 1] as Pt) : unit(sub(p, centroid))
      let at = add(p, mul(away, name === 'B' && D ? FONT / 2 + 8 : 13))
      const box = (x: Pt) => labelBox(lbl(x, name), 2)
      // an angle label already sitting outside the corner: step further out
      for (let i = 0; i < 4 && labels.some((l) => boxesOverlap(box(at), labelBox(l, 1))); i++) at = add(at, mul(away, 9))
      labels.push({ ...lbl(at, name), cls: 'lbl lbl-name' })
    }
    if (D) labels.push({ ...lbl(add(D, [GAP + CHAR_W / 2 + 2, 0]), 'D'), cls: 'lbl lbl-name' })
  }
  return finish('triangle', paths, labels, P, D ? [D] : [])
}

/** Box of a label's text (upper bounds, see CHAR_W) grown by `m` on every side. */
export function labelBox(l: FigLabel, m = 0): [number, number, number, number] {
  const k = labelScale(l)
  const w = textWidth(l.text) * k
  const left = l.anchor === 'start' ? l.x : l.anchor === 'end' ? l.x - w : l.x - w / 2
  return [left - m, l.y - (FONT * k) / 2 - m, left + w + m, l.y + (FONT * k) / 2 + m]
}
const boxesOverlap = (a: number[], b: number[]) => a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
/** Test hook: do two label boxes overlap? */
export const boxesOverlapForTest = boxesOverlap
/** Does segment p→q cross (or lie in) the box [x0, y0, x1, y1]? (Liang–Barsky clipping) */
export function segmentHitsBox(p: Pt, q: Pt, b: number[]): boolean {
  const dx = q[0] - p[0]
  const dy = q[1] - p[1]
  let t0 = 0
  let t1 = 1
  const checks: [number, number][] = [
    [-dx, p[0] - b[0]],
    [dx, b[2] - p[0]],
    [-dy, p[1] - b[1]],
    [dy, b[3] - p[1]],
  ]
  for (const [pp, qq] of checks) {
    if (pp === 0) {
      if (qq < 0) return false
    } else {
      const r = qq / pp
      if (pp < 0) t0 = Math.max(t0, r)
      else t1 = Math.min(t1, r)
      if (t0 > t1) return false
    }
  }
  return true
}

/** Even–odd rule: is p inside the closed outline? */
export function inPolygon(pts: Pt[], p: Pt): boolean {
  let inside = false
  for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
    const [xi, yi] = pts[i]
    const [xj, yj] = pts[j]
    if (yi > p[1] !== yj > p[1] && p[0] < ((xj - xi) * (p[1] - yi)) / (yj - yi) + xi) inside = !inside
  }
  return inside
}
function inTriangle([a, b, c]: Pt[], p: Pt): boolean {
  const s = (u: Pt, v: Pt) => (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0])
  const d1 = s(a, b)
  const d2 = s(b, c)
  const d3 = s(c, a)
  return !((d1 < 0 || d2 < 0 || d3 < 0) && (d1 > 0 || d2 > 0 || d3 > 0))
}

/** Clearance kept between the h label and any line or other label. */
const CLEAR = 2

/**
 * The height's label. Preferably beside the dashed line, inside the triangle (roomier side first,
 * from half height outwards) where its whole text box clears every side, the dashed line, the
 * foot's square and the other labels. Tall, narrow triangles (e.g. points [[0,0],[7,0],[5,12]])
 * have no such spot: the height is then measured outside the triangle with a dimension line
 * (a line with end ticks between the apex level and the base level) and h written next to it.
 */
function heightLabel(P: Pt[], foot: Pt, toward: Pt, text: string, paths: FigPath[], others: FigLabel[]): FigLabel {
  const [A, B, C] = P
  const H = foot[1] - C[1]
  const segs: [Pt, Pt][] = [
    [A, B],
    [B, C],
    [C, A],
    [C, foot],
  ]
  // the foot's square (size 9) and the dotted base extension, if any
  const sq = add(foot, mul(toward, 9))
  segs.push([sq, [sq[0], sq[1] - 9]], [[foot[0], foot[1] - 9], [sq[0], sq[1] - 9]])
  const lo = Math.min(A[0], B[0])
  const hi = Math.max(A[0], B[0])
  if (foot[0] < lo) segs.push([foot, [lo, A[1]]])
  if (foot[0] > hi) segs.push([[hi, A[1]], foot])
  const fits = (l: FigLabel, extra: [Pt, Pt][] = []) => {
    const b = labelBox(l, CLEAR)
    return !segs.concat(extra).some(([p, q]) => segmentHitsBox(p, q, b)) && !others.some((o) => boxesOverlap(b, labelBox(o)))
  }
  // Beside the dashed line: inside the triangle (no side crosses the box, so its centre decides),
  // or anywhere when the dashed line itself runs outside (foot beyond the base). Never just outside
  // a side, where it would read as that side's length.
  for (const f of [0.5, 0.42, 0.58, 0.34, 0.66, 0.26, 0.74, 0.18, 0.82]) {
    const y = foot[1] - f * H
    for (const side of [toward[0], -toward[0]]) {
      const l = lbl([foot[0] + side * 6, y], text, side > 0 ? 'start' : 'end')
      const b = labelBox(l)
      if (fits(l) && (inTriangle(P, [(b[0] + b[2]) / 2, y]) || !inTriangle(P, [foot[0], y]))) return l
    }
  }
  // Outside: a dimension line beside the drawing, past any label in the way (right side unless the
  // left one is clearer).
  const xs = P.map((p) => p[0]).concat(foot[0])
  const y = (C[1] + foot[1]) / 2
  const band = others.map((o) => labelBox(o, CLEAR + 2)).filter((b) => b[1] < foot[1] && b[3] > C[1])
  const rightX = Math.max(Math.max(...xs), ...band.map((b) => b[2])) + 14
  const leftX = Math.min(Math.min(...xs), ...band.map((b) => b[0])) - 14
  const side: 1 | -1 = Math.min(...xs) - 14 - leftX < rightX - (Math.max(...xs) + 14) ? -1 : 1
  const x = side > 0 ? rightX : leftX
  // extension lines from the apex and from the base end nearest to the line
  const baseEnd: Pt = side > 0 ? [Math.max(hi, foot[0]), A[1]] : [Math.min(lo, foot[0]), A[1]]
  paths.push(
    { d: `${line(C, [x + side * 4, C[1]])} ${line(baseEnd, [x + side * 4, A[1]])}`, cls: 'line dash thin' },
    { d: `${line([x, C[1]], [x, foot[1]])} ${line([x - 4, C[1]], [x + 4, C[1]])} ${line([x - 4, foot[1]], [x + 4, foot[1]])}`, cls: 'line thin' },
  )
  return lbl([x + side * 8, y], text, side > 0 ? 'start' : 'end')
}

// ---- circle
function circleModel(f: CircleFigure): FigModel {
  const R = 80
  const c = shapeClasses(f.highlight)
  const circ = `M ${-R} 0 A ${R} ${R} 0 1 0 ${R} 0 A ${R} ${R} 0 1 0 ${-R} 0 Z`
  const paths: FigPath[] = [
    { d: circ, cls: c.fill },
    { d: circ, cls: c.line },
  ]
  const labels: FigLabel[] = []
  if (f.labels?.d) {
    paths.push({ d: line([-R, 0], [R, 0]), cls: 'line thin' })
    labels.push(lbl([0, -FONT / 2 - 6], f.labels.d))
  } else if (f.labels?.r) {
    paths.push({ d: line([0, 0], [R, 0]), cls: 'line thin' })
    labels.push(lbl([R / 2, -FONT / 2 - 6], f.labels.r))
  }
  paths.push({ d: `M -3.5 0 A 3.5 3.5 0 1 0 3.5 0 A 3.5 3.5 0 1 0 -3.5 0 Z`, cls: 'dot' })
  const outline: Pt[] = [[-R, -R], [R, -R], [R, R], [-R, R]]
  return finish('circle', paths, labels, outline)
}

// ---- angles
const rad = (deg: number) => (deg * Math.PI) / 180
/** Point at `deg` (counter-clockwise from the right, maths convention) on screen (y down). */
const polar = (deg: number, r: number, o: Pt = [0, 0]): Pt => [o[0] + Math.cos(rad(deg)) * r, o[1] - Math.sin(rad(deg)) * r]

/** Arc from a0 to a1 (degrees, counter-clockwise) around o. */
function arc(o: Pt, a0: number, a1: number, r: number, cls: string): FigPath {
  const p0 = polar(a0, r, o)
  const p1 = polar(a1, r, o)
  const large = a1 - a0 > 180 ? 1 : 0
  return { d: `M ${f1(p0[0])} ${f1(p0[1])} A ${r} ${r} 0 ${large} 0 ${f1(p1[0])} ${f1(p1[1])}`, cls }
}

const deg = (n: number) => `${Math.round(n * 100) / 100}°`

/** Angle arc radius. */
const ARC_R = 30

/**
 * One angle sector [a0, a1] at o: an arc (or a square for a known 90°) and its label on the
 * bisector. Narrow sectors push the label further out so it fits between the rays; when that
 * would pass `maxR` (e.g. the opposite side of a flat triangle) the label goes just outside the
 * vertex instead.
 */
function sector(o: Pt, a0: number, a1: number, text: string, unknown: boolean, paths: FigPath[], labels: FigLabel[], r = ARC_R, maxR = Infinity, fitCap = Infinity) {
  const span = a1 - a0
  const ar = span < 30 ? r + 12 : r
  if (!unknown && Math.abs(span - 90) < 1e-6) {
    paths.push(rightMark(o, sub(polar(a0, 1, o), o), sub(polar(a1, 1, o), o), 15))
  } else {
    paths.push(arc(o, a0, a1, ar, unknown ? 'arc arc-x' : 'arc'))
  }
  const w = textWidth(text)
  const need = (w / 2 + 4) / Math.max(Math.sin(rad(Math.min(span, 180) / 2)), 0.2)
  const lr = Math.max(ar + 18, Math.min(need, ar + 80))
  const bis = a0 + span / 2
  // (finite `fitCap`: also when the wedge is narrower than the text at that distance)
  const tooNarrow = Number.isFinite(fitCap) && lr * Math.sin(rad(Math.min(span, 180) / 2)) < w / 2 + 4
  if (lr > ar + fitCap || tooNarrow || lr + FONT / 2 > maxR) {
    // a mark that does not fit between the sides (a narrow or short corner) goes just outside the
    // vertex, along the bisector backwards; finite `fitCap` (triangles, cycle 37) clears its whole box
    const back = polar(bis + 180, 1, [0, 0])
    const dist = Number.isFinite(fitCap) ? 7 + (Math.abs(back[0]) * w) / 2 + (Math.abs(back[1]) * FONT) / 2 : FONT + 4
    labels.push(lbl(polar(bis + 180, dist, o), text, 'middle', unknown))
  }
  else labels.push(lbl(polar(bis, lr, o), text, 'middle', unknown))
}

const dirDeg = (p: Pt, q: Pt) => (Math.atan2(-(q[1] - p[1]), q[0] - p[0]) * 180) / Math.PI
const normDeg = (d: number) => ((d % 360) + 360) % 360
/** How far a label may go along the bisector at p before it meets the opposite side q–r. */
function reachAt(p: Pt, q: Pt, r: Pt): number {
  const d = unit(add(unit(sub(q, p)), unit(sub(r, p))))
  const e = sub(r, q)
  const den = d[0] * e[1] - d[1] * e[0]
  return Math.abs(den) < 1e-9 ? Infinity : ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / den - 4
}

/**
 * Angle mark of a triangle's vertex p (neighbours q, r): an arc inside the triangle and its text
 * on the bisector (cycle 13: `angles` of a trigonometry triangle). A label that would not fit
 * between the sides goes just outside the vertex, away from the side labels.
 */
function vertexAngle(p: Pt, q: Pt, r: Pt, text: string, paths: FigPath[], labels: FigLabel[]) {
  let a0 = dirDeg(p, q)
  let span = normDeg(dirDeg(p, r) - a0)
  if (span > 180) {
    a0 = dirDeg(p, r)
    span = 360 - span
  }
  sector(p, a0, a0 + span, text, isUnknown(text), paths, labels, 22, reachAt(p, q, r), 34)
}

function anglesModel(f: AnglesFigure): FigModel {
  const x = f.unknown ?? 'x'
  const paths: FigPath[] = []
  const labels: FigLabel[] = []
  const O: Pt = [0, 0]
  const R = 125
  let outline: Pt[] = []
  if (f.kind === 'straight' || f.kind === 'point') {
    const total = f.kind === 'straight' ? 180 : 360
    const sum = f.known.reduce((a, b) => a + b, 0)
    const spans = [...f.known, total - sum]
    if (f.kind === 'straight') paths.push({ d: line(polar(180, R), polar(0, R)), cls: 'line' })
    let a = 0
    spans.forEach((s, i) => {
      if (f.kind === 'point' || i > 0) paths.push({ d: line(O, polar(a, R)), cls: 'line' })
      const last = i === spans.length - 1
      // around a point, neighbouring arcs alternate radius so each sector reads on its own
      sector(O, a, a + s, last ? x : deg(s), last, paths, labels, f.kind === 'point' && i % 2 ? ARC_R + 9 : ARC_R)
      a += s
    })
    paths.push({ d: 'M -3 0 A 3 3 0 1 0 3 0 A 3 3 0 1 0 -3 0 Z', cls: 'dot' })
    outline = f.kind === 'straight' ? [polar(180, R), polar(0, R), [0, -R]] : [[-R, -R], [R, R]]
  } else if (f.kind === 'vertical') {
    const t = f.known[0]
    paths.push({ d: line(polar(180, R), polar(0, R)), cls: 'line' })
    paths.push({ d: line(polar(180 + t, R), polar(t, R)), cls: 'line' })
    sector(O, 0, t, deg(t), false, paths, labels)
    if (f.position === 'adjacent') sector(O, t, 180, x, true, paths, labels)
    else sector(O, 180, 180 + t, x, true, paths, labels)
    outline = [polar(180, R), polar(0, R), polar(t, R), polar(180 + t, R)]
  } else {
    // triangle: base AB horizontal, angles A and B known, C on top
    const [a, b] = f.known
    const c = 180 - a - b
    // law of sines with AB = 1: AC = sin B / sin C
    const ac = Math.sin(rad(b)) / Math.sin(rad(c))
    const Cd: Pt = [Math.cos(rad(a)) * ac, Math.sin(rad(a)) * ac]
    const xs = [0, 1, Cd[0]]
    const minX = Math.min(...xs)
    const k = fit(Math.max(...xs) - minX, Cd[1], 250, 170)
    const A: Pt = [(0 - minX) * k, Cd[1] * k]
    const B: Pt = [(1 - minX) * k, Cd[1] * k]
    const C: Pt = [(Cd[0] - minX) * k, 0]
    outline = [A, B, C]
    paths.push({ d: poly(outline), cls: 'fill' }, { d: poly(outline), cls: 'line' })
    // sectors measured counter-clockwise inside the triangle; labels stop before the opposite side
    const norm = normDeg
    const reach = reachAt
    const aA = dirDeg(A, B) // 0
    sector(A, aA, aA + a, deg(a), false, paths, labels, 24, reach(A, B, C))
    const bStart = norm(dirDeg(B, C))
    sector(B, bStart, bStart + b, deg(b), false, paths, labels, 24, reach(B, C, A))
    const cStart = norm(dirDeg(C, A))
    sector(C, cStart, cStart + c, x, true, paths, labels, 24, reach(C, A, B))
  }
  return finish('angles', paths, labels, outline)
}

// ---- cuboid (oblique projection: depth at 40°, half scale)
export const DEPTH = { angle: 40, scale: 0.5 } as const
function cuboidModel(f: CuboidFigure): FigModel {
  const dx = Math.cos(rad(DEPTH.angle)) * DEPTH.scale
  const dy = Math.sin(rad(DEPTH.angle)) * DEPTH.scale
  const k = fit(f.l + f.w * dx, f.h + f.w * dy, 210, 150)
  const L = atLeast(f.l * k)
  const H = atLeast(f.h * k)
  const D = Math.max(18, f.w * k)
  const d: Pt = [D * dx, -D * dy]
  // front face
  const A: Pt = [0, H + -d[1]]
  const B: Pt = [L, A[1]]
  const C: Pt = [L, A[1] - H]
  const E: Pt = [0, A[1] - H]
  const [Bb, Cb, Eb, Ab] = [add(B, d), add(C, d), add(E, d), add(A, d)]
  const paths: FigPath[] = [
    { d: poly([A, B, C, E]), cls: 'fill face-front' },
    { d: poly([E, C, Cb, Eb]), cls: 'fill face-top' },
    { d: poly([B, Bb, Cb, C]), cls: 'fill face-side' },
    // hidden edges
    { d: `${line(A, Ab)} ${line(Ab, Bb)} ${line(Ab, Eb)}`, cls: 'line dash thin' },
    { d: poly([A, B, Bb, Cb, Eb, E]), cls: 'line' },
    { d: `${line(E, C)} ${line(C, B)} ${line(C, Cb)}`, cls: 'line' },
  ]
  const labels: FigLabel[] = []
  if (f.labels?.l) labels.push(edgeLabel(A, B, [0, 1], f.labels.l))
  if (f.labels?.h) labels.push(edgeLabel(E, A, [-1, 0], f.labels.h))
  if (f.labels?.w) {
    // the slanted bottom-right edge B → Bb; label below-right of it
    const m = mid(B, Bb)
    labels.push(lbl([m[0] + GAP, m[1] + FONT / 2 + 2], f.labels.w, 'start'))
  }
  return finish('cuboid', paths, labels, [A, B, Bb, Cb, Eb, E])
}

// ---- L-shape (cut from the top-right corner)
function lshapeModel(f: LShapeFigure): FigModel {
  const k = fit(f.w, f.h)
  const W = atLeast(f.w * k)
  const H = atLeast(f.h * k)
  // keep both arms and the notch visible: at least 30% / at most 70% of the side
  const cw = Math.min(Math.max(f.cut_w * k * (W / (f.w * k)), W * 0.3), W * 0.7)
  const ch = Math.min(Math.max(f.cut_h * k * (H / (f.h * k)), H * 0.3), H * 0.7)
  // outline counter-clockwise from bottom-left (maths), on screen y down
  const P: Pt[] = [
    [0, H],
    [W, H],
    [W, ch],
    [W - cw, ch],
    [W - cw, 0],
    [0, 0],
  ]
  const c = shapeClasses(f.highlight)
  const paths: FigPath[] = [
    { d: poly(P), cls: c.fill },
    { d: poly(P), cls: c.line },
  ]
  const labels: FigLabel[] = []
  const L = f.labels ?? {}
  if (L.bottom) labels.push(edgeLabel(P[0], P[1], [0, 1], L.bottom))
  if (L.right) labels.push(edgeLabel(P[1], P[2], [1, 0], L.right))
  if (L.step_h) labels.push(edgeLabel(P[2], P[3], [0, -1], L.step_h))
  // step_v: inside the top-left arm (right-aligned against the inner edge) so it never meets step_h
  if (L.step_v) labels.push(lbl([P[3][0] - GAP, ch / 2], L.step_v, 'end'))
  if (L.top) labels.push(edgeLabel(P[4], P[5], [0, -1], L.top))
  if (L.left) labels.push(edgeLabel(P[5], P[0], [-1, 0], L.left))
  return finish('lshape', paths, labels, P)
}

// ---- graph (cycle 13): axes with ticks and numbers, grid, curve, marked points, tangent
/** Plot area limits (units): the window is drawn to scale when that fits, else stretched. */
export const GRAPH = { W: 250, MAX_H: 236, MIN_H: 130, SAMPLES: 200 } as const
/** The small graphs of a `graphs` figure (cycle 48): two fit side by side on a 320px screen with full-size numbers. */
export const MINI_GRAPH = { W: 104, MAX_H: 104, MIN_H: 90 } as const
const TICK_FONT_W = 7.4
/** Axis numbers are printed larger on worksheets (FigureView `.fig-paper .lbl-tick`: 15px, not 12px). */
const PAPER_TICK = 15 / 12

/** A tick number: whole or up to 2 decimals, U+2212 for negatives. */
export function tickText(v: number): string {
  const r = Math.round(v * 100) / 100
  return (r < 0 ? '−' : '') + String(Math.abs(r))
}

/** Liang–Barsky: the part of segment p→q inside [x0, x1] × [y0, y1], or null. */
function clipSegment(p: Pt, q: Pt, b: [number, number, number, number]): [Pt, Pt] | null {
  const dx = q[0] - p[0]
  const dy = q[1] - p[1]
  let t0 = 0
  let t1 = 1
  for (const [pp, qq] of [
    [-dx, p[0] - b[0]],
    [dx, b[2] - p[0]],
    [-dy, p[1] - b[1]],
    [dy, b[3] - p[1]],
  ] as [number, number][]) {
    if (pp === 0) {
      if (qq < 0) return null
    } else {
      const r = qq / pp
      if (pp < 0) t0 = Math.max(t0, r)
      else t1 = Math.min(t1, r)
      if (t0 > t1) return null
    }
  }
  return [add(p, mul([dx, dy], t0)), add(p, mul([dx, dy], t1))]
}

/**
 * Curve y = poly(x) across the window in data space, clipped to the y range: a list of runs
 * (the curve leaves and re-enters the window, e.g. a steep parabola). Sampled finely; where it
 * crosses y_min / y_max the crossing point is found by bisection, so runs end exactly on the edge.
 */
export function curveRuns(poly: number[], xr: [number, number], yr: [number, number], samples: number = GRAPH.SAMPLES): Pt[][] {
  const inside = (y: number) => y >= yr[0] - 1e-9 && y <= yr[1] + 1e-9
  const edge = (a: number, b: number): Pt => {
    // a inside, b outside (or the other way round): bisect to the boundary
    let lo = a
    let hi = b
    const inLo = inside(polyAt(poly, lo))
    for (let k = 0; k < 40; k++) {
      const m = (lo + hi) / 2
      if (inside(polyAt(poly, m)) === inLo) lo = m
      else hi = m
    }
    const x = inLo ? lo : hi
    return [x, Math.min(yr[1], Math.max(yr[0], polyAt(poly, x)))]
  }
  const runs: Pt[][] = []
  let run: Pt[] = []
  let px = xr[0]
  let pin = inside(polyAt(poly, px))
  if (pin) run.push([px, polyAt(poly, px)])
  for (let i = 1; i <= samples; i++) {
    const x = xr[0] + ((xr[1] - xr[0]) * i) / samples
    const y = polyAt(poly, x)
    const iin = inside(y)
    if (iin && !pin) run.push(edge(px, x))
    if (!iin && pin) {
      run.push(edge(px, x))
      if (run.length > 1) runs.push(run)
      run = []
    }
    if (iin) run.push([x, y])
    px = x
    pin = iin
  }
  if (run.length > 1) runs.push(run)
  return runs
}

/**
 * A polyline in data space clipped to the box [x0, y0, x1, y1] (cycle 28, sampled curves): runs of
 * points inside it; a run that leaves the window ends exactly on its edge.
 */
export function polylineRuns(pts: Pt[], box: [number, number, number, number]): Pt[][] {
  const runs: Pt[][] = []
  let run: Pt[] = []
  for (let i = 1; i < pts.length; i++) {
    const seg = clipSegment(pts[i - 1], pts[i], box)
    if (!seg) {
      if (run.length > 1) runs.push(run)
      run = []
      continue
    }
    const last = run[run.length - 1]
    if (!last || Math.hypot(last[0] - seg[0][0], last[1] - seg[0][1]) > 1e-9) {
      if (run.length > 1) runs.push(run)
      run = [seg[0]]
    }
    run.push(seg[1])
  }
  if (run.length > 1) runs.push(run)
  return runs
}

/** Points on a drawn circle (cycle 27). */
export const CIRCLE_SAMPLES = 96
/** Stroke width of a drawn circle in px (keep in step with `.gcircle` in FigureView.vue). */
export const CIRCLE_STROKE = 3
/**
 * A circle in data space as runs of points inside the window (cycle 27): the whole circle as one
 * closed run (first point repeated at the end) when it fits, else the arcs inside, each ending
 * exactly on the window edge.
 */
export function circleRuns(c: { cx: number; cy: number; r: number }, xr: [number, number], yr: [number, number], pad = 0): Pt[][] {
  // `pad` (data units) widens the clip window so a circle touching the edge keeps its full stroke
  const box: [number, number, number, number] = [xr[0] - pad, yr[0] - pad, xr[1] + pad, yr[1] + pad]
  const at = (k: number): Pt => {
    const a = (k / CIRCLE_SAMPLES) * Math.PI * 2
    return [c.cx + c.r * Math.cos(a), c.cy + c.r * Math.sin(a)]
  }
  const runs: Pt[][] = []
  let run: Pt[] = []
  for (let k = 0; k < CIRCLE_SAMPLES; k++) {
    const seg = clipSegment(at(k), at(k + 1), box)
    if (!seg) {
      if (run.length > 1) runs.push(run)
      run = []
      continue
    }
    const last = run[run.length - 1]
    if (!last || Math.hypot(last[0] - seg[0][0], last[1] - seg[0][1]) > 1e-9) {
      if (run.length > 1) runs.push(run)
      run = [seg[0]]
    }
    run.push(seg[1])
  }
  if (run.length > 1) runs.push(run)
  // an arc that crosses the start angle (k = 0) is two runs: join them
  if (runs.length > 1) {
    const a = runs[0][0]
    const z = runs[runs.length - 1][runs[runs.length - 1].length - 1]
    if (Math.hypot(a[0] - z[0], a[1] - z[1]) < 1e-9) runs[0] = [...runs.pop()!, ...runs[0].slice(1)]
  }
  return runs
}

/** A parabola or cubic without its formula or the coordinates of its points (cycle 48). */
const isCurveToRead = (f: GraphFigure) =>
  !!f.poly && polyDegree(f.poly) >= 2 && f.tangent_at == null && f.points.length > 0 && f.points.every((p) => !p.label || isPointName(p.label))

/** Parallel lines inside a convex polygon, `gap` px apart, in a direction that no border has. */
function hatch(pts: Pt[], gap: number): string {
  const u = unit([1, 0.42])
  const nrm: Pt = [-u[1], u[0]]
  const at = (p: Pt) => p[0] * nrm[0] + p[1] * nrm[1]
  const all = pts.map(at)
  const out: string[] = []
  for (let k = Math.ceil(Math.min(...all) / gap) * gap; k < Math.max(...all); k += gap) {
    const cut: Pt[] = []
    pts.forEach((p, i) => {
      const q = pts[(i + 1) % pts.length]
      const [a, b] = [at(p) - k, at(q) - k]
      if (a * b < 0) cut.push(add(p, mul(sub(q, p), a / (a - b))))
    })
    if (cut.length === 2 && len(sub(cut[1], cut[0])) > 3) out.push(line(cut[0], cut[1]))
  }
  return out.join(' ')
}

function graphModel(f: GraphFigure, mini = false, paper = false): FigModel {
  const size = mini ? MINI_GRAPH : GRAPH
  const [xmin, xmax] = f.x_range
  const [ymin, ymax] = f.y_range
  let kx = size.W / (xmax - xmin)
  let ky = kx
  if ((ymax - ymin) * ky > size.MAX_H) ky = size.MAX_H / (ymax - ymin)
  if ((ymax - ymin) * ky < size.MIN_H) ky = size.MIN_H / (ymax - ymin)
  // transformations (cycle 26): square cells, so turns and reflections look right
  // circles and vectors (cycle 27) too: a circle must look round and an arrow keep its direction
  if (f.shapes?.length || f.lines?.length || f.circles?.length || f.vectors?.length || f.borders?.length || f.points.some((p) => p.label && isPointName(p.label))) {
    kx = ky = Math.min(size.W / (xmax - xmin), size.W / (ymax - ymin))
  }
  const X = (x: number) => (x - xmin) * kx
  const Y = (y: number) => (ymax - y) * ky
  const S = (p: Pt): Pt => [X(p[0]), Y(p[1])]
  const W = X(xmax)
  const H = Y(ymin)
  const box: [number, number, number, number] = [0, 0, W, H]
  // axes sit on x = 0 / y = 0, or on the window edge nearest to it
  const ax = X(Math.min(xmax, Math.max(xmin, 0)))
  const ay = Y(Math.min(ymax, Math.max(ymin, 0)))
  const paths: FigPath[] = []
  const labels: FigLabel[] = []
  // a curve to be recognised (cycle 48): its numbers go outside the plot, so that they never hide a
  // piece of the curve or of an asymptote beside the axes
  const asymptotes = !!f.lines?.length && !!f.curves?.length
  const outside = asymptotes || isCurveToRead(f) || !!f.borders?.length

  const ticks = (lo: number, hi: number, step: number) => {
    const out: number[] = []
    for (let v = Math.ceil(lo / step - 1e-9) * step; v <= hi + 1e-9; v += step) out.push(Math.round(v * 1e6) / 1e6)
    return out
  }
  const xt = ticks(xmin, xmax, f.x_step)
  const yt = ticks(ymin, ymax, f.y_step)
  // grid
  const grid = [...xt.map((v) => line([X(v), 0], [X(v), H])), ...yt.map((v) => line([0, Y(v)], [W, Y(v)]))].join(' ')
  paths.push({ d: poly([[0, 0], [W, 0], [W, H], [0, H]]), cls: 'plot' })
  if (grid) paths.push({ d: grid, cls: 'grid' })
  // shaded regions (cycle 29): over the grid, under the axes, curves and points; clipped to the
  // window (a region is a polygon in data space: points beyond the edge are pulled onto it)
  for (const a of f.areas ?? []) {
    const pts = a.points.map(([x, y]) => S([Math.min(xmax, Math.max(xmin, x)), Math.min(ymax, Math.max(ymin, y))]))
    paths.push({ d: poly(pts), cls: 'garea' })
    if (f.borders?.length) {
      const h = hatch(pts, mini ? 6 : 9)
      if (h) paths.push({ d: h, cls: 'ghatch' })
    }
  }
  // axes with arrowheads at the positive ends (just past the window)
  const AR = 12
  paths.push({ d: `${line([0, ay], [W + AR, ay])} ${line([ax, H], [ax, -AR])}`, cls: 'axis' })
  paths.push({ d: `${poly([[W + AR + 1, ay], [W + AR - 7, ay - 4.5], [W + AR - 7, ay + 4.5]])} ${poly([[ax, -AR - 1], [ax - 4.5, -AR + 7], [ax + 4.5, -AR + 7]])}`, cls: 'arrow' })
  if (!mini) {
    labels.push({ x: W + AR + 4, y: ay - 11, text: 'x', anchor: 'start', cls: 'lbl lbl-axis' })
    labels.push({ x: ax + 9, y: -AR - 2, text: 'y', anchor: 'start', cls: 'lbl lbl-axis' })
  }
  // tick marks and numbers; every 2nd / 3rd… number when they would crowd. Numbers go below the
  // x axis and left of the y axis; one that would touch an earlier one (near the origin) is left out.
  const tickMarks: string[] = []
  const tickLabels: FigLabel[] = []
  const place = (l: FigLabel) => {
    const b = labelBox(l, 1)
    if (!tickLabels.some((o) => boxesOverlap(b, labelBox(o)))) tickLabels.push(l)
  }
  const r1 = (n: number) => Math.round(n * 10) / 10
  const widest = Math.max(...xt.map((v) => [...tickText(v)].length)) * TICK_FONT_W * (paper ? PAPER_TICK : 1) + 6
  const xEvery = Math.max(1, Math.ceil(widest / (f.x_step * kx)))
  const yEvery = Math.max(1, Math.ceil((FONT + 3) / (f.y_step * ky)))
  const tx = outside ? 0 : ax
  const ty = outside ? H : ay
  if (!outside && xmin <= 0 && xmax >= 0 && ymin <= 0 && ymax >= 0) place({ x: r1(ax - 6), y: r1(ay + 12), text: '0', anchor: 'end', cls: 'lbl lbl-tick' })
  for (const v of xt) {
    if (Math.abs(v) < 1e-9 && !outside) continue
    if (Math.abs(v) > 1e-9) tickMarks.push(line([X(v), ay - 4], [X(v), ay + 4]))
    if (Math.round(v / f.x_step) % xEvery === 0) place({ x: r1(X(v)), y: r1(ty + 13), text: tickText(v), anchor: 'middle', cls: 'lbl lbl-tick' })
  }
  for (const v of yt) {
    if (Math.abs(v) < 1e-9 && !outside) continue
    if (Math.abs(v) > 1e-9) tickMarks.push(line([ax - 4, Y(v)], [ax + 4, Y(v)]))
    if (Math.round(v / f.y_step) % yEvery === 0) place({ x: r1(tx - 7), y: r1(Y(v)), text: tickText(v), anchor: 'end', cls: 'lbl lbl-tick' })
  }
  if (tickMarks.length) paths.push({ d: tickMarks.join(' '), cls: 'tick' })
  labels.push(...tickLabels)

  // the curve and the tangent (segments kept for label placement)
  const segs: [Pt, Pt][] = [
    [[0, ay], [W, ay]],
    [[ax, 0], [ax, H]],
  ]
  if (f.poly) {
    const runs = curveRuns(f.poly, f.x_range, f.y_range).map((r) => r.map(S))
    if (runs.length) paths.push({ d: runs.map((r) => poly(r, false)).join(' '), cls: 'curve' })
    for (const r of runs) for (let i = 1; i < r.length; i++) segs.push([r[i - 1], r[i]])
    if (f.tangent_at != null) {
      const [b, m] = tangentLine(f.poly, f.tangent_at)
      const c = clipSegment(S([xmin, b + m * xmin]), S([xmax, b + m * xmax]), box)
      if (c) {
        paths.push({ d: line(c[0], c[1]), cls: 'tangent' })
        segs.push(c)
      }
    }
  }
  // sampled curves (cycle 28): the polyline clipped to the window, drawn like `poly`
  for (const c of f.curves ?? []) {
    const runs = polylineRuns(c.points, [xmin, ymin, xmax, ymax]).map((r) => r.map(S))
    if (runs.length) paths.push({ d: runs.map((r) => poly(r, false)).join(' '), cls: 'curve' })
    for (const r of runs) for (let i = 1; i < r.length; i++) segs.push([r[i - 1], r[i]])
  }
  // borders of half-planes (cycle 49)
  for (const b of f.borders ?? []) {
    const c = clipSegment(S(b.from), S(b.to), [-0.5, -0.5, W + 0.5, H + 0.5])
    if (!c) continue
    paths.push({ d: line(c[0], c[1]), cls: b.dashed ? 'gborder gdash' : 'gborder' })
    segs.push(c)
  }
  // polygons and mirror lines (cycle 26, transformations)
  const corners: { at: Pt; name: string }[] = []
  for (const sh of f.shapes ?? []) {
    const pts = sh.points.map((q) => S(q))
    paths.push({ d: poly(pts, pts.length > 2), cls: 'shape' })
    for (let i = 0; i < pts.length; i++) if (pts.length > 2 || i > 0) segs.push([pts[i], pts[(i + 1) % pts.length]])
    sh.labels.forEach((name, i) => corners.push({ at: pts[i], name }))
  }
  const lineLabels: { at: Pt; text: string }[] = []
  // asymptotes (cycle 48): lines beside sampled curves; the name of a vertical one goes under the plot
  const under: FigLabel[] = []
  for (const ln of f.lines ?? []) {
    let a: Pt = ln.x != null ? [X(ln.x), 0] : [0, Y(ln.y!)]
    let b: Pt = ln.x != null ? [X(ln.x), H] : [W, Y(ln.y!)]
    if (ln.slope != null) {
      const c = clipSegment(S([xmin, ln.y! + ln.slope * xmin]), S([xmax, ln.y! + ln.slope * xmax]), box)
      if (!c) continue
      ;[a, b] = c
    }
    paths.push({ d: line(a, b), cls: 'mirror' })
    segs.push([a, b])
    const text = ln.label ?? (ln.x != null ? `x = ${tickText(ln.x)}` : `y = ${tickText(ln.y!)}`)
    if (ln.x != null && asymptotes) {
      under.push({ x: a[0], y: H + 28, text, anchor: 'middle', cls: 'lbl lbl-line' })
      continue
    }
    if (ln.slope != null) {
      // near the upper end of the line, inside the plot
      const top = a[1] < b[1] ? a : b
      const low = top === a ? b : a
      lineLabels.push({ at: add(top, mul(sub(low, top), 0.12)), text })
      continue
    }
    lineLabels.push({ at: ln.x != null ? [a[0], 10] : [W - 10, a[1]], text })
  }
  // circles (cycle 27): drawn to scale (square cells), clipped to the window (docs/API.md); the
  // centre, when shown, is a named point in `points`
  for (const c of f.circles ?? []) {
    // clip region padded by the stroke width (3px): a circle touching the window edge is not shaved
    const runs = circleRuns(c, f.x_range, f.y_range, CIRCLE_STROKE / Math.min(kx, ky)).map((r) => r.map(S))
    if (runs.length) paths.push({ d: runs.map((r) => poly(r, runs.length === 1 && r.length > CIRCLE_SAMPLES)).join(' '), cls: 'gcircle' })
    for (const r of runs) for (let i = 1; i < r.length; i++) segs.push([r[i - 1], r[i]])
  }
  // vectors (cycle 27): an arrow from tail to tip; the head's point is exactly the tip
  const vectorLabels: { at: Pt; text: string }[] = []
  for (const v of f.vectors ?? []) {
    const a = S(v.from)
    const b = S(v.to)
    const d = sub(b, a)
    const L = len(d)
    const u = unit(d)
    const h = Math.min(11, L * 0.45)
    const base = sub(b, mul(u, h))
    const nrm: Pt = [-u[1], u[0]]
    paths.push({ d: line(a, base), cls: 'vec' })
    paths.push({ d: poly([b, add(base, mul(nrm, h * 0.5)), sub(base, mul(nrm, h * 0.5))]), cls: 'vec-head' })
    segs.push([a, b])
    if (v.label) vectorLabels.push({ at: mid(a, b), text: v.label })
  }
  // points: a dot each; labels placed around it where they clear lines, other labels and the edge
  const dots: Pt[] = [...f.points.map((p) => S([p.x, p.y])), ...corners.filter((c) => c.name).map((c) => c.at)]
  // a tick number under a marked dot gives way (the dot matters more)
  for (let i = labels.length - 1; i >= 0; i--) {
    if (!labels[i].cls.includes('lbl-tick')) continue
    const b = labelBox(labels[i], 2)
    if (dots.some((o) => o[0] + 4.5 > b[0] && o[0] - 4.5 < b[2] && o[1] + 4.5 > b[1] && o[1] - 4.5 < b[3])) labels.splice(i, 1)
  }
  // tick numbers sit on a plate in the plot colour, drawn over the grid, curve and tangent, so a
  // number never sits unreadably on a line (cycle 14). Clipped to the plot: outside it the page
  // background already shows.
  for (const l of labels) {
    if (!l.cls.includes('lbl-tick')) continue
    const b = labelBox(l, 1.5)
    const c = [Math.max(b[0], 0), Math.max(b[1], 0), Math.min(b[2], W), Math.min(b[3], H)]
    if (c[2] - c[0] < 1 || c[3] - c[1] < 1) continue
    paths.push({ d: poly([[c[0], c[1]], [c[2], c[1]], [c[2], c[3]], [c[0], c[3]]]), cls: 'tick-bg' })
  }
  for (const d of dots) paths.push({ d: `M ${f1(d[0] - 4.5)} ${f1(d[1])} a 4.5 4.5 0 1 0 9 0 a 4.5 4.5 0 1 0 -9 0 Z`, cls: 'pt' })
  f.points.forEach((p, i) => {
    if (!p.label) return
    labels.push(pointLabel(dots[i], p.label, segs, labels, dots, box))
  })
  const outlines = (f.shapes ?? []).filter((sh) => sh.points.length > 2).map((sh) => sh.points.map((q) => S(q)))
  for (const c of corners) if (c.name) labels.push(pointLabel(c.at, c.name, segs, labels, dots, box, outlines))
  for (const l of lineLabels) labels.push({ ...pointLabel(l.at, l.text, segs, labels, dots, box), cls: 'lbl lbl-line' })
  labels.push(...under)
  for (const l of vectorLabels) labels.push({ ...pointLabel(l.at, l.text, segs, labels, dots, box), cls: 'lbl lbl-vec' })
  const outline: Pt[] = [[0, 0], [W, 0], [W, H], [0, H]]
  const extra: Pt[] = [[W + AR + 2, ay], [ax, -AR - 2], ...dots.map((d) => [d[0] - 5, d[1] - 5] as Pt), ...dots.map((d) => [d[0] + 5, d[1] + 5] as Pt)]
  const m = finish('graph', paths, labels, outline, extra, true)
  m.frame = { x0: -xmin * kx, y0: ymax * ky, kx, ky }
  return m
}

/**
 * Label of a marked point: the first spot around the dot (upper right first, then further out)
 * whose text box clears the curve, the tangent, the axes, the other dots and point labels and
 * stays near the window; else the spot with the fewest clashes. Tick numbers are the least
 * important text: a point label may take their place (the covered numbers are removed).
 */
function pointLabel(d: Pt, text: string, segs: [Pt, Pt][], labels: FigLabel[], dots: Pt[], box: number[], outside: Pt[][] = []): FigLabel {
  const cands: [Pt, FigLabel['anchor']][] = []
  for (const g of [8, 16, 26]) {
    cands.push(
      [[d[0] + g, d[1] - g - 2], 'start'],
      [[d[0] - g, d[1] - g - 2], 'end'],
      [[d[0] + g, d[1] + g + 2], 'start'],
      [[d[0] - g, d[1] + g + 2], 'end'],
      [[d[0] + g + 2, d[1]], 'start'],
      [[d[0] - g - 2, d[1]], 'end'],
      [[d[0], d[1] - g - 9], 'middle'],
      [[d[0], d[1] + g + 9], 'middle'],
    )
  }
  const isTick = (o: FigLabel) => o.cls.includes('lbl-tick')
  let best: FigLabel | null = null
  let bestScore = Infinity
  for (const [at, anchor] of cands) {
    const l = lbl(at, text, anchor, false)
    const b = labelBox(l, 1.5)
    let score = 0
    for (const [p, q] of segs) if (segmentHitsBox(p, q, b)) score += 3
    for (const o of labels) if (boxesOverlap(b, labelBox(o))) score += isTick(o) ? 1 : 5
    for (const o of dots) if (o[0] + 4.5 > b[0] && o[0] - 4.5 < b[2] && o[1] + 4.5 > b[1] && o[1] - 4.5 < b[3]) score += 5
    if (b[0] < box[0] - 30 || b[2] > box[2] + 30 || b[1] < box[1] - 10 || b[3] > box[3] + 20) score += 2
    // corner names go outside their shape (cycle 26)
    const c: Pt = [(b[0] + b[2]) / 2, (b[1] + b[3]) / 2]
    for (const sh of outside) if (inPolygon(sh, c)) score += 6
    if (score < bestScore) {
      best = l
      bestScore = score
      if (score === 0) break
    }
  }
  // tick numbers under the chosen label give way
  const b = labelBox(best!, 1)
  for (let i = labels.length - 1; i >= 0; i--) if (isTick(labels[i]) && boxesOverlap(b, labelBox(labels[i]))) labels.splice(i, 1)
  return best!
}

// ---- statistics (cycle 24): bar charts / pictograms, pie charts, tables
/**
 * Chart geometry: plot height, smallest category slot, bar width share, pictogram glyph pitch and
 * size, pie radius, category font (emoji read better a little bigger).
 */
export const CHART = { PLOT_H: 168, SLOT: 46, BAR: 0.62, GLYPH: 26, GLYPH_FONT: 20, PIE_R: 74, CAT_FONT: 19 } as const
const isUnknownText = (s: string) => /^\s*(\?|\p{L})\s*$/u.test(s)
/** Width of a chart label drawn at `font` px. */
export const chartTextWidth = (s: string, font: number = FONT) => (textWidth(s) * font) / FONT
const circlePath = (c: Pt, r: number) => `M ${f1(c[0] - r)} ${f1(c[1])} a ${r} ${r} 0 1 0 ${2 * r} 0 a ${r} ${r} 0 1 0 ${-2 * r} 0 Z`

/** A category name under a bar / before a pictogram row (drawn at CHART.CAT_FONT). */
function catLabel(at: Pt, text: string, anchor: FigLabel['anchor']): FigLabel {
  return { ...lbl(at, text, anchor, false), cls: 'lbl lbl-cat' }
}

/** Every k-th scale tick gets its number, so neighbouring numbers never touch. */
function labelEvery(f: BarChartFigure): number {
  return Math.max(1, Math.ceil((FONT + 3) / (f.step * (CHART.PLOT_H / f.max))))
}
/** The step between written tick numbers of a bar chart (not always the grid step). */
export function labelledStep(f: BarChartFigure): number {
  return Math.round(f.step * labelEvery(f) * 1e6) / 1e6
}
/** A small caption (the localized name) under / beside a category emoji. */
function capLabel(at: Pt, text: string, anchor: FigLabel['anchor']): FigLabel {
  return { ...lbl(at, text, anchor, false), cls: 'lbl lbl-cap' }
}

function barChartModel(f: BarChartFigure, locale: Locale): FigModel {
  const { PLOT_H, SLOT, BAR, GLYPH, CAT_FONT } = CHART
  const n = f.bars.length
  const paths: FigPath[] = []
  const labels: FigLabel[] = []
  const extra: Pt[] = []
  if (!f.glyph) {
    // vertical bars: categories under the bars, scale on the left
    const names = f.bars.map((b) => nameOf(b, locale))
    const slot = Math.max(SLOT, ...f.bars.map((b) => chartTextWidth(b.label, CAT_FONT) + 12), ...names.map((n) => (n ? chartTextWidth(n, CAP_FONT) + 8 : 0)))
    const W = n * slot
    const H = PLOT_H
    const unit = H / f.max
    paths.push({ d: poly([[0, 0], [W, 0], [W, H], [0, H]]), cls: 'plot' })
    const ticks: number[] = []
    for (let v = 0; v <= f.max + 1e-9; v += f.step) ticks.push(Math.round(v * 1e6) / 1e6)
    for (const v of ticks) if (v > 0) paths.push({ d: line([0, H - v * unit], [W, H - v * unit]), cls: 'grid' })
    // every k-th tick number, so neighbouring numbers never touch
    const every = labelEvery(f)
    ticks.forEach((v, j) => {
      const y = H - v * unit
      paths.push({ d: line([-5, y], [0, y]), cls: 'tick' })
      if (j % every === 0 || j === ticks.length - 1) labels.push({ ...lbl([-9, y], tickText(v), 'end', false), cls: 'lbl lbl-tick' })
    })
    // the top tick always has its number: drop the one just below it if they would touch
    const tl = labels.filter((l) => l.cls.includes('lbl-tick'))
    if (tl.length >= 2 && tl[tl.length - 2].y - tl[tl.length - 1].y < FONT + 3) labels.splice(labels.indexOf(tl[tl.length - 2]), 1)
    f.bars.forEach((b, i) => {
      const cx = (i + 0.5) * slot
      const half = (slot * BAR) / 2
      const top = H - b.value * unit
      if (b.value > 0) paths.push({ d: poly([[cx - half, H], [cx - half, top], [cx + half, top], [cx + half, H]]), cls: 'bar' })
      labels.push(catLabel([cx, H + 17], b.label, 'middle'))
      if (names[i]) labels.push(capLabel([cx, H + 37], names[i]!, 'middle'))
    })
    paths.push({ d: line([0, 0], [0, H]), cls: 'axis' }, { d: line([0, H], [W, H]), cls: 'axis' })
    const m = finish('bar_chart', paths, labels, [[-5, 0], [W, H + 30]], extra, true)
    m.unit = unit
    m.data = dataRows(f, locale)
    return m
  }
  // pictogram: one row per category, the glyph once per glyph_value, part of one for the rest
  const names = f.bars.map((b) => nameOf(b, locale))
  const rowH = GLYPH + 8 + (names.some(Boolean) ? 10 : 0)
  const labelW = Math.max(...f.bars.map((b, i) => Math.max(chartTextWidth(b.label, CAT_FONT), names[i] ? chartTextWidth(names[i]!, CAP_FONT) : 0)))
  const glyphs: { x: number; y: number; frac: number }[] = []
  let maxCount = 1
  f.bars.forEach((b, i) => {
    const y = i * rowH + rowH / 2
    if (names[i]) {
      labels.push(catLabel([-10, y - 7], b.label, 'end'), capLabel([-10, y + 11], names[i]!, 'end'))
    } else labels.push(catLabel([-10, y], b.label, 'end'))
    const c = b.value / f.glyph_value
    maxCount = Math.max(maxCount, Math.ceil(c - 1e-9))
    for (let j = 0; j < Math.ceil(c - 1e-9); j++) glyphs.push({ x: GLYPH / 2 + j * GLYPH, y, frac: Math.round(Math.min(1, c - j) * 1000) / 1000 })
  })
  const H = n * rowH
  paths.push({ d: line([0, 0], [0, H]), cls: 'axis' })
  // key: ⭐ = 2
  const key = { x: GLYPH / 2, y: H + 22, frac: 1 }
  glyphs.push(key)
  labels.push({ ...lbl([GLYPH + 6, key.y], `= ${tickText(f.glyph_value)}`, 'start', false), cls: 'lbl lbl-key' })
  paths.push({ d: poly([[-labelW - 14, H + 6], [Math.max(maxCount * GLYPH, 120), H + 6]], false), cls: 'key-rule' })
  const m = finish('bar_chart', paths, labels, [[-labelW - 14, 0], [maxCount * GLYPH, H + 36]], [], true)
  m.unit = GLYPH / f.glyph_value
  m.glyph = { text: f.glyph!, size: CHART.GLYPH_FONT, pitch: GLYPH, items: glyphs }
  m.data = dataRows(f, locale)
  return m
}

/** What a sighted reader can read off a bar chart / pictogram, one row per category. */
function dataRows(f: BarChartFigure, locale: Locale): NonNullable<FigModel['data']> {
  return {
    glyph: f.glyph,
    rows: f.bars.map((b) => ({
      label: b.label,
      name: nameOf(b, locale),
      value: localizePoint(tickText(b.value), locale),
      count: f.glyph ? localizePoint(tickText(Math.round((b.value / f.glyph_value) * 100) / 100), locale) : null,
    })),
  }
}

/** Point at `deg` degrees clockwise from 3 o'clock (screen: y down), radius r. */
const clock = (deg: number, r: number): Pt => [Math.cos(rad(deg)) * r, Math.sin(rad(deg)) * r]

function pieChartModel(f: PieChartFigure, locale: Locale): FigModel {
  const R = CHART.PIE_R
  const total = f.sectors.reduce((a, s) => a + s.value, 0)
  const paths: FigPath[] = []
  const labels: FigLabel[] = []
  let a = -90
  const caps: { at: Pt; text: string; anchor: FigLabel['anchor']; main: FigLabel }[] = []
  f.sectors.forEach((s, i) => {
    const sweep = (s.value / total) * 360
    const cls = `sec sec-${i % 8}`
    if (sweep >= 359.999) paths.push({ d: circlePath([0, 0], R), cls })
    else {
      const p0 = clock(a, R)
      const p1 = clock(a + sweep, R)
      paths.push({ d: `M 0 0 L ${f1(p0[0])} ${f1(p0[1])} A ${R} ${R} 0 ${sweep > 180 ? 1 : 0} 1 ${f1(p1[0])} ${f1(p1[1])} Z`, cls })
    }
    const b = a + sweep / 2
    const text = s.shown ? `${s.label} ${s.shown}` : s.label
    const cos = Math.cos(rad(b))
    const sin = Math.sin(rad(b))
    const anchor: FigLabel['anchor'] = cos > 0.3 ? 'start' : cos < -0.3 ? 'end' : 'middle'
    const at = clock(b, R + 15)
    if (anchor === 'middle') at[1] += sin > 0 ? 11 : -11
    paths.push({ d: line(clock(b, R * 0.7), clock(b, R + 7)), cls: 'leader' })
    const main: FigLabel = { ...lbl(at, text, anchor, false), cls: 'lbl lbl-sec' }
    labels.push(main)
    const nm = nameOf(s, locale)
    if (nm) caps.push({ at, text: nm, anchor, main })
    a += sweep
  })
  // labels on the same side never overlap: push them apart vertically (top to bottom)
  for (const side of ['start', 'end', 'middle'] as const) {
    const group = labels.filter((l) => l.anchor === side).sort((p, q) => p.y - q.y)
    for (let i = 1; i < group.length; i++) {
      const min = group[i - 1].y + CHART.CAT_FONT + 4 + (caps.some((c) => c.main === group[i - 1]) ? CAP_FONT + 2 : 0)
      if (group[i].y < min) group[i].y = Math.round(min * 10) / 10
    }
  }
  // the name under its sector's label (after the push, so it follows its label)
  for (const c of caps) labels.push(capLabel([c.main.x, c.main.y + CHART.CAT_FONT / 2 + CAP_FONT / 2 + 1], c.text, c.anchor))
  if (f.spinner) {
    // the spinner's pointer (an arrow from the centre, pointing up-right) and its pin
    paths.push({ d: poly([[-4, 6], [R * 0.42, -R * 0.42], [6, -4]]), cls: 'pointer' }, { d: circlePath([0, 0], 6), cls: 'pin' })
  }
  return finish('pie_chart', paths, labels, [[-R, -R], [R, R]], [], true)
}

// ---- coins (cycle 26): coins are circles (bigger for bigger values), notes rectangles
/** Coin radius by value (roughly real proportions) and note size; the row width before wrapping. */
export const COINS = {
  R: { 1: 15, 2: 17, 5: 19, 10: 18, 20: 20, 50: 22, 100: 21, 200: 23 } as Record<number, number>,
  NOTE_W: 78,
  NOTE_H: 42,
  GAP: 10,
  ROW_W: 300,
} as const
function coinClass(c: number): string {
  if (c >= 500) return `note note-${c / 100}`
  return c <= 5 ? 'coin coin-cu' : c <= 50 ? 'coin coin-au' : `coin coin-bi coin-${c / 100}e`
}
function coinsModel(f: CoinsFigure): FigModel {
  const size = (c: number): [number, number] => (c >= 500 ? [COINS.NOTE_W, COINS.NOTE_H] : [2 * COINS.R[c], 2 * COINS.R[c]])
  // flow left to right, wrapping into rows; each row centred vertically on its tallest item
  const rows: number[][] = [[]]
  let w = 0
  for (const c of f.items) {
    const [iw] = size(c)
    if (rows[rows.length - 1].length && w + COINS.GAP + iw > COINS.ROW_W) {
      rows.push([])
      w = 0
    }
    w += (rows[rows.length - 1].length ? COINS.GAP : 0) + iw
    rows[rows.length - 1].push(c)
  }
  const paths: FigPath[] = []
  const labels: FigLabel[] = []
  const extra: Pt[] = []
  let y = 0
  for (const row of rows) {
    const h = Math.max(...row.map((c) => size(c)[1]))
    const cy = y + h / 2
    let x = 0
    for (const c of row) {
      const [iw, ih] = size(c)
      const cx = x + iw / 2
      if (c >= 500) {
        const box: Pt[] = [[x, cy - ih / 2], [x + iw, cy - ih / 2], [x + iw, cy + ih / 2], [x, cy + ih / 2]]
        paths.push({ d: poly(box), cls: coinClass(c) }, { d: poly([[x + 5, cy - ih / 2 + 5], [x + iw - 5, cy - ih / 2 + 5], [x + iw - 5, cy + ih / 2 - 5], [x + 5, cy + ih / 2 - 5]]), cls: 'note-frame' })
        labels.push({ ...lbl([cx, cy], euroText(c), 'middle', false), cls: 'lbl lbl-note' })
      } else {
        const r = COINS.R[c]
        paths.push({ d: circlePath([cx, cy], r), cls: coinClass(c) })
        // 1 € and 2 € are two-coloured: an inner disc
        if (c >= 100) paths.push({ d: circlePath([cx, cy], r * 0.7), cls: 'coin-core' })
        labels.push({ ...lbl([cx, cy], euroText(c), 'middle', false), cls: 'lbl lbl-coin' })
      }
      extra.push([x, cy - ih / 2], [x + iw, cy + ih / 2])
      x += iw + COINS.GAP
    }
    y += h + COINS.GAP
  }
  return finish('coins', paths, labels, extra, [], true)
}

// ---- Venn diagram (cycle 30)
/**
 * Venn geometry: circle radius, centres, where each region's text goes (a point inside that region
 * and no other, checked by a test), where each set's name goes (outside every circle) and the
 * universal rectangle (half-width, top, bottom).
 */
export const VENN = {
  2: {
    R: 62,
    centres: [[-36, 0], [36, 0]] as Pt[],
    spots: { a: [-64, 0], ab: [0, 0], b: [64, 0], none: [-104, 70] } as Partial<Record<VennRegion, Pt>>,
    names: [[-78, -66], [78, -66]] as Pt[],
    box: { hw: 122, top: -84, bottom: 84 },
  },
  3: {
    R: 56,
    centres: [[-32, -22], [32, -22], [0, 30]] as Pt[],
    spots: { a: [-58, -36], b: [58, -36], c: [0, 62], ab: [0, -46], ac: [-31, 18], bc: [31, 18], abc: [0, -4], none: [-100, 92] } as Partial<Record<VennRegion, Pt>>,
    names: [[-82, -74], [82, -74], [74, 74]] as Pt[],
    box: { hw: 116, top: -96, bottom: 104 },
  },
} as const
/** Line height of a list of elements broken over lines inside a region. */
const VENN_LINE = 16
/** A region's text in lines that fit its room: a long list of elements breaks after its commas. */
export function vennLines(text: string, room = 46): string[] {
  if (textWidth(text) <= room || !text.includes(',')) return [text]
  const items = text.split(/,\s*/)
  const lines: string[] = []
  let cur = ''
  for (const it of items) {
    const next = cur ? `${cur}, ${it}` : it
    if (cur && textWidth(`${next},`) > room) {
      lines.push(`${cur},`)
      cur = it
    } else cur = next
  }
  if (cur) lines.push(cur)
  return lines
}
function vennModel(f: VennFigure): FigModel {
  const n = f.sets.length as 2 | 3
  const G = VENN[n]
  const paths: FigPath[] = []
  const labels: FigLabel[] = []
  const extra: Pt[] = []
  const b: Pt[] = [[-G.box.hw, G.box.top], [G.box.hw, G.box.top], [G.box.hw, G.box.bottom], [-G.box.hw, G.box.bottom]]
  paths.push({ d: poly(b), cls: 'venn-u' })
  extra.push(...b)
  labels.push({ ...lbl([-G.box.hw + 8, G.box.top + 13], f.universe, 'start', false), cls: 'lbl lbl-set' })
  G.centres.forEach((c, i) => {
    paths.push({ d: circlePath(c, G.R), cls: `venn-c venn-c${i}` })
    extra.push([c[0] - G.R, c[1] - G.R], [c[0] + G.R, c[1] + G.R])
  })
  f.sets.forEach((name, i) => labels.push({ ...lbl(G.names[i], name, 'middle', false), cls: 'lbl lbl-set' }))
  for (const key of VENN_REGIONS[n]) {
    const text = f.regions[key]
    const at = G.spots[key]
    if (text === undefined || !at) continue
    const unknown = isUnknownText(text)
    const lines = vennLines(text, key === 'none' ? 60 : 46)
    lines.forEach((ln, j) => {
      const y = at[1] + (j - (lines.length - 1) / 2) * VENN_LINE
      labels.push({ ...lbl([at[0], y], ln, 'middle', unknown), cls: unknown ? 'lbl lbl-x' : 'lbl' })
    })
  }
  const m = finish('venn', paths, labels, [], extra, true)
  // shaded regions (drawn by FigureView over the fills, under the outlines): inside the circles of
  // `inside`, outside those of `outside` (clip paths and a mask), a translucent fill and a hatch
  const idx = (k: VennRegion) => (k === 'none' ? [] : [...k].map((ch) => 'abc'.indexOf(ch)))
  m.venn = {
    box: [-G.box.hw, G.box.top, 2 * G.box.hw, G.box.bottom - G.box.top],
    circles: G.centres.map((c) => ({ cx: c[0], cy: c[1], r: G.R })),
    outlines: [poly(b), ...G.centres.map((c) => circlePath(c, G.R))],
    shaded: f.shaded.map((k) => ({ key: k, inside: idx(k), outside: G.centres.map((_, i) => i).filter((i) => !idx(k).includes(i)) })),
  }
  return m
}

// ---- clock (cycle 26)
/** Clock geometry: face radius, numbers' radius, hand lengths (share of the radius). */
export const CLOCK = { R: 84, NUM_R: 0.75, HOUR: 0.5, MINUTE: 0.82 } as const
/** Point at `deg` degrees clockwise from 12 o'clock, radius r (screen: y down). */
export const dial = (deg: number, r: number): Pt => [Math.sin(rad(deg)) * r, -Math.cos(rad(deg)) * r]
/** Hand angles in degrees clockwise from 12: the hour hand moves half a degree per minute. */
export function clockAngles(f: Pick<ClockFigure, 'hour' | 'minute'>): { hour: number; minute: number } {
  return { hour: ((f.hour % 12) * 30 + f.minute * 0.5) % 360, minute: f.minute * 6 }
}
function clockModel(f: ClockFigure): FigModel {
  const R = CLOCK.R
  const paths: FigPath[] = [
    { d: circlePath([0, 0], R), cls: 'clock-face' },
    { d: circlePath([0, 0], R), cls: 'clock-rim' },
  ]
  // 60 minute marks; every 5th (at a number) longer and bolder
  const small: string[] = []
  const big: string[] = []
  for (let i = 0; i < 60; i++) {
    const five = i % 5 === 0
    ;(five ? big : small).push(line(dial(i * 6, R - (five ? 11 : 6)), dial(i * 6, R - 2)))
  }
  paths.push({ d: small.join(' '), cls: 'clock-tick' }, { d: big.join(' '), cls: 'clock-tick clock-tick-5' })
  const labels: FigLabel[] = []
  for (let n = 1; n <= 12; n++) labels.push({ ...lbl(dial(n * 30, R * CLOCK.NUM_R), String(n), 'middle', false), cls: 'lbl lbl-clock' })
  // the hands: the hour hand short and wide, the minute hand long and thin (told apart by shape,
  // not colour); both with a short tail past the centre, like a real clock
  const a = clockAngles(f)
  paths.push(
    { d: line(dial(a.hour + 180, 10), dial(a.hour, R * CLOCK.HOUR)), cls: 'hand hand-hour' },
    { d: line(dial(a.minute + 180, 12), dial(a.minute, R * CLOCK.MINUTE)), cls: 'hand hand-minute' },
    { d: circlePath([0, 0], 5), cls: 'pin' },
  )
  return finish('clock', paths, labels, [[-R, -R], [R, R]], [], true)
}

function tableModel(f: TableFigure, locale: Locale): FigModel {
  const rows = f.rows.map((r) => [r.label, localizePoint(tickText(r.value), locale)])
  return {
    type: 'table',
    viewBox: '0 0 0 0',
    width: 0,
    height: 0,
    paths: [],
    labels: rows.flat().map((t) => ({ x: 0, y: 0, text: t, anchor: 'start' as const, cls: 'lbl' })),
    outline: [],
    table: { rows, ...(f.rows.some((r) => r.name) ? { names: f.rows.map((r) => nameOf(r, locale)) } : {}) },
  }
}

function ruffiniModel(f: RuffiniFigure): FigModel {
  return {
    type: 'ruffini',
    viewBox: '0 0 0 0',
    width: 0,
    height: 0,
    paths: [],
    labels: [],
    outline: [],
    ruffini: { root: String(f.root).replace('-', '−'), rows: f.rows },
  }
}

/** Render model of a figure, labels in the locale's decimal notation; null = draw nothing. `mini`: one of several small graphs; `paper`: a printed worksheet. */
export function figureModel(raw: unknown, locale: Locale = 'en', mini = false, paper = false): FigModel | null {
  const f = toFigure(raw)
  if (!f) return null
  if (f.type === 'table') return tableModel(f, locale)
  if (f.type === 'ruffini') return ruffiniModel(f)
  if (f.type === 'graphs') {
    const graphs = f.graphs.map((figure, i) => ({ name: GRAPH_NAMES[i], figure }))
    return { type: 'graphs', viewBox: '0 0 0 0', width: 0, height: 0, paths: [], labels: [], outline: [], graphs }
  }
  const m =
    f.type === 'venn'
      ? vennModel(f)
      : f.type === 'clock'
      ? clockModel(f)
      : f.type === 'coins'
        ? coinsModel(f)
      : f.type === 'bar_chart'
      ? barChartModel(f, locale)
      : f.type === 'pie_chart'
        ? pieChartModel(f, locale)
        : f.type === 'rect'
      ? rectModel(f)
      : f.type === 'triangle'
        ? triangleModel(f)
        : f.type === 'circle'
          ? circleModel(f)
          : f.type === 'angles'
            ? anglesModel(f)
            : f.type === 'cuboid'
              ? cuboidModel(f)
              : f.type === 'graph'
                ? graphModel(f, mini, paper)
                : lshapeModel(f)
  for (const l of m.labels) l.text = localizePoint(l.text, locale)
  return m
}

/**
 * Decimals in the locale's notation; a coordinate pair with a decimal comma gets `;` between its
 * numbers so "(1,5; 3)" never reads as three numbers.
 */
export function localizePoint(text: string, locale: Locale): string {
  const out = localizeDecimals(text, locale)
  return out !== text && /^\(.*\)$/.test(out) && /\d,\d/.test(out) ? out.replace(/, /g, '; ') : out
}

/** Degree of a polynomial (trailing zero coefficients ignored). */
export function polyDegree(poly: number[]): number {
  let d = poly.length - 1
  while (d > 0 && Math.abs(poly[d]) < 1e-12) d--
  return d
}

/** A coefficient as text: whole, a simple fraction (2/3) when it is one, else 2 decimals. */
function coefText(c: number): string {
  const a = Math.abs(c)
  if (Math.abs(a - Math.round(a)) < 1e-9) return String(Math.round(a))
  for (let q = 2; q <= 12; q++) {
    const p = Math.round(a * q)
    if (Math.abs(a - p / q) < 1e-9) return `${p}/${q}`
  }
  return String(Math.round(a * 100) / 100)
}

/** The function of a graph as written in the questions: "x² − 4x + 3", "2/3x + 1", "−x³". */
export function polyText(poly: number[]): string {
  const terms: string[] = []
  for (let i = polyDegree(poly); i >= 0; i--) {
    const c = poly[i]
    if (Math.abs(c) < 1e-12 && !(i === 0 && terms.length === 0)) continue
    const k = coefText(c)
    const xs = i === 0 ? '' : i === 1 ? 'x' : `x${i === 2 ? '²' : '³'}`
    const body = i > 0 && k === '1' ? xs : `${k}${xs}`
    if (terms.length === 0) terms.push(c < 0 ? `−${body}` : body)
    else terms.push(c < 0 ? `− ${body}` : `+ ${body}`)
  }
  return terms.join(' ')
}

// ---------------------------------------------------------------- spoken description
/** A point's name rather than its coordinates: `A`, `B′`, `P1`. */
const isPointName = (s: string) => /^\p{Lu}[′'″\d]*$/u.test(s.trim())
export type Translate = (key: string, params?: Record<string, string | number>) => string

/** "🚌 50%", "🚗 90°": the texts printed on a chart, in drawing order (never the asked sector's). */
function shownParts(items: ChartItem[], t: Translate, locale: Locale): string[] {
  return items
    .filter((it) => it.shown)
    .map((it) => {
      const shown = localizeDecimals(it.shown!, locale)
      return isUnknownText(shown) ? t('figure.valueUnknown', { name: it.label, mark: shown }) : t('figure.valueOf', { name: it.label, v: shown })
    })
}

/** Well-known fractions of a circle, as message keys. */
const SECTOR_FRACTIONS: [number, number, string][] = [[1, 2, 'sizeHalf'], [1, 3, 'sizeThird'], [2, 3, 'sizeTwoThirds'], [1, 4, 'sizeQuarter'], [3, 4, 'sizeThreeQuarters']]
/** "🚶 a quarter": each sector's size as drawn (a fraction word or about N percent); sectors with a printed text are skipped. */
function sectorSizes(f: PieChartFigure, t: Translate, locale: Locale): string[] {
  const total = f.sectors.reduce((a, s) => a + s.value, 0)
  return f.sectors
    .filter((s) => !s.shown)
    .map((s) => {
      const frac = s.value / total
      const known = SECTOR_FRACTIONS.find(([a, b]) => Math.abs(frac - a / b) < 0.004)
      const size = known ? t(`figure.${known[2]}`) : t('figure.sizePercent', { n: Math.round(frac * 100) })
      return t('figure.sectorSize', { name: itemText(s, locale), size })
    })
}

/** "A and B" / "A, B and C" with the language's own "and" (cycle 30). */
function listText(names: string[], t: Translate): string {
  if (names.length < 3) return t('figure.vennBoth', { a: names[0], b: names[1] ?? '' })
  return `${names.slice(0, -2).join(', ')}, ${t('figure.vennBoth', { a: names[names.length - 2], b: names[names.length - 1] })}`
}
/** A Venn region's name as the API words it: "only A", "A and B" (two sets), "A and B only", "all three", "outside both". */
export function vennRegionName(k: VennRegion, sets: string[], t: Translate): string {
  const n = sets.length
  const nm = (ch: string) => sets['abc'.indexOf(ch)]
  if (k === 'none') return t(n === 3 ? 'figure.vennNone3' : 'figure.vennNone2')
  if (k.length === 1) return t('figure.vennOnly', { a: nm(k) })
  if (k.length === 3) return t('figure.vennAll')
  return t(n === 2 ? 'figure.vennBoth' : 'figure.vennTwo', { a: nm(k[0]), b: nm(k[1]) })
}

/** aria-label of a figure ("Rectangle: width 8 cm, height 5 cm. The outline is highlighted."). */
export function figureLabel(raw: unknown, t: Translate, locale: Locale = 'en'): string {
  const f = toFigure(raw)
  if (!f) return ''
  const v = (s: string) => localizeDecimals(s, locale)
  const parts: string[] = []
  let name: string
  switch (f.type) {
    case 'rect':
      name = t(f.equal_sides ? 'figure.square' : 'figure.rect')
      if (f.labels?.w) parts.push(t(f.equal_sides ? 'figure.side' : 'figure.width', { v: v(f.labels.w) }))
      if (f.labels?.h) parts.push(t('figure.height', { v: v(f.labels.h) }))
      if (f.wall) parts.push(t('figure.wall'))
      break
    case 'triangle':
      name = t(f.right_angle ? 'figure.rightTriangle' : 'figure.triangle')
      for (const k of ['AB', 'BC', 'CA'] as const) if (f.labels?.[k]) parts.push(t('figure.sideNamed', { side: k, v: v(f.labels[k]!) }))
      if (f.height) parts.push(f.labels?.h ? t('figure.heightDrawn', { v: v(f.labels.h) }) : t('figure.heightLine'))
      if (f.right_angle) parts.push(t('figure.rightAngleAt', { p: f.right_angle }))
      for (const k of ['A', 'B', 'C'] as const) if (f.angles?.[k]) parts.push(t('figure.angleAt', { p: k, v: v(f.angles[k]!) }))
      if (f.equal_sides && f.equal_sides.length >= 2) parts.push(t('figure.equalSides', { a: f.equal_sides[0], b: f.equal_sides[1] }))
      if (f.exterior) parts.push(t('figure.exteriorAngle', { p: f.exterior.at, v: v(f.exterior.label) }))
      break
    case 'circle':
      name = t('figure.circle')
      if (f.labels?.r) parts.push(t('figure.radius', { v: v(f.labels.r) }))
      else if (f.labels?.d) parts.push(t('figure.diameter', { v: v(f.labels.d) }))
      break
    case 'cuboid': {
      const cube = f.l === f.w && f.w === f.h
      name = t(cube ? 'figure.cube' : 'figure.cuboid')
      if (f.labels?.l) parts.push(t(cube ? 'figure.edge' : 'figure.length', { v: v(f.labels.l) }))
      if (f.labels?.w) parts.push(t('figure.depth', { v: v(f.labels.w) }))
      if (f.labels?.h) parts.push(t('figure.height', { v: v(f.labels.h) }))
      break
    }
    case 'graph': {
      name = t('figure.graph')
      const n = (x: number) => v(tickText(x))
      parts.push(t('figure.graphWindow', { x0: n(f.x_range[0]), x1: n(f.x_range[1]), y0: n(f.y_range[0]), y1: n(f.y_range[1]) }))
      if (f.poly) {
        const kind = polyDegree(f.poly)
        // The kind of curve only, never its equation: graph questions ask for the slope, the
        // intercept or a value read off the curve, and sighted learners do not see the equation
        // either (cycle 20 audit). The question text carries the function when it is given.
        parts.push(t(kind <= 1 ? 'figure.graphLine' : kind === 2 ? 'figure.graphParabola' : 'figure.graphCubic'))
      }
      // a curve to be recognised (cycle 48): its whole points, read off the grid as a sighted player
      // does; whether it rises, falls or opens upwards is left to the player
      if (f.poly && isCurveToRead(f)) {
        const pts: string[] = []
        for (let x = f.x_range[0]; x <= f.x_range[1]; x++) {
          const y = polyAt(f.poly, x)
          if (y >= f.y_range[0] && y <= f.y_range[1]) pts.push(localizePoint(`(${tickText(x)}, ${tickText(y)})`, locale))
        }
        parts.push(t('figure.graphThrough', { list: pts.join(', ') }))
      }
      // sampled curves (cycle 28): only the shape as drawn, rising or falling (first vs last
      // point) — never a value read off the curve (reading it is the task)
      for (const c of f.curves ?? []) {
        // a straight line (cycle 29: the second graph of an area between two curves) is a line
        if (isStraight(c.points)) {
          parts.push(t('figure.graphLine'))
          continue
        }
        const turn = curveTurn(c.points, f.y_range)
        if (turn) {
          parts.push(t(turn === 'min' ? 'figure.graphCurveFallsRises' : 'figure.graphCurveRisesFalls'))
          continue
        }
        const a = c.points[0][1]
        const b = c.points[c.points.length - 1][1]
        parts.push(t(b > a ? 'figure.graphCurveRising' : b < a ? 'figure.graphCurveFalling' : 'figure.graphCurveFlat'))
      }
      // shaded regions (cycle 29): where they are, as drawn — never the area (it is the answer)
      if (!f.borders?.length) for (const a of f.areas ?? []) parts.push(t('figure.graphArea', { a: n(a.from), b: n(a.to) }))
      // a point named by a letter (A, A′; cycle 26) also gets its coordinates: a sighted player
      // reads them off the numbered grid
      const xy = (x: number, y: number) => localizePoint(`(${tickText(x)}, ${tickText(y)})`, locale)
      // half-planes (cycle 49): two points of each border, whether it is solid or dashed, and the corners
      // of the shaded part as drawn — never the inequality
      for (const b of f.borders ?? []) {
        const [p, q] = borderPoints(b, f.x_range, f.y_range)
        parts.push(t(b.dashed ? 'figure.graphBorderDashed' : 'figure.graphBorderSolid', { a: xy(p[0], p[1]), b: xy(q[0], q[1]) }))
      }
      if (f.borders?.length) {
        const r1 = (v: number) => Math.round(v * 10) / 10
        for (const a of f.areas ?? []) parts.push(t('figure.graphShaded', { list: a.points.map((p) => xy(r1(p[0]), r1(p[1]))).join(', ') }))
      }
      const named = (name: string, x: number, y: number) => (isPointName(name) ? `${name} ${xy(x, y)}` : localizePoint(name, locale))
      if (f.points.length) parts.push(t('figure.graphPoints', { list: f.points.map((p) => (p.label ? named(p.label, p.x, p.y) : xy(p.x, p.y))).join(', ') }))
      for (const sh of f.shapes ?? []) {
        const list = sh.points.map((q, i) => (sh.labels[i] ? `${sh.labels[i]} ${xy(q[0], q[1])}` : xy(q[0], q[1]))).join(', ')
        parts.push(t(sh.points.length === 3 ? 'figure.gridTriangle' : 'figure.gridShape', { list }))
      }
      // circles and vectors (cycle 27, docs/API.md): what is drawn, as a sighted player reads it
      // off the grid — each circle's centre and radius, each arrow's name, tail and tip. Never a
      // computed value (a length, the components, a sum, a dot product).
      for (const c of f.circles ?? []) {
        const centre = xy(c.cx, c.cy)
        parts.push(t('figure.gridCircle', { c: centre, r: n(c.r) }))
      }
      for (const vec of f.vectors ?? []) {
        const p = { name: vec.label ?? '', a: xy(vec.from[0], vec.from[1]), b: xy(vec.to[0], vec.to[1]) }
        parts.push(t(vec.label ? 'figure.gridVectorNamed' : 'figure.gridVector', p))
      }
      for (const ln of f.lines ?? []) parts.push(t('figure.gridLine', { eq: ln.label ?? (ln.x != null ? `x = ${tickText(ln.x)}` : `y = ${tickText(ln.y!)}`) }))
      if (f.tangent_at != null) parts.push(t('figure.graphTangent', { a: n(f.tangent_at) }))
      break
    }
    // Clock (cycle 26): where the hands point, as a sighted player sees them (WCAG 1.1.1 parity),
    // never the time itself (reading it is the task) nor a time computed from it.
    case 'clock': {
      name = t('figure.clock')
      parts.push(t('figure.clockFace'))
      const next = (f.hour % 12) + 1
      parts.push(f.minute === 0 ? t('figure.hourHandAt', { n: f.hour }) : t('figure.hourHandBetween', { a: f.hour, b: next }))
      const at = Math.floor(f.minute / 5) || 12
      const k = f.minute % 5
      parts.push(k === 0 ? t('figure.minuteHandAt', { n: at }) : t(k === 1 ? 'figure.minuteHandPast1' : 'figure.minuteHandPast', { n: at, k }))
      break
    }
    // Coins (cycle 26): every coin and note as drawn, grouped; never the total (adding is the task).
    case 'coins': {
      name = t('figure.coins')
      const groups: [number, number][] = []
      for (const c of f.items) {
        const g = groups.find((x) => x[0] === c)
        if (g) g[1]++
        else groups.push([c, 1])
      }
      for (const [c, n] of groups) {
        const value = c >= 100 ? t(c === 100 ? 'figure.euro1' : 'figure.euros', { n: c / 100 }) : t(c === 1 ? 'figure.cent1' : 'figure.cents', { n: c })
        const kind = c >= 500 ? 'note' : 'coin'
        parts.push(t(n === 1 ? `figure.${kind}1` : `figure.${kind}N`, { n, v: value }))
      }
      break
    }
    case 'lshape':
      name = t('figure.lshape')
      for (const k of L_EDGES) if (f.labels?.[k]) parts.push(t(`figure.edge_${k}`, { v: v(f.labels[k]!) }))
      break
    // Statistics (cycle 24/25): what the chart is, its categories (with their names), the scale
    // as labelled, and what a sighted reader can read off the drawing: sector sizes (WCAG 1.1.1).
    // Bar heights and pictogram counts are in the figure's hidden data table (FigureView). Never
    // anything the drawing does not show (no computed answers, no equations).
    case 'bar_chart': {
      name = t(f.glyph ? 'figure.pictogram' : 'figure.barChart')
      parts.push(t('figure.categories', { names: f.bars.map((b) => itemText(b, locale)).join(', ') }))
      if (f.glyph) parts.push(t('figure.glyphKey', { glyph: f.glyph, v: v(tickText(f.glyph_value)) }))
      else parts.push(t('figure.scale', { max: v(tickText(f.max)), step: v(tickText(labelledStep(f))) }))
      break
    }
    case 'pie_chart': {
      name = t(f.spinner ? 'figure.spinner' : 'figure.pieChart')
      parts.push(t('figure.sectors', { names: f.sectors.map((b) => itemText(b, locale)).join(', ') }))
      const equal = f.sectors.length > 1 && f.sectors.every((x) => Math.abs(x.value - f.sectors[0].value) < 1e-9)
      if (equal) parts.push(t('figure.equalSectors'))
      else parts.push(...sectorSizes(f, t, locale))
      parts.push(...shownParts(f.sectors, t, locale))
      break
    }
    // Venn diagram (cycle 30): the sets, the universal set, and every written region as drawn —
    // a count, a list of elements or the asked "?" (WCAG 1.1.1 parity), never the answer.
    case 'venn': {
      const n = f.sets.length as 2 | 3
      name = t('figure.venn', { sets: listText(f.sets, t) })
      parts.push(t('figure.vennUniverse', { u: f.universe }))
      for (const key of VENN_REGIONS[n]) {
        const text = f.regions[key]
        if (text === undefined) continue
        const val = text.trim() === '?' ? t('figure.vennAsked') : v(text)
        parts.push(`${vennRegionName(key, f.sets, t)}: ${val}`)
      }
      if (f.shaded.length) parts.push(t('figure.vennShaded', { list: f.shaded.map((k) => vennRegionName(k, f.sets, t)).join(', ') }))
      break
    }
    case 'graphs':
      name = t('figure.graphs')
      f.graphs.forEach((g, i) => parts.push(`${t('figure.graphNamed', { name: GRAPH_NAMES[i] })}: ${figureLabel(g, t, locale)}`))
      break
    case 'ruffini':
      name = t('figure.ruffini')
      parts.push(t('figure.ruffiniRoot', { v: v(String(f.root).replace('-', '−')) }))
      break
    case 'table': {
      name = t('figure.table')
      parts.push(t('figure.tableSize', { rows: f.rows.length }))
      break
    }
    case 'angles': {
      const x = f.unknown ?? 'x'
      name = t(`figure.angles_${f.kind}`)
      if (f.kind === 'triangle') {
        parts.push(t('figure.angleAt', { p: 'A', v: deg(f.known[0]) }), t('figure.angleAt', { p: 'B', v: deg(f.known[1]) }), t('figure.angleAt', { p: 'C', v: x }))
      } else if (f.kind === 'vertical') {
        parts.push(t('figure.oneAngle', { v: deg(f.known[0]) }), t(f.position === 'adjacent' ? 'figure.adjacent' : 'figure.opposite', { x }))
      } else {
        parts.push(t('figure.knownAngles', { list: f.known.map(deg).join(', ') }), t('figure.unknownAngle', { x }))
      }
      break
    }
  }
  const hlText =
    'highlight' in f && f.highlight === 'area' ? t('figure.areaShaded') : 'highlight' in f && f.highlight === 'perimeter' ? t('figure.outlineBold') : ''
  return t('figure.label', { name, parts: parts.join(', ') || '—' }) + (hlText ? ` ${hlText}` : '')
}
