/// <reference types="node" />
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { applyLocale, i18n } from '@/i18n'
import type { Locale } from '@/api/types'
import {
  FONT,
  MAX_TICKS,
  curveRuns,
  figureLabel,
  figureModel,
  labelBox,
  polyAt,
  polyText,
  segmentHitsBox,
  tangentLine,
  textWidth,
  tickText,
  toFigure,
  type FigLabel,
  type FigModel,
} from '@/utils/figure'
import { parseMath, spokenMath } from '@/utils/math'
import { inputHintKey, inputMode, keypadLayout, negativesPossible } from '@/utils/answer'
import FigureView from '@/components/FigureView.vue'
import MathText from '@/components/MathText.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const LOCALES: Locale[] = ['en', 'es', 'eu', 'ca', 'gl']
const MSGS = { en, es, eu, ca, gl } as unknown as Record<Locale, Record<string, Record<string, string>>>

// The documented example (docs/API.md "Figures" → graph) and the shapes the skills send.
const DOC_GRAPH = { type: 'graph', x_range: [-2, 6], y_range: [-2, 8], x_step: 1, y_step: 2, poly: [3, -4, 1], points: [{ x: 3, y: 0, label: '(3, 0)' }], tangent_at: 3 }
const LINE_2PTS = { type: 'graph', x_range: [-5, 5], y_range: [-6, 6], x_step: 1, y_step: 1, poly: [1, 2 / 3], points: [{ x: -3, y: -1, label: '(−3, −1)' }, { x: 3, y: 3, label: '(3, 3)' }] }
const LINE_NEG = { type: 'graph', x_range: [-4, 4], y_range: [-5, 5], x_step: 1, y_step: 1, poly: [2, -1.5], points: [{ x: -2, y: 5, label: '(−2, 5)' }, { x: 2, y: -1, label: '(2, −1)' }] }
const TANGENT_HI = { type: 'graph', x_range: [-1, 5], y_range: [-4, 10], x_step: 1, y_step: 2, poly: [3, -4, 1], points: [{ x: 4, y: 3, label: '(4, 3)' }], tangent_at: 4 }
const CUBIC = { type: 'graph', x_range: [-1, 4], y_range: [-2, 8], x_step: 1, y_step: 2, poly: [0, 12, -9, 2], points: [{ x: 1, y: 5, label: '(1, 5)' }, { x: 2, y: 4, label: '(2, 4)' }], tangent_at: 2 }
const STEEP = { type: 'graph', x_range: [-6, 6], y_range: [-3, 9], x_step: 1, y_step: 1, poly: [-2, 0, 1], points: [], tangent_at: -1 }
const QUADRANT = { type: 'graph', x_range: [0, 10], y_range: [0, 20], x_step: 1, y_step: 2, poly: [1, 1.5], points: [{ x: 2, y: 4, label: '(2, 4)' }, { x: 8, y: 13, label: '(8, 13)' }] }
const GRAPHS = { DOC_GRAPH, LINE_2PTS, LINE_NEG, TANGENT_HI, CUBIC, STEEP, QUADRANT }

// World 10 triangles: the documented example and the sine/cosine-rule shape.
const TRIG_DOC = { type: 'triangle', points: [[0, 0], [4, 0], [4, 3]], right_angle: 'B', height: false, labels: { AB: '4 cm', BC: '3 cm', CA: '5 cm' }, angles: { A: 'θ' } }
const TRIG_SIDE = { type: 'triangle', points: [[0, 0], [10, 0], [10, 7]], right_angle: 'B', height: false, labels: { CA: '12.2 cm', BC: 'x' }, angles: { A: '35°' } }
const TRIG_ANGLE = { type: 'triangle', points: [[0, 0], [7, 0], [7, 5]], right_angle: 'B', height: false, labels: { AB: '7 cm', BC: '5 cm' }, angles: { A: 'x' } }
const SINE_RULE = { type: 'triangle', points: [[0, 0], [9, 0], [3.2, 4.6]], right_angle: null, height: false, labels: { AB: '9 cm', BC: 'x', CA: '5.6 cm' }, angles: { A: '55°', B: '33°' } }
const COS_RULE_OBTUSE = { type: 'triangle', points: [[0, 0], [12, 0], [4.5, 2.1]], right_angle: null, height: false, labels: { AB: 'x', BC: '7.8 cm', CA: '5 cm' }, angles: { C: '120°' } }

const m = (f: unknown, locale: Locale = 'en') => figureModel(f, locale) as FigModel
const vb = (mm: FigModel) => mm.viewBox.split(' ').map(Number)
const tr = (k: string, p?: Record<string, unknown>) => i18n.global.t(k, (p ?? {}) as Record<string, string>)
/** Points of an M/L path (possibly several runs). */
const pts = (d: string) => {
  const n = d.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
  const out: [number, number][] = []
  for (let i = 0; i + 1 < n.length; i += 2) out.push([n[i], n[i + 1]])
  return out
}
const path = (mm: FigModel, cls: string) => mm.paths.find((p) => p.cls === cls)
const overlaps = (a: number[], b: number[]) => a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
function labelClashes(ls: FigLabel[]): string[] {
  const out: string[] = []
  for (let i = 0; i < ls.length; i++) for (let j = i + 1; j < ls.length; j++) if (overlaps(labelBox(ls[i]), labelBox(ls[j]))) out.push(`${ls[i].text} × ${ls[j].text}`)
  return out
}
/** Drawing space → data space. */
const toData = (mm: FigModel, p: [number, number]) => [(p[0] - mm.frame!.x0) / mm.frame!.kx, (mm.frame!.y0 - p[1]) / mm.frame!.ky]

