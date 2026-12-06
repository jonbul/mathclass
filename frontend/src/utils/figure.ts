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
}
export type Vertex = 'A' | 'B' | 'C'
export interface TriangleFigure {
  type: 'triangle'
  points: [[number, number], [number, number], [number, number]]
  right_angle?: Vertex | null
  height?: boolean
  highlight?: Highlight | null
  labels?: Labels<'AB' | 'BC' | 'CA' | 'h'>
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
export type Figure = RectFigure | TriangleFigure | CircleFigure | AnglesFigure | CuboidFigure | LShapeFigure
export const FIGURE_TYPES = ['rect', 'triangle', 'circle', 'angles', 'cuboid', 'lshape'] as const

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
      return { type: 'rect', w: raw.w, h: raw.h, equal_sides: raw.equal_sides === true, highlight: hl(raw.highlight), labels: labelsOf(raw.labels, ['w', 'h']) }
    case 'triangle': {
      const p = raw.points
      if (!Array.isArray(p) || p.length !== 3) return null
      if (!p.every((q) => Array.isArray(q) && q.length >= 2 && fin(q[0]) && fin(q[1]))) return null
      const pts = p.map((q) => [q[0], q[1]] as [number, number]) as TriangleFigure['points']
      // non-degenerate (twice the signed area)
      const area2 = (pts[1][0] - pts[0][0]) * (pts[2][1] - pts[0][1]) - (pts[2][0] - pts[0][0]) * (pts[1][1] - pts[0][1])
      if (Math.abs(area2) < 1e-9) return null
      const ra = raw.right_angle
      return {
        type: 'triangle',
        points: pts,
        right_angle: ra === 'A' || ra === 'B' || ra === 'C' ? ra : null,
        height: raw.height === true,
        highlight: hl(raw.highlight),
        labels: labelsOf(raw.labels, ['AB', 'BC', 'CA', 'h']),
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
    default:
      return null
  }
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
}

/** Label font size (units) and an upper bound of one character's width at that size. */
export const FONT = 14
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
export const textWidth = (s: string) => [...s].length * CHAR_W

const isX = (s: string) => /^[a-zA-Z]$/.test(s.trim())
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

function finish(type: Figure['type'], paths: FigPath[], labels: FigLabel[], outline: Pt[], extra: Pt[] = []): FigModel {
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
  for (const p of paths) {
    const nums = p.d.match(/-?\d+(?:\.\d+)?/g)?.map(Number) ?? []
    // only M/L paths carry plain point lists; arcs add their end points (radius flags are small)
    if (!/[AC]/.test(p.d)) for (let i = 0; i + 1 < nums.length; i += 2) take(nums[i], nums[i + 1])
  }
  for (const l of labels) {
    const w = textWidth(l.text)
    const left = l.anchor === 'start' ? l.x : l.anchor === 'end' ? l.x - w : l.x - w / 2
    take(left, l.y - FONT / 2 - 2)
    take(left + w, l.y + FONT / 2 + 2)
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
  const labels: FigLabel[] = []
  // equal-side ticks stick out 6 units: keep the labels clear of them
  const extra = f.equal_sides ? 5 : 0
  if (f.labels?.w) labels.push(edgeLabel(A, B, [0, 1], f.labels.w, extra))
  if (f.labels?.h) labels.push(edgeLabel(D, A, [-1, 0], f.labels.h, extra))
  return finish('rect', paths, labels, pts)
}

// ---- triangle
function triangleModel(f: TriangleFigure): FigModel {
  const xs = f.points.map((p) => p[0])
  const ys = f.points.map((p) => p[1])
  const minX = Math.min(...xs)
  const maxY = Math.max(...ys)
  const k = fit(Math.max(...xs) - minX || 1, maxY - Math.min(...ys) || 1)
  // y axis up in the data → down on screen
  const P = f.points.map((p) => [(p[0] - minX) * k, (maxY - p[1]) * k] as Pt)
  const [A, B, C] = P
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
  return finish('triangle', paths, labels, P)
}

/** Box of a label's text (upper bounds, see CHAR_W) grown by `m` on every side. */
export function labelBox(l: FigLabel, m = 0): [number, number, number, number] {
  const w = textWidth(l.text)
  const left = l.anchor === 'start' ? l.x : l.anchor === 'end' ? l.x - w : l.x - w / 2
  return [left - m, l.y - FONT / 2 - m, left + w + m, l.y + FONT / 2 + m]
}
const boxesOverlap = (a: number[], b: number[]) => a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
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
function sector(o: Pt, a0: number, a1: number, text: string, unknown: boolean, paths: FigPath[], labels: FigLabel[], r = ARC_R, maxR = Infinity) {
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
  if (lr + FONT / 2 > maxR) labels.push(lbl(polar(bis + 180, FONT + 4, o), text, 'middle', unknown))
  else labels.push(lbl(polar(bis, lr, o), text, 'middle', unknown))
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
    const dirDeg = (p: Pt, q: Pt) => (Math.atan2(-(q[1] - p[1]), q[0] - p[0]) * 180) / Math.PI
    const norm = (d: number) => ((d % 360) + 360) % 360
    // sectors measured counter-clockwise inside the triangle
    // how far a label may go along each bisector before it meets the opposite side
    const reach = (p: Pt, q: Pt, r: Pt) => {
      const d = unit(add(unit(sub(q, p)), unit(sub(r, p))))
      const e = sub(r, q)
      const den = d[0] * e[1] - d[1] * e[0]
      return Math.abs(den) < 1e-9 ? Infinity : ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / den - 4
    }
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

/** Render model of a figure, labels in the locale's decimal notation; null = draw nothing. */
export function figureModel(raw: unknown, locale: Locale = 'en'): FigModel | null {
  const f = toFigure(raw)
  if (!f) return null
  const m =
    f.type === 'rect'
      ? rectModel(f)
      : f.type === 'triangle'
        ? triangleModel(f)
        : f.type === 'circle'
          ? circleModel(f)
          : f.type === 'angles'
            ? anglesModel(f)
            : f.type === 'cuboid'
              ? cuboidModel(f)
              : lshapeModel(f)
  for (const l of m.labels) l.text = localizeDecimals(l.text, locale)
  return m
}

// ---------------------------------------------------------------- spoken description
export type Translate = (key: string, params?: Record<string, string | number>) => string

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
      break
    case 'triangle':
      name = t(f.right_angle ? 'figure.rightTriangle' : 'figure.triangle')
      for (const k of ['AB', 'BC', 'CA'] as const) if (f.labels?.[k]) parts.push(t('figure.sideNamed', { side: k, v: v(f.labels[k]!) }))
      if (f.height) parts.push(f.labels?.h ? t('figure.heightDrawn', { v: v(f.labels.h) }) : t('figure.heightLine'))
      if (f.right_angle) parts.push(t('figure.rightAngleAt', { p: f.right_angle }))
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
    case 'lshape':
      name = t('figure.lshape')
      for (const k of L_EDGES) if (f.labels?.[k]) parts.push(t(`figure.edge_${k}`, { v: v(f.labels[k]!) }))
      break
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