// ---------------------------------------------------------------- graph JSON
describe('graph figure JSON', () => {
  it('accepts the documented example with exactly the documented fields', () => {
    expect(toFigure(DOC_GRAPH)).toEqual({ type: 'graph', x_range: [-2, 6], y_range: [-2, 8], x_step: 1, y_step: 2, poly: [3, -4, 1], points: [{ x: 3, y: 0, label: '(3, 0)' }], tangent_at: 3 })
    for (const [n, g] of Object.entries(GRAPHS)) expect(toFigure(g)?.type, n).toBe('graph')
  })

  it('ignores unknown fields (top level, in points) and optional parts that are absent', () => {
    const f = toFigure({ ...DOC_GRAPH, colour: 'red', grid: false, points: [{ x: 3, y: 0, label: '(3, 0)', size: 9, shape: 'star' }], future: { a: 1 } })
    expect(f).toEqual(toFigure(DOC_GRAPH))
    // a bare window: axes only (no curve, no points, no tangent), default steps
    expect(toFigure({ type: 'graph', x_range: [-3, 3], y_range: [-3, 3] })).toEqual({ type: 'graph', x_range: [-3, 3], y_range: [-3, 3], x_step: 1, y_step: 1, points: [] })
    // a tangent needs a curve; a tangent outside the window is dropped
    expect(toFigure({ type: 'graph', x_range: [-3, 3], y_range: [-3, 3], tangent_at: 1 })).not.toHaveProperty('tangent_at')
    expect(toFigure({ ...DOC_GRAPH, tangent_at: 9 })).not.toHaveProperty('tangent_at')
    // a broken curve is drawn as no curve, not as an error
    for (const poly of [[1], [1, 2, 3, 4, 5], [1, 'x'], 'x^2', [NaN, 1]]) expect(toFigure({ ...DOC_GRAPH, poly }), JSON.stringify(poly)).not.toHaveProperty('poly')
    // dots outside the window or without numbers are left out; empty labels are dropped
    const g = toFigure({ ...DOC_GRAPH, points: [{ x: 30, y: 0 }, { x: 1, y: '2' }, { x: 1, y: 0, label: '  ' }, null] })
    expect(g).toMatchObject({ points: [{ x: 1, y: 0 }] })
  })

  it('broken windows give null (draw nothing, no error)', () => {
    for (const bad of [
      { type: 'graph' },
      { type: 'graph', x_range: [5, -5], y_range: [-1, 1] },
      { type: 'graph', x_range: [0, 0], y_range: [-1, 1] },
      { type: 'graph', x_range: [-1, 1] },
      { type: 'graph', x_range: '[-1, 1]', y_range: [-1, 1] },
      { type: 'graph', x_range: [-1, Infinity], y_range: [-1, 1] },
    ]) {
      expect(toFigure(bad), JSON.stringify(bad)).toBeNull()
      expect(figureModel(bad)).toBeNull()
      expect(figureLabel(bad, (k) => k)).toBe('')
    }
  })

  it('a step that would crowd the axis is coarsened (at most MAX_TICKS ticks)', () => {
    const f = toFigure({ type: 'graph', x_range: [-50, 50], y_range: [-10, 10], x_step: 1, y_step: -3 })!
    expect(f).toMatchObject({ x_step: 8, y_step: 2 })
    expect(100 / (f as { x_step: number }).x_step).toBeLessThanOrEqual(MAX_TICKS)
  })
})

// ---------------------------------------------------------------- graph geometry
describe('graph geometry', () => {
  it('polynomial helpers: value, tangent line, text', () => {
    expect(polyAt([3, -4, 1], 3)).toBe(0)
    expect(polyAt([0, 12, -9, 2], 2)).toBe(4)
    // y = x² − 4x + 3 at x = 3: slope 2, through (3, 0) → y = 2x − 6
    expect(tangentLine([3, -4, 1], 3)).toEqual([-6, 2])
    expect(tangentLine([3, -4, 1], 2)).toEqual([-1, 0])
    expect(polyText([3, -4, 1])).toBe('x² − 4x + 3')
    expect(polyText([1, 2 / 3])).toBe('2/3x + 1')
    expect(polyText([2, -1.5])).toBe('−3/2x + 2')
    expect(polyText([0, 12, -9, 2])).toBe('2x³ − 9x² + 12x')
    expect(polyText([-2, 0, 1])).toBe('x² − 2')
    expect(polyText([0, -1])).toBe('−x')
    expect(polyText([4, 0])).toBe('4')
  })

  it.each(Object.entries(GRAPHS))('%s: every drawn curve point lies on y = poly(x), inside the window', (_n, g) => {
    const mm = m(g)
    const d = path(mm, 'curve')!.d
    const P = pts(d)
    expect(P.length).toBeGreaterThan(20)
    const tol = 0.06 / mm.frame!.ky + Math.abs(0.06 / mm.frame!.kx) * 40 // path rounding (0.1 unit) × steepness bound
    for (const p of P) {
      const [x, y] = toData(mm, p)
      expect(x).toBeGreaterThanOrEqual(g.x_range[0] - 1e-6)
      expect(x).toBeLessThanOrEqual(g.x_range[1] + 1e-6)
      expect(y).toBeGreaterThanOrEqual(g.y_range[0] - 0.01)
      expect(y).toBeLessThanOrEqual(g.y_range[1] + 0.01)
      expect(Math.abs(y - polyAt(g.poly, x)), `${x}, ${y}`).toBeLessThan(tol)
    }
  })

  it('curve runs are clipped exactly at the window edge (a steep parabola leaves and comes back)', () => {
    const runs = curveRuns([-2, 0, 1], [-6, 6], [-3, 9])
    expect(runs).toHaveLength(1)
    const [first, last] = [runs[0][0], runs[0][runs[0].length - 1]]
    // y = x² − 2 meets y = 9 at x = ±√11
    expect(first[0]).toBeCloseTo(-Math.sqrt(11), 6)
    expect(first[1]).toBeCloseTo(9, 6)
    expect(last[0]).toBeCloseTo(Math.sqrt(11), 6)
    // a curve leaving at the bottom and the top gives separate runs (cubic through the window twice)
    const two = curveRuns([0, -4, 0, 1], [-3, 3], [-2, 2])
    expect(two.length).toBeGreaterThanOrEqual(2)
    for (const r of two) for (const [x, y] of r) expect(Math.abs(y - polyAt([0, -4, 0, 1], x))).toBeLessThan(1e-6)
  })

  it('a line through two marked points passes exactly through their dots', () => {
    const mm = m(LINE_2PTS)
    const dots = mm.paths.filter((p) => p.cls === 'pt').map((p) => pts(p.d)[0])
    expect(dots).toHaveLength(2)
    // dot path starts 4.5 left of its centre
    const centres = dots.map(([x, y]) => toData(mm, [x + 4.5, y]))
    expect(centres[0][0]).toBeCloseTo(-3, 1)
    expect(centres[0][1]).toBeCloseTo(-1, 1)
    expect(centres[1][0]).toBeCloseTo(3, 1)
    expect(centres[1][1]).toBeCloseTo(3, 1)
    for (const [x, y] of centres) expect(polyAt([1, 2 / 3], x)).toBeCloseTo(y, 1)
  })

  it('axes cross at the origin, arrows at the positive ends; ticks every step with U+2212 numbers and one 0', () => {
    // a dot on the axis (the documented (3, 0)) hides the number under it
    expect(m(DOC_GRAPH).labels.filter((l) => l.cls.includes('lbl-tick')).map((l) => l.text)).not.toContain('3')
    const mm = m({ ...DOC_GRAPH, points: [] })
    const { x0, y0, kx, ky } = mm.frame!
    const axis = pts(path(mm, 'axis')!.d)
    // horizontal axis on y = 0, vertical on x = 0
    expect(axis[0][1]).toBeCloseTo(y0, 0)
    expect(axis[1][1]).toBeCloseTo(y0, 0)
    expect(axis[2][0]).toBeCloseTo(x0, 0)
    expect(axis[3][0]).toBeCloseTo(x0, 0)
    // 8 × 10 units do not fit to scale: y is squeezed to the maximum height; a square window is to scale
    expect(ky).toBeLessThan(kx)
    const sq = m({ type: 'graph', x_range: [-5, 5], y_range: [-4, 4] }).frame!
    expect(sq.kx).toBeCloseTo(sq.ky, 6)
    expect(path(mm, 'arrow')).toBeTruthy()
    const ticks = mm.labels.filter((l) => l.cls.includes('lbl-tick'))
    const xs = ticks.filter((l) => l.anchor === 'middle').map((l) => l.text)
    const ys = ticks.filter((l) => l.anchor === 'end' && l.text !== '0').map((l) => l.text)
    expect(xs).toEqual(['−2', '−1', '1', '2', '3', '4', '5', '6'])
    expect(ys).toEqual(['−2', '2', '4', '6', '8'])
    expect(ticks.filter((l) => l.text === '0')).toHaveLength(1)
    // each x number sits under its tick, each y number beside it
    for (const l of ticks.filter((t) => t.anchor === 'middle')) expect(l.x).toBeCloseTo(x0 + kx * Number(l.text.replace('−', '-')), 0)
    for (const l of ticks.filter((t) => t.anchor === 'end' && t.text !== '0')) expect(l.y).toBeCloseTo(y0 - ky * Number(l.text.replace('−', '-')), 0)
    // axis names
    expect(mm.labels.filter((l) => l.cls.includes('lbl-axis')).map((l) => l.text)).toEqual(['x', 'y'])
    // grid lines at every tick: 9 vertical + 6 horizontal
    expect(path(mm, 'grid')!.d.match(/M /g)).toHaveLength(9 + 6)
    expect(tickText(-0.5)).toBe('−0.5')
    expect(tickText(2)).toBe('2')
  })

  it('the tangent touches the curve at tangent_at with slope poly′(a), dashed, clipped to the window', () => {
    for (const g of [DOC_GRAPH, TANGENT_HI, CUBIC, STEEP]) {
      const mm = m(g)
      const t = path(mm, 'tangent')!
      expect(t, JSON.stringify(g)).toBeTruthy()
      const [p, q] = pts(t.d).map((s) => toData(mm, s))
      const slope = (q[1] - p[1]) / (q[0] - p[0])
      const [b, mm2] = tangentLine(g.poly, g.tangent_at)
      expect(slope).toBeCloseTo(mm2, 1)
      // through (a, poly(a))
      const a = g.tangent_at
      expect(p[1] + slope * (a - p[0])).toBeCloseTo(polyAt(g.poly, a), 1)
      expect(b + mm2 * a).toBeCloseTo(polyAt(g.poly, a), 9)
      for (const e of [p, q]) {
        expect(e[0]).toBeGreaterThanOrEqual(g.x_range[0] - 0.01)
        expect(e[0]).toBeLessThanOrEqual(g.x_range[1] + 0.01)
        expect(e[1]).toBeGreaterThanOrEqual(g.y_range[0] - 0.01)
        expect(e[1]).toBeLessThanOrEqual(g.y_range[1] + 0.01)
      }
    }
    expect(read('../src/components/FigureView.vue')).toMatch(/\.tangent \{[^}]*stroke-dasharray/)
    expect(path(m(LINE_2PTS), 'tangent')).toBeUndefined()
  })

  it('a tall window is squeezed (different scales) so it stays readable at 390px; never taller than wide by much', () => {
    for (const [n, g] of Object.entries(GRAPHS)) {
      const mm = m(g)
      const [, , w, h] = vb(mm)
      expect(w, n).toBeLessThanOrEqual(330)
      expect(h, n).toBeLessThanOrEqual(300)
      // at 390px the card's inner width (~310px) shows the text at ≥ 11px
      const scale = Math.min(1, 310 / w)
      expect(12 * scale, n).toBeGreaterThanOrEqual(11)
    }
    const q = m(QUADRANT)
    expect(q.frame!.ky).toBeLessThan(q.frame!.kx)
  })

  it.each(Object.entries(GRAPHS))('%s: no two labels overlap; point labels clear the curve, tangent and axes; all inside the viewBox', (_n, g) => {
    for (const loc of LOCALES) {
      const mm = m(g, loc)
      expect(labelClashes(mm.labels), loc).toEqual([])
      const [vx, vy, vw, vh] = vb(mm)
      for (const l of mm.labels) {
        const b = labelBox(l)
        expect(b[0]).toBeGreaterThanOrEqual(vx)
        expect(b[2]).toBeLessThanOrEqual(vx + vw)
        expect(b[1]).toBeGreaterThanOrEqual(vy - 1)
        expect(b[3]).toBeLessThanOrEqual(vy + vh + 1)
      }
      const lines = ['curve', 'tangent', 'axis'].flatMap((c) => {
        const p = path(mm, c)
        if (!p) return []
        return p.d.split(/(?=M )/).flatMap((run) => {
          const P = pts(run)
          return P.slice(1).map((q, i) => [P[i], q] as [[number, number], [number, number]])
        })
      })
      // no text sits on a marked dot (tick numbers give way to dots)
      const dots = mm.paths.filter((p) => p.cls === 'pt').map((p) => pts(p.d)[0]).map(([x, y]) => [x + 4.5, y])
      for (const l of mm.labels) {
        const b = labelBox(l)
        for (const [x, y] of dots) expect(x + 4.5 > b[0] && x - 4.5 < b[2] && y + 4.5 > b[1] && y - 4.5 < b[3], `${loc} ${l.text} on a dot`).toBe(false)
      }
      const pointLabels = mm.labels.filter((l) => l.text.startsWith('('))
      expect(pointLabels.length).toBe(g.points.filter((p) => p.label).length)
      for (const l of pointLabels) {
        const b = labelBox(l, 1)
        expect(lines.some(([p, q]) => segmentHitsBox(p, q, b)), `${loc} ${l.text}`).toBe(false)
      }
    }
  })

  it('point labels with a decimal comma separate the coordinates with ";"', () => {
    const g = { type: 'graph', x_range: [-2, 4], y_range: [-2, 4], points: [{ x: 1.5, y: 3, label: '(1.5, 3)' }, { x: 2, y: 1, label: '(2, 1)' }] }
    expect(m(g, 'es').labels.map((l) => l.text)).toContain('(1,5; 3)')
    expect(m(g, 'es').labels.map((l) => l.text)).toContain('(2, 1)')
    expect(m(g, 'en').labels.map((l) => l.text)).toContain('(1.5, 3)')
  })
})

// ---------------------------------------------------------------- trigonometry triangles
describe('triangle angle labels (world 10)', () => {
  it('reads `angles` by vertex, ignoring unknown keys and the right-angle vertex', () => {
    expect(toFigure(TRIG_DOC)).toMatchObject({ angles: { A: 'θ' } })
    expect(toFigure({ ...TRIG_DOC, angles: { A: 'θ', D: '20°', B: 5 } })).toMatchObject({ angles: { A: 'θ' } })
    expect(toFigure({ ...TRIG_DOC, angles: undefined })).toMatchObject({ angles: {} })
    // a right-angle vertex keeps its square, no arc
    const mm = m({ ...TRIG_DOC, angles: { A: 'θ', B: '90°' } })
    expect(mm.labels.map((l) => l.text)).not.toContain('90°')
  })

  it('draws an arc inside the triangle at the vertex and writes the angle on its bisector', () => {
    const mm = m(TRIG_DOC)
    const [A, B, C] = mm.outline
    const arc = mm.paths.find((p) => p.cls === 'arc')!
    expect(arc).toBeTruthy()
    const [s, e] = pts(arc.d.replace(/A [^M]*? (?=-?\d+(?:\.\d+)? -?\d+(?:\.\d+)?$)/, 'L ')).filter((_, i, a) => i === 0 || i === a.length - 1)
    // the arc starts on AB and ends on AC, at the same distance from A
    expect(Math.hypot(s[0] - A[0], s[1] - A[1])).toBeCloseTo(Math.hypot(e[0] - A[0], e[1] - A[1]), 0)
    const cross = (p: number[], q: number[], r: number[]) => (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    expect(Math.abs(cross(A, B, s))).toBeLessThan(40)
    expect(Math.abs(cross(A, C, e)) / Math.hypot(C[0] - A[0], C[1] - A[1])).toBeLessThan(0.6)
    const th = mm.labels.find((l) => l.text === 'θ')!
    // inside the triangle, between AB and AC, near A
    const ang = (Math.atan2(-(th.y - A[1]), th.x - A[0]) * 180) / Math.PI
    const atC = (Math.atan2(-(C[1] - A[1]), C[0] - A[0]) * 180) / Math.PI
    expect(ang).toBeGreaterThan(0)
    expect(ang).toBeLessThan(atC)
    expect(Math.hypot(th.x - A[0], th.y - A[1])).toBeLessThan(Math.hypot(B[0] - A[0], B[1] - A[1]) / 2)
    // still the right-angle square at B
    expect(mm.paths.some((p) => p.cls === 'mark')).toBe(true)
  })

  it('an unknown angle x is styled as the unknown; given angles as plain labels', () => {
    expect(m(TRIG_ANGLE).labels.find((l) => l.text === 'x')!.cls).toContain('lbl-x')
    expect(m(TRIG_ANGLE).paths.some((p) => p.cls === 'arc arc-x')).toBe(true)
    expect(m(TRIG_SIDE).labels.find((l) => l.text === '35°')!.cls).toBe('lbl')
  })

  it.each(Object.entries({ TRIG_DOC, TRIG_SIDE, TRIG_ANGLE, SINE_RULE, COS_RULE_OBTUSE }))('%s: no label overlaps, in every language', (_n, f) => {
    for (const loc of LOCALES) expect(labelClashes(m(f, loc).labels), loc).toEqual([])
  })

  it('no overlaps for a sweep of right triangles (angles 15°–75°) with all three sides and θ labelled', () => {
    for (let a = 15; a <= 75; a += 5) {
      const w = 10
      const h = Math.round(w * Math.tan((a * Math.PI) / 180) * 100) / 100
      const f = { type: 'triangle', points: [[0, 0], [w, 0], [w, h]], right_angle: 'B', labels: { AB: '10 cm', BC: `${h} cm`, CA: 'x' }, angles: { A: `${a}°` } }
      expect(labelClashes(m(f).labels), String(a)).toEqual([])
    }
  })
})

// ---------------------------------------------------------------- aria (5 languages)
describe('graph and angle descriptions (aria-label)', () => {
  it('describes the window, the curve, the points and the tangent (English)', () => {
    applyLocale('en')
    expect(figureLabel(DOC_GRAPH, tr)).toBe(
      'Coordinate graph: x from −2 to 6, y from −2 to 8, a parabola, marked points (3, 0), tangent at x = 3 (dashed line).',
    )
    // cycle 20 audit: never the equation (it would give away the slope / intercept)
    expect(figureLabel(LINE_2PTS, tr)).toBe('Coordinate graph: x from −5 to 5, y from −6 to 6, a straight line, marked points (−3, −1), (3, 3).')
    expect(figureLabel(CUBIC, tr)).toContain('a cubic curve')
    expect(figureLabel(CUBIC, tr)).not.toContain('9x²')
    expect(figureLabel({ type: 'graph', x_range: [-1, 1], y_range: [-1, 1], points: [{ x: 0.5, y: 1 }] }, tr)).toContain('marked points (0.5, 1)')
    expect(figureLabel(TRIG_DOC, tr)).toBe('Right-angled triangle: side AB 4 cm, side BC 3 cm, side CA 5 cm, right angle at B, angle A θ.')
    expect(figureLabel(SINE_RULE, tr)).toContain('angle A 55°, angle B 33°')
  })

  it.each(LOCALES)('%s: translated, no raw keys, decimals in the locale', (loc) => {
    applyLocale(loc)
    const g = figureLabel({ ...DOC_GRAPH, points: [{ x: 1.5, y: -0.75, label: '(1.5, −0.75)' }] }, tr, loc)
    expect(g).not.toMatch(/figure\./)
    // cycle 20 audit: never the equation
    expect(g).not.toContain('x² − 4x + 3')
    if (loc !== 'en') expect(g).not.toContain('Coordinate graph')
    expect(g).toContain(loc === 'en' ? '(1.5, −0.75)' : '(1,5; −0,75)')
    const tri = figureLabel(SINE_RULE, tr, loc)
    expect(tri).toContain('55°')
    expect(tri).not.toMatch(/figure\./)
    applyLocale('en')
  })

  it('all new strings exist in the five languages (and differ from English where words are used)', () => {
    const keys = { figure: ['graph', 'graphWindow', 'graphLine', 'graphParabola', 'graphCubic', 'graphPoints', 'graphTangent'], math: ['limit', 'integral', 'sin', 'cos', 'tan', 'prime'] }
    for (const loc of LOCALES)
      for (const [sec, ks] of Object.entries(keys))
        for (const k of ks) {
          const v = MSGS[loc][sec][k]
          expect(typeof v === 'string' && v.trim().length > 0, `${loc} ${sec}.${k}`).toBe(true)
          if (loc !== 'en' && !['prime'].includes(k) && !(sec === 'math' && k === 'tan' && loc === 'ca')) expect(v, `${loc} ${sec}.${k}`).not.toBe(MSGS.en[sec][k])
        }
  })

  it('FigureView renders a graph as one labelled image, the drawing texts hidden, no inline styles', () => {
    applyLocale('es')
    const w = mount(FigureView, { props: { figure: { ...DOC_GRAPH, extra: true }, locale: 'es' }, global: { plugins: [i18n] } })
    const svg = w.find('svg')
    expect(w.find('figure').attributes('data-type')).toBe('graph')
    expect(svg.attributes('role')).toBe('img')
    // cycle 20: the function is spoken as words (utils/speech describeFigure)
    expect(svg.attributes('aria-label')).toContain('una parábola')
    for (const t of w.findAll('text')) expect(t.attributes('aria-hidden')).toBe('true')
    expect(w.html()).not.toContain('style=')
    for (const c of ['plot', 'grid', 'axis', 'arrow', 'tick', 'curve', 'tangent', 'pt']) expect(w.find(`path.${c}`).exists(), c).toBe(true)
    w.unmount()
    applyLocale('en')
  })

  it('dark mode: graph colours come from theme tokens with a dark override', () => {
    const css = read('../src/components/FigureView.vue')
    const light = css.match(/\n\.fig \{([^}]*)\}/)![1]
    const dark = css.match(/:root\[data-theme='dark'\] \.fig \{([^}]*)\}/)![1]
    for (const v of ['--fig-plot', '--fig-grid', '--fig-curve', '--fig-tangent']) {
      expect(light).toContain(`${v}:`)
      expect(dark).toContain(`${v}:`)
    }
    for (const c of ['grid', 'curve', 'tangent']) expect(css).toMatch(new RegExp(`\\.${c} \\{[^}]*var\\(--fig-${c}\\)`))
  })
})

// ---------------------------------------------------------------- notation
describe('worlds 9–11 notation', () => {
  const types = (s: string) => parseMath(s).map((t) => t.type)

  it('f(x), f(g(2)), sets and coordinates stay text (powers inside are still powers)', () => {
    expect(parseMath('f(x) = 3x − 2 → f(4) = ?')).toEqual([{ type: 'text', text: 'f(x) = 3x − 2 → f(4) = ?' }])
    expect(parseMath('f(x) = 2x + 1, g(x) = x^2 − 3 → f(g(2)) = ?')).toContainEqual({ type: 'pow', base: 'x', exp: '2' })
    expect(parseMath('{−5, 3}')).toEqual([{ type: 'text', text: '{−5, 3}' }])
    expect(parseMath('(1, 3), (3, 7) → m = ?')).toEqual([{ type: 'text', text: '(1, 3), (3, 7) → m = ?' }])
    expect(parseMath('(x + 4)^2 = x^2 + ?x + 16')[0]).toEqual({ type: 'pow', base: '(x + 4)', exp: '2' })
    expect(parseMath('(x + 3)(x − 5) = x^2 − 2x + ?')[0]).toEqual({ type: 'text', text: '(x + 3)(x − 5) = ' })
  })

  it("derivative prime U+2032: f′(x) is 'f prime'; an exponent ? stays a power", () => {
    expect(parseMath('f(x) = 4x^3 → f′(x) = ?x^2')).toEqual([
      { type: 'text', text: 'f(x) = 4' },
      { type: 'pow', base: 'x', exp: '3' },
      { type: 'text', text: ' → ' },
      // since cycle 29 the bracket after the prime is its argument ("f prime of x")
      { type: 'prime', f: 'f', arg: '(x)' },
      { type: 'text', text: ' = ?' },
      { type: 'pow', base: 'x', exp: '2' },
    ])
    expect(parseMath('f′(x) = 12x^?')).toContainEqual({ type: 'pow', base: 'x', exp: '?' })
    expect(types('f′(2) = ?')[0]).toBe('prime')
  })

  it('lim x→a with a removable fraction of brackets', () => {
    expect(parseMath('lim x→3 (x^2 − 9)/(x − 3) = ?')).toEqual([
      { type: 'lim', v: 'x', to: '3' },
      { type: 'text', text: ' ' },
      { type: 'frac', num: 'x^2 − 9', den: 'x − 3' },
      { type: 'text', text: ' = ?' },
    ])
    expect(parseMath('lim x→−1 (x^2 − 1)/(x^2 + x) = ?')[0]).toEqual({ type: 'lim', v: 'x', to: '−1' })
    expect(parseMath('lim x→2 (x^2 + 3x − 1) = ?')[0]).toEqual({ type: 'lim', v: 'x', to: '2' })
  })

  it('∫_a^b with the integrand in brackets and dx', () => {
    expect(parseMath('∫_0^2 (3x^2 + 1) dx = ?')).toEqual([
      { type: 'int', lo: '0', hi: '2' },
      { type: 'text', text: ' (3' },
      { type: 'pow', base: 'x', exp: '2' },
      { type: 'text', text: ' + 1) dx = ?' },
    ])
    expect(parseMath('∫_−1^2 (x) dx')[0]).toEqual({ type: 'int', lo: '−1', hi: '2' })
    expect(parseMath('∫_0^2 (3x^2) dx = 2^3 − 0^3 = 8').filter((t) => t.type === 'pow')).toHaveLength(3)
    // a closing bracket after an exponent is not part of the exponent (bug found in the e2e)
    expect(parseMath('(3x^2) dx')).toContainEqual({ type: 'pow', base: 'x', exp: '2' })
    expect(parseMath('3(x^2)')).toEqual([{ type: 'text', text: '3(' }, { type: 'pow', base: 'x', exp: '2' }, { type: 'text', text: ')' }])
    expect(parseMath('10^(−2)')).toEqual([{ type: 'pow', base: '10', exp: '−2' }])
  })

  it('√3/2 is (√3)/2; √ and π and ° otherwise as before', () => {
    expect(parseMath('√3/2')).toEqual([{ type: 'frac', num: '√3', den: '2' }])
    expect(parseMath('sin 60° = √3/2')).toEqual([{ type: 'fn', name: 'sin' }, { type: 'text', text: ' 60° = ' }, { type: 'frac', num: '√3', den: '2' }])
    expect(parseMath('√49')).toEqual([{ type: 'sqrt', arg: '49' }])
    expect(parseMath('√2')).toEqual([{ type: 'sqrt', arg: '2' }])
    expect(parseMath('16π')).toEqual([{ type: 'text', text: '16π' }])
    expect(parseMath('3/4')).toEqual([{ type: 'frac', num: '3', den: '4' }])
  })

  it('sin / cos / tan only as functions (followed by the angle), never inside words', () => {
    expect(types('sin θ = ?')).toEqual(['fn', 'text'])
    expect(parseMath('cos x = 1/2 → x = ?')[0]).toEqual({ type: 'fn', name: 'cos' })
    expect(parseMath('tan 35°')[0]).toEqual({ type: 'fn', name: 'tan' })
    expect(parseMath('x = 10 × sin 35° ≈ 5.7')).toContainEqual({ type: 'fn', name: 'sin' })
    // Spanish "tan grande", "using", "cosine" are words
    for (const s of ['es tan grande', 'using it', 'cosine rule', 'cosas', 'tangent']) expect(types(s), s).toEqual(['text'])
  })

  it.each([
    ['en', 'limit as x approaches 3 of the fraction with numerator x squared − 9 and denominator x − 3, = ?', 'integral from 0 to 2 of (3 x squared + 1) dx', 'sine 60° = square root of 3, over 2', 'f prime of x'],
    ['es', 'límite cuando x tiende a 3 de', 'integral de 0 a 2 de', 'seno 60°', 'f prima de x'],
    ['eu', 'limitea, x 3 baliora hurbiltzean:', 'integrala, 0 eta 2 artean:', 'sinua 60°', 'f prima x'],
    ['ca', 'límit quan x tendeix a 3 de', 'integral de 0 a 2 de', 'sinus 60°', 'f prima de x'],
    ['gl', 'límite cando x tende a 3 de', 'integral de 0 a 2 de', 'seno 60°', 'f prima de x'],
  ] as const)('spoken in %s', (loc, lim, int, sin, prime) => {
    applyLocale(loc)
    const t = (k: string, p: Record<string, string>) => i18n.global.t(k, p)
    expect(spokenMath('lim x→3 (x^2 − 9)/(x − 3) = ?', t)).toContain(lim)
    expect(spokenMath('∫_0^2 (3x^2 + 1) dx', t)).toContain(int)
    expect(spokenMath('sin 60° = √3/2', t)).toContain(sin)
    expect(spokenMath('f′(x)', t)).toBe(prime)
    applyLocale('en')
  })

  it('MathText draws lim, ∫ limits, root fractions and labelled functions (pure HTML, no inline styles)', () => {
    applyLocale('en')
    const w = mount(MathText, { props: { text: 'lim x→3 (x^2 − 9)/(x − 3) = ?' }, global: { plugins: [i18n] } })
    const lim = w.find('.m-lim')
    expect(lim.attributes('role')).toBe('img')
    expect(lim.attributes('aria-label')).toBe('limit as x approaches 3 of')
    expect(lim.find('.m-lim-sub').text()).toBe('x→3')
    const fr = w.find('.m-frac')
    expect(fr.find('.m-num').text()).toBe('x2 − 9')
    expect(fr.find('.m-num .m-pow').exists()).toBe(true)
    expect(fr.find('.m-den').text()).toBe('x − 3')
    expect(w.html()).not.toContain('style=')
    w.unmount()

    const i = mount(MathText, { props: { text: '∫_−1^2 (3x^2 + 1) dx = ?' }, global: { plugins: [i18n] } })
    const int = i.find('.m-int')
    expect(int.attributes('aria-label')).toBe('integral from minus 1 to 2 of')
    expect(int.find('.m-int-hi').text()).toBe('2')
    expect(int.find('.m-int-lo').text()).toBe('−1')
    expect(i.text()).toContain('dx = ?')
    i.unmount()

    const s = mount(MathText, { props: { text: 'sin 60° = √3/2' }, global: { plugins: [i18n] } })
    expect(s.find('.m-fn').attributes('aria-label')).toBe('sine')
    expect(s.find('.m-fn').text()).toBe('sin')
    expect(s.find('.m-frac .m-num .m-sqrt').exists()).toBe(true)
    expect(s.find('.m-frac').attributes('aria-label')).toBe('square root of 3, over 2')
    s.unmount()

    const p = mount(MathText, { props: { text: 'f′(2) = ?' }, global: { plugins: [i18n] } })
    expect(p.find('.m-prime').attributes('aria-label')).toBe('f prime of 2')
    expect(p.text()).toBe('f′(2) = ?')
    p.unmount()
  })

  it('choices with the new notation render (sets, factorised forms, roots)', () => {
    for (const c of ['{−1/2, 2}', '(x + 2)(x + 3)', '√2/2', '√3', '1/2', '0']) {
      const w = mount(MathText, { props: { text: c }, global: { plugins: [i18n] } })
      expect(w.text().replace(/\s/g, ''), c).toBe(c.replace(/\s/g, '').replace('√2/2', '√22').replace('1/2', '12'))
      w.unmount()
    }
  })
})

// ---------------------------------------------------------------- keypad
describe('keypad for worlds 9–11', () => {
  const W = { algebra_2: ['expand_factorise', 'quadratic_equations', 'linear_functions', 'function_values', 'simultaneous_equations'], trigonometry: ['trig_ratios_right_triangle', 'special_angles'], calculus: ['limits_basic', 'derivative_power_rule', 'tangent_slope', 'stationary_points', 'integral_basic'] }

  it('every typed answer may be negative: the minus key is offered', () => {
    for (const [w, skills] of Object.entries(W)) {
      for (const s of skills) expect(negativesPossible(w, 'x = ?', s), `${w}/${s}`).toBe(true)
      expect(negativesPossible(w, 'x = ?'), `${w} unknown skill`).toBe(true)
    }
  })

  it("world 10's rounded lengths and angles have no minus key (always positive)", () => {
    for (const s of ['find_side', 'find_angle', 'sine_cosine_rule']) expect(negativesPossible('trigonometry', 'x = ?', s), s).toBe(false)
  })

  it('integer, fraction and decimal pads per the API input, rows always full', () => {
    const neg = true
    const int = keypadLayout({ input: 'integer', decimal: ',', negatives: neg })
    expect(int.keys).toEqual(['1', '2', '3', '4', '5', '6', '7', '8', '9', '-', '0'])
    const frac = keypadLayout({ input: 'fraction', decimal: '.', negatives: neg })
    expect(frac.keys).toEqual(['1', '2', '3', '4', '5', '6', '7', '8', '9', '-', '0', '/'])
    const dec = keypadLayout({ input: 'decimal', decimal: ',', negatives: negativesPossible('trigonometry', 'x = ?', 'find_side') })
    expect(dec.keys).toEqual(['1', '2', '3', '4', '5', '6', '7', '8', '9', '0', ','])
    for (const k of [int, frac, dec]) expect((k.keys.length + k.backSpan) % 3).toBe(0)
    expect(inputMode('fraction', true)).toBe('text')
    expect(inputHintKey('integer', true)).toBe('practice.hintNegative')
  })
})

// keep FONT / textWidth referenced (shared metrics used by the label boxes above)
it('label metrics are shared with the drawing', () => {
  expect(FONT).toBe(14)
  expect(textWidth('ab')).toBeGreaterThan(textWidth('a'))
})
