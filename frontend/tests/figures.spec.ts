/// <reference types="node" />
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { readFileSync } from 'node:fs'
import { applyLocale, i18n } from '@/i18n'
import type { Locale } from '@/api/types'
import { DEPTH, FONT, figureLabel, figureModel, textWidth, toFigure, type FigLabel, type FigModel } from '@/utils/figure'
import { normalizeLesson } from '@/stores/lessons'
import { useAuthStore } from '@/stores/auth'
import { negativesPossible } from '@/utils/answer'
import { parseMath } from '@/utils/math'
import { describeFigure } from '@/utils/figureSpeech'
import FigureView from '@/components/FigureView.vue'
import LessonContent from '@/components/LessonContent.vue'
import PracticeView from '@/views/PracticeView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

// The documented examples (docs/API.md "Figures") plus a few variants.
const RECT = { type: 'rect', w: 8, h: 5, equal_sides: false, highlight: 'perimeter', labels: { w: '8 cm', h: '5 cm' } }
const SQUARE = { type: 'rect', w: 6, h: 6, equal_sides: true, highlight: 'area', labels: { w: '6 m' } }
const TRI = { type: 'triangle', points: [[0, 0], [8, 0], [3, 4]], right_angle: null, height: true, highlight: 'area', labels: { AB: '8 cm', CA: '5 cm', h: '4 cm' } }
const RIGHT_TRI = { type: 'triangle', points: [[0, 0], [4, 0], [0, 3]], right_angle: 'A', height: false, labels: { AB: '4 cm', CA: '3 cm', BC: 'x' } }
const CIRCLE_R = { type: 'circle', r: 4, highlight: 'area', labels: { r: '4 cm' } }
const CIRCLE_D = { type: 'circle', r: 5, highlight: 'perimeter', labels: { d: '10 cm' } }
const STRAIGHT = { type: 'angles', kind: 'straight', known: [130], unknown: 'x' }
const POINT = { type: 'angles', kind: 'point', known: [120, 95, 80], unknown: 'x' }
const ANG_TRI = { type: 'angles', kind: 'triangle', known: [50, 70], unknown: 'x' }
const ANG_TRI_90 = { type: 'angles', kind: 'triangle', known: [90, 35], unknown: 'x' }
const VERT_OPP = { type: 'angles', kind: 'vertical', known: [65], unknown: 'x', position: 'opposite' }
const VERT_ADJ = { type: 'angles', kind: 'vertical', known: [40], unknown: 'x', position: 'adjacent' }
const CUBOID = { type: 'cuboid', l: 6, w: 4, h: 3, labels: { l: '6 cm', w: '4 cm', h: '3 cm' } }
const CUBE = { type: 'cuboid', l: 5, w: 5, h: 5, labels: { l: '5 cm' } }
const LSHAPE = { type: 'lshape', w: 10, h: 8, cut_w: 4, cut_h: 3, highlight: 'perimeter', labels: { bottom: '10 cm', left: '8 cm', step_h: '4 cm', step_v: '3 cm' } }
const LSHAPE_ALL = { type: 'lshape', w: 12, h: 9, cut_w: 7, cut_h: 6, highlight: 'area', labels: { bottom: '12 cm', right: '3 cm', step_h: '7 cm', step_v: '6 cm', top: '5 cm', left: '9 cm' } }
const ALL = { RECT, SQUARE, TRI, RIGHT_TRI, CIRCLE_R, CIRCLE_D, STRAIGHT, POINT, ANG_TRI, ANG_TRI_90, VERT_OPP, VERT_ADJ, CUBOID, CUBE, LSHAPE, LSHAPE_ALL }

const m = (f: unknown, locale: Locale = 'en') => figureModel(f, locale) as FigModel
const label = (mm: FigModel, text: string) => mm.labels.find((l) => l.text === text) as FigLabel
const vb = (mm: FigModel) => mm.viewBox.split(' ').map(Number)
/** Points of an M/L path. */
const pts = (d: string) => {
  const n = d.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
  const out: [number, number][] = []
  for (let i = 0; i + 1 < n.length; i += 2) out.push([n[i], n[i + 1]])
  return out
}
const close = (a: number, b: number, eps = 0.6) => Math.abs(a - b) <= eps
/** Angle (degrees, counter-clockwise from the right, maths convention) of a label around o. */
const dirOf = (l: { x: number; y: number }, o: [number, number] = [0, 0]) => {
  const a = (Math.atan2(-(l.y - o[1]), l.x - o[0]) * 180) / Math.PI
  return (a + 360) % 360
}
const angleAt = (p: [number, number], q: [number, number], r: [number, number]) => {
  const a = [q[0] - p[0], q[1] - p[1]]
  const b = [r[0] - p[0], r[1] - p[1]]
  return (Math.acos((a[0] * b[0] + a[1] * b[1]) / (Math.hypot(a[0], a[1]) * Math.hypot(b[0], b[1]))) * 180) / Math.PI
}
const inside = (poly: [number, number][], p: [number, number]) => {
  let c = false
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [xi, yi] = poly[i]
    const [xj, yj] = poly[j]
    if (yi > p[1] !== yj > p[1] && p[0] < ((xj - xi) * (p[1] - yi)) / (yj - yi) + xi) c = !c
  }
  return c
}

// ---------------------------------------------------------------- parsing
describe('figure JSON (toFigure)', () => {
  it.each(Object.entries(ALL))('%s is accepted', (_n, f) => {
    expect(toFigure(f)?.type).toBe(f.type)
  })

  it('unknown types, missing or broken figures give null (draw nothing, no error)', () => {
    for (const bad of [
      null, undefined, 42, 'rect', [], {},
      { type: 'hexagon', n: 6 },
      { type: 'rect', w: 0, h: 5 },
      { type: 'rect', w: '8', h: 5 },
      { type: 'circle', r: -1 },
      { type: 'triangle', points: [[0, 0], [8, 0]] },
      { type: 'triangle', points: [[0, 0], [4, 0], [8, 0]] }, // degenerate
      { type: 'angles', kind: 'straight', known: [190] },
      { type: 'angles', kind: 'point', known: [200, 170] },
      { type: 'angles', kind: 'zigzag', known: [10] },
      { type: 'angles', kind: 'triangle', known: [50] },
      { type: 'cuboid', l: 1, w: NaN, h: 1 },
      { type: 'lshape', w: 10, h: 8, cut_w: 10, cut_h: 3 },
    ]) {
      expect(toFigure(bad), JSON.stringify(bad)).toBeNull()
      expect(figureModel(bad)).toBeNull()
      expect(figureLabel(bad, (k) => k)).toBe('')
    }
  })

  it('ignores unknown fields and label keys; keeps only documented ones', () => {
    const f = toFigure({ ...RECT, colour: 'red', labels: { w: '8 cm', h: '5 cm', diag: '9 cm', x: 1 } })
    expect(f).toEqual({ type: 'rect', w: 8, h: 5, equal_sides: false, highlight: 'perimeter', labels: { w: '8 cm', h: '5 cm' } })
    expect(toFigure({ ...RECT, highlight: 'glow' })).toMatchObject({ highlight: null })
    expect(toFigure({ type: 'angles', kind: 'straight', known: [130] })).toMatchObject({ unknown: 'x' })
    expect(toFigure(VERT_OPP)).toMatchObject({ position: 'opposite' })
    expect(toFigure({ ...VERT_OPP, position: undefined })).toMatchObject({ position: 'opposite' })
    expect(toFigure(STRAIGHT)).not.toHaveProperty('position')
  })
})

// ---------------------------------------------------------------- geometry per type
describe('figure geometry', () => {
  it('every figure fits its viewBox (labels included) and stays readable at 390px', () => {
    for (const [name, f] of Object.entries(ALL)) {
      const mm = m(f)
      const [x, y, w, h] = vb(mm)
      expect(mm.width, name).toBe(w)
      expect(mm.height, name).toBe(h)
      // ~300px of card width on a 390px phone: no figure is scaled below 80% (14px text ≥ 11px)
      expect(w, name).toBeLessThanOrEqual(300 / 0.8)
      for (const l of mm.labels) {
        const tw = textWidth(l.text)
        const left = l.anchor === 'start' ? l.x : l.anchor === 'end' ? l.x - tw : l.x - tw / 2
        expect(left, `${name} ${l.text}`).toBeGreaterThanOrEqual(x)
        expect(left + tw, `${name} ${l.text}`).toBeLessThanOrEqual(x + w)
        expect(l.y - FONT / 2, `${name} ${l.text}`).toBeGreaterThanOrEqual(y)
        expect(l.y + FONT / 2, `${name} ${l.text}`).toBeLessThanOrEqual(y + h)
      }
      for (const p of mm.outline) {
        expect(p[0]).toBeGreaterThanOrEqual(x)
        expect(p[1]).toBeGreaterThanOrEqual(y)
      }
    }
  })

  it('rect: drawn to scale, w below the bottom edge, h left of the left edge, perimeter emphasised', () => {
    const mm = m(RECT)
    const [A, B, C, D] = mm.outline
    const W = B[0] - A[0]
    const H = A[1] - D[1]
    expect(W / H).toBeCloseTo(8 / 5, 5)
    expect(C).toEqual([W, 0])
    const w = label(mm, '8 cm')
    expect(w.x).toBeCloseTo(W / 2, 1)
    expect(w.y).toBeGreaterThan(H)
    const h = label(mm, '5 cm')
    expect(h.x).toBeLessThan(0)
    expect(h.y).toBeCloseTo(H / 2, 1)
    expect(mm.paths.map((p) => p.cls)).toEqual(['fill', 'line bold'])
    expect(mm.labels.every((l) => l.cls === 'lbl')).toBe(true)
  })

  it('square: equal-side ticks on all four sides, inside shaded for area, labels clear of the ticks', () => {
    const mm = m(SQUARE)
    expect(mm.paths.filter((p) => p.cls === 'mark')).toHaveLength(4)
    expect(mm.paths[0].cls).toBe('fill area')
    expect(mm.paths[1].cls).toBe('line')
    const [A, B] = mm.outline
    expect(B[0] - A[0]).toBeCloseTo(A[1])
    const l = label(mm, '6 m')
    expect(l.y - FONT / 2).toBeGreaterThan(A[1] + 6)
  })

  it('a missing label is simply not drawn; an x label is the unknown', () => {
    const mm = m({ type: 'rect', w: 4, h: 3, labels: { h: 'x' } })
    expect(mm.labels).toHaveLength(1)
    expect(mm.labels[0]).toMatchObject({ text: 'x', cls: 'lbl lbl-x' })
  })

  it('very thin shapes keep a readable minimum thickness', () => {
    const [A, , , D] = m({ type: 'rect', w: 50, h: 1 }).outline
    expect(A[1] - D[1]).toBeGreaterThanOrEqual(36)
  })

  it('triangle: vertices to scale with the y axis flipped, height dashed to the base with a square, labels outside', () => {
    const mm = m(TRI)
    const [A, B, C] = mm.outline
    expect(A[1]).toBe(B[1]) // AB horizontal, at the bottom
    expect(C[1]).toBeLessThan(A[1]) // C above
    const k = (B[0] - A[0]) / 8
    expect(C[0] - A[0]).toBeCloseTo(3 * k)
    expect(A[1] - C[1]).toBeCloseTo(4 * k)
    const dash = mm.paths.find((p) => p.cls === 'line dash')!
    const [top, foot] = pts(dash.d)
    expect(top[0]).toBeCloseTo(C[0], 0)
    expect(foot[0]).toBeCloseTo(C[0], 0)
    expect(foot[1]).toBeCloseTo(A[1], 0)
    // the foot's right-angle square sits on the base
    const marks = mm.paths.filter((p) => p.cls === 'mark')
    expect(marks).toHaveLength(1)
    for (const p of pts(marks[0].d)) expect(Math.abs(p[0] - foot[0]) + Math.abs(p[1] - foot[1])).toBeLessThan(20)
    // side labels outside the triangle, next to their side
    const poly = mm.outline
    for (const t of ['8 cm', '5 cm']) expect(inside(poly, [label(mm, t).x, label(mm, t).y]), t).toBe(false)
    expect(label(mm, '8 cm').y).toBeGreaterThan(A[1])
    expect(label(mm, '5 cm').x).toBeLessThan((A[0] + C[0]) / 2)
    // h beside the dashed line, on the roomier side (the base right of the foot is longer)
    const h = label(mm, '4 cm')
    expect(h.anchor).toBe('start')
    expect(h.x).toBeGreaterThan(C[0])
    expect(h.y).toBeCloseTo((C[1] + A[1]) / 2, 1)
  })

  it('right-angled triangle: the square is at the named vertex; hypotenuse x is the unknown', () => {
    const mm = m(RIGHT_TRI)
    const [A, B, C] = mm.outline
    expect(angleAt(A, B, C)).toBeCloseTo(90, 5)
    expect((B[0] - A[0]) / (A[1] - C[1])).toBeCloseTo(4 / 3, 5)
    const mark = mm.paths.find((p) => p.cls === 'mark')!
    const q = pts(mark.d)
    expect(q).toHaveLength(3)
    for (const p of q) expect(Math.hypot(p[0] - A[0], p[1] - A[1])).toBeLessThan(16)
    expect(label(mm, 'x').cls).toBe('lbl lbl-x')
    expect(inside(mm.outline, [label(mm, 'x').x, label(mm, 'x').y])).toBe(false)
    expect(mm.paths.some((p) => p.cls.includes('dash'))).toBe(false)
  })

  it('circle: radius from the centre to the right edge, or a diameter through the centre; centre dot', () => {
    const r = m(CIRCLE_R)
    const radius = r.paths.find((p) => p.cls === 'line thin')!
    const [c, e] = pts(radius.d)
    expect(c).toEqual([0, 0])
    expect(e[1]).toBe(0)
    expect(e[0]).toBeGreaterThan(0)
    expect(label(r, '4 cm').x).toBeCloseTo(e[0] / 2, 1)
    expect(label(r, '4 cm').y).toBeLessThan(0)
    expect(r.paths.some((p) => p.cls === 'dot')).toBe(true)
    expect(r.paths[0].cls).toBe('fill area')
    const d = m(CIRCLE_D)
    const [a, b] = pts(d.paths.find((p) => p.cls === 'line thin')!.d)
    expect(a[0]).toBe(-b[0])
    expect(a[1]).toBe(0)
    expect(d.paths[1].cls).toBe('line bold')
    expect(d.labels.map((l) => l.text)).toEqual(['10 cm'])
  })

  it('angles on a straight line: the known angle from the right half-line, the unknown last', () => {
    const mm = m(STRAIGHT)
    expect(mm.labels.map((l) => l.text)).toEqual(['130°', 'x'])
    expect(dirOf(label(mm, '130°'))).toBeCloseTo(65, 0)
    expect(dirOf(label(mm, 'x'))).toBeCloseTo(155, 0)
    expect(label(mm, 'x').cls).toBe('lbl lbl-x')
    expect(mm.paths.filter((p) => p.cls === 'arc arc-x')).toHaveLength(1)
    // the ray at 130° from the point on the line
    const rays = mm.paths.filter((p) => p.cls === 'line').map((p) => pts(p.d))
    expect(rays.some(([o, e]) => o[0] === 0 && o[1] === 0 && close(dirOf({ x: e[0], y: e[1] }), 130))).toBe(true)
  })

  it('a known right angle gets a square instead of an arc', () => {
    const mm = m({ type: 'angles', kind: 'straight', known: [40, 90] })
    expect(mm.paths.filter((p) => p.cls === 'mark')).toHaveLength(1)
    expect(mm.labels.map((l) => l.text)).toEqual(['40°', '90°', 'x'])
    expect(dirOf(label(mm, 'x'))).toBeCloseTo(155, 0)
  })

  it('angles around a point add up to 360°: rays at the running sums', () => {
    const mm = m(POINT)
    expect(mm.labels.map((l) => l.text)).toEqual(['120°', '95°', '80°', 'x'])
    expect(dirOf(label(mm, '120°'))).toBeCloseTo(60, 0)
    expect(dirOf(label(mm, '95°'))).toBeCloseTo(167.5, 0)
    expect(dirOf(label(mm, '80°'))).toBeCloseTo(255, 0)
    expect(dirOf(label(mm, 'x'))).toBeCloseTo(327.5, 0) // 65° left over
    const rays = mm.paths.filter((p) => p.cls === 'line').map((p) => dirOf({ x: pts(p.d)[1][0], y: pts(p.d)[1][1] }))
    for (const a of [0, 120, 215, 295]) expect(rays.some((r) => close(r, a) || close(r, a + 360))).toBe(true)
  })

  it('angles in a triangle: the drawn triangle really has the given angles; x at the top vertex', () => {
    const mm = m(ANG_TRI)
    const [A, B, C] = mm.outline
    expect(A[1]).toBeCloseTo(B[1])
    expect(angleAt(A, B, C)).toBeCloseTo(50, 1)
    expect(angleAt(B, C, A)).toBeCloseTo(70, 1)
    expect(angleAt(C, A, B)).toBeCloseTo(60, 1)
    expect(mm.labels.map((l) => l.text)).toEqual(['50°', '70°', 'x'])
    for (const l of mm.labels) expect(inside(mm.outline, [l.x, l.y]), l.text).toBe(true)
    const r = m(ANG_TRI_90)
    expect(angleAt(r.outline[0], r.outline[1], r.outline[2])).toBeCloseTo(90, 1)
    expect(r.paths.filter((p) => p.cls === 'mark')).toHaveLength(1)
  })

  it('a very flat triangle puts the unknown just outside its top vertex', () => {
    const mm = m({ type: 'angles', kind: 'triangle', known: [20, 25] })
    const C = mm.outline[2]
    const x = label(mm, 'x')
    expect(x.y).toBeLessThan(C[1])
  })

  it('vertically opposite angles: known upper right; x opposite (lower left) or adjacent (upper left)', () => {
    const o = m(VERT_OPP)
    expect(dirOf(label(o, '65°'))).toBeCloseTo(32.5, 0)
    expect(dirOf(label(o, 'x'))).toBeCloseTo(212.5, 0)
    const a = m(VERT_ADJ)
    expect(dirOf(label(a, 'x'))).toBeCloseTo(110, 0)
    const lines = a.paths.filter((p) => p.cls === 'line').map((p) => pts(p.d))
    expect(lines).toHaveLength(2)
    expect(lines[0][0][1]).toBe(lines[0][1][1]) // horizontal
    expect(dirOf({ x: lines[1][1][0], y: lines[1][1][1] })).toBeCloseTo(40, 0)
  })

  it('cuboid: oblique projection to scale, hidden edges dashed, l / h / w labels on their edges', () => {
    const mm = m(CUBOID)
    const [A, B, Bb, Cb, , E] = mm.outline
    const L = B[0] - A[0]
    const H = A[1] - E[1]
    expect(L / H).toBeCloseTo(6 / 3, 5)
    const d = [Bb[0] - B[0], B[1] - Bb[1]]
    expect((Math.atan2(d[1], d[0]) * 180) / Math.PI).toBeCloseTo(DEPTH.angle, 3)
    expect(Math.hypot(d[0], d[1]) / L).toBeCloseTo((4 * DEPTH.scale) / 6, 5)
    expect(Cb[1]).toBeLessThan(E[1])
    expect(mm.paths.filter((p) => p.cls.includes('dash'))).toHaveLength(1)
    expect(mm.paths.filter((p) => p.cls.startsWith('fill face'))).toHaveLength(3)
    expect(label(mm, '6 cm').y).toBeGreaterThan(A[1])
    expect(label(mm, '3 cm').x).toBeLessThan(0)
    expect(label(mm, '4 cm').x).toBeGreaterThan(B[0])
    expect(m(CUBE).labels.map((l) => l.text)).toEqual(['5 cm'])
  })

  it('L-shape: the documented outline with the cut at the top right; labels by edge', () => {
    const mm = m(LSHAPE_ALL)
    const P = mm.outline
    expect(P).toHaveLength(6)
    const W = P[1][0]
    const H = P[0][1]
    expect(W / H).toBeCloseTo(12 / 9, 5)
    // (w, h−cut_h) and (w−cut_w, h−cut_h) in maths coordinates
    expect((H - P[2][1]) / H).toBeCloseTo(3 / 9, 5)
    expect((W - P[3][0]) / W).toBeCloseTo(7 / 12, 5)
    expect(P[4][1]).toBe(0)
    expect(P[5]).toEqual([0, 0])
    expect(label(mm, '12 cm').y).toBeGreaterThan(H)
    expect(label(mm, '3 cm').x).toBeGreaterThan(W)
    expect(label(mm, '7 cm').y).toBeLessThan(P[2][1])
    expect(label(mm, '7 cm').x).toBeGreaterThan(P[3][0])
    const sv = label(mm, '6 cm')
    expect(sv.anchor).toBe('end')
    expect(sv.x).toBeLessThan(P[3][0])
    expect(label(mm, '5 cm').y).toBeLessThan(0)
    expect(label(mm, '9 cm').x).toBeLessThan(0)
    expect(mm.paths[0].cls).toBe('fill area')
    expect(m(LSHAPE).paths[1].cls).toBe('line bold')
  })

  it('labels follow the locale decimal separator', () => {
    const f = { type: 'rect', w: 1.2, h: 0.8, labels: { w: '1.2 m', h: '0.8 m' } }
    expect(m(f, 'es').labels.map((l) => l.text)).toEqual(['1,2 m', '0,8 m'])
    expect(m(f, 'en').labels.map((l) => l.text)).toEqual(['1.2 m', '0.8 m'])
  })
})

// ---------------------------------------------------------------- spoken description
describe('figure aria-label (5 languages)', () => {
  const LOCALES = { en, es, eu, ca, gl }

  it('describes every type with its labels (English)', () => {
    const t = (k: string, p?: Record<string, unknown>) => i18n.global.t(k, p ?? {})
    applyLocale('en')
    expect(figureLabel(RECT, t)).toBe('Rectangle: width 8 cm, height 5 cm. The outline is highlighted.')
    expect(figureLabel(SQUARE, t)).toBe('Square: side 6 m. The inside is shaded.')
    expect(figureLabel(TRI, t)).toBe('Triangle: side AB 8 cm, side CA 5 cm, height 4 cm (dashed line). The inside is shaded.')
    expect(figureLabel(RIGHT_TRI, t)).toBe('Right-angled triangle: side AB 4 cm, side BC x, side CA 3 cm, right angle at A.')
    expect(figureLabel(CIRCLE_D, t)).toBe('Circle: diameter 10 cm. The outline is highlighted.')
    expect(figureLabel(STRAIGHT, t)).toBe('Angles on a straight line: known angles 130°, unknown angle x.')
    expect(figureLabel(POINT, t)).toBe('Angles around a point: known angles 120°, 95°, 80°, unknown angle x.')
    expect(figureLabel(ANG_TRI, t)).toBe('Angles in a triangle: angle A 50°, angle B 70°, angle C x.')
    expect(figureLabel(VERT_OPP, t)).toBe('Two crossing straight lines: one angle 65°, x is the vertically opposite angle.')
    expect(figureLabel(VERT_ADJ, t)).toContain('x is the angle next to it on the straight line')
    expect(figureLabel(CUBOID, t)).toBe('Cuboid: length 6 cm, depth 4 cm, height 3 cm.')
    expect(figureLabel(CUBE, t)).toBe('Cube: edge 5 cm.')
    expect(figureLabel(LSHAPE, t)).toBe('L-shape: bottom 10 cm, inner horizontal step 4 cm, inner vertical step 3 cm, left side 8 cm. The outline is highlighted.')
  })

  it.each(Object.keys(LOCALES) as Locale[])('%s: every figure type has a complete, translated description', (loc) => {
    applyLocale(loc)
    const t = (k: string, p?: Record<string, unknown>) => i18n.global.t(k, p ?? {})
    for (const [name, f] of Object.entries(ALL)) {
      const s = figureLabel(f, t, loc)
      expect(s, name).not.toMatch(/figure\.|\{|\}/)
      expect(s.length, name).toBeGreaterThan(10)
    }
    expect(figureLabel({ type: 'rect', w: 1.5, h: 1, labels: { w: '1.5 m' } }, t, loc)).toContain(loc === 'en' ? '1.5 m' : '1,5 m')
    applyLocale('en')
  })

  it('all figure strings exist in the five languages and are translated', () => {
    const keys = Object.keys(en.figure)
    expect(keys.length).toBeGreaterThan(30)
    for (const [loc, msgs] of Object.entries(LOCALES)) {
      expect(Object.keys(msgs.figure).sort(), loc).toEqual([...keys].sort())
      for (const k of keys) expect((msgs.figure as Record<string, string>)[k].trim(), `${loc}.${k}`).not.toBe('')
    }
    for (const k of ['rect', 'circle', 'lshape', 'angles_straight', 'opposite', 'areaShaded'] as const) {
      expect(new Set(Object.values(LOCALES).map((l) => l.figure[k])).size, k).toBeGreaterThanOrEqual(3)
    }
  })
})

// ---------------------------------------------------------------- component
describe('FigureView', () => {
  beforeEach(() => applyLocale('en'))

  it.each(Object.entries(ALL))('%s renders as one labelled SVG image without inline styles', (_n, f) => {
    const w = mount(FigureView, { props: { figure: f }, global: { plugins: [i18n] } })
    const fig = w.find('[data-testid="figure"]')
    expect(fig.attributes('data-type')).toBe(f.type)
    const svg = w.find('svg')
    expect(svg.attributes('role')).toBe('img')
    // cycle 20: the text alternative is describeFigure (figureLabel + legs / hypotenuse of right triangles)
    expect(svg.attributes('aria-label')).toBe(describeFigure(f, 'en'))
    expect(svg.attributes('viewBox')).toBe(figureModel(f)!.viewBox)
    expect(w.findAll('path').length).toBe(figureModel(f)!.paths.length)
    const texts = w.findAll('text')
    expect(texts.map((t) => t.text())).toEqual(figureModel(f)!.labels.map((l) => l.text))
    for (const t of texts) expect(t.attributes('aria-hidden')).toBe('true')
    expect(w.html()).not.toContain('style=')
    w.unmount()
  })

  it('an unknown type, null or a broken figure renders nothing', () => {
    for (const f of [{ type: 'hexagon', n: 6 }, null, undefined, { type: 'rect' }]) {
      const w = mount(FigureView, { props: { figure: f }, global: { plugins: [i18n] } })
      expect(w.find('[data-testid="figure"]').exists()).toBe(false)
      expect(w.find('svg').exists()).toBe(false)
      w.unmount()
    }
  })

  it('follows the given locale (labels and description)', () => {
    applyLocale('es')
    const w = mount(FigureView, { props: { figure: { type: 'circle', r: 0.6, labels: { r: '0.6 m' } }, locale: 'es' }, global: { plugins: [i18n] } })
    expect(w.find('text').text()).toBe('0,6 m')
    expect(w.find('svg').attributes('aria-label')).toBe('Círculo: radio 0,6 m.')
    w.unmount()
    applyLocale('en')
  })

  it('dark mode: shape and label colours come from theme tokens, with a dark override', () => {
    const src = readFileSync('src/components/FigureView.vue', 'utf8')
    const css = src.slice(src.indexOf('<style'))
    expect(css).toContain(":root[data-theme='dark'] .fig {")
    // every fill / stroke in the component is a CSS variable (no fixed colours that vanish in dark)
    for (const d of css.matchAll(/(?:^|\s)(fill|stroke):\s*([^;]+);/g)) expect(d[2], d[0]).toMatch(/^(var\(--|none$)/)
    // no colours in the markup either
    expect(src.slice(0, src.indexOf('<style'))).not.toMatch(/\s(fill|stroke)="#/)
  })
})

// ---------------------------------------------------------------- shown in lessons, practice and the review
const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })

describe('figures in lessons', () => {
  it('normalizeLesson keeps the example figure (null when absent)', () => {
    expect(normalizeLesson({ example: { expression: 'A = ?', figure: TRI as never, steps: [], answer: '16' } }, 1).example.figure).toEqual(TRI)
    expect(normalizeLesson({ example: { expression: 'A = ?', steps: [], answer: '16' } }, 1).example.figure).toBeNull()
  })

  it('LessonContent draws the worked example figure above its expression', () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    const lesson = normalizeLesson(
      { title: L('Area'), intro: L('i'), steps: [L('a')], example: { prompt: L('Find the area.'), expression: 'A = ?', figure: TRI as never, steps: [{ text: L('s'), expression: null }], answer: '16' }, tips: [], common_mistakes: [] },
      9,
    )
    const w = mount(LessonContent, { props: { lesson }, global: { plugins: [pinia, i18n] } })
    const ex = w.find('.lc-example')
    expect(ex.find('[data-testid="figure"]').attributes('data-type')).toBe('triangle')
    expect(ex.html().indexOf('data-testid="figure"')).toBeLessThan(ex.html().indexOf('lc-ex-expr'))
    w.unmount()
    const none = mount(LessonContent, { props: { lesson: normalizeLesson({ example: { expression: '1 + 1', steps: [], answer: '2' } }, 1) }, global: { plugins: [pinia, i18n] } })
    expect(none.find('[data-testid="figure"]').exists()).toBe(false)
    none.unmount()
  })
})

describe('figures in practice, feedback and the review', () => {
  const App = defineComponent({ template: '<RouterView />' })
  beforeEach(() => {
    localStorage.clear()
    applyLocale('en')
    mockMatchMedia(false)
    HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
      this.setAttribute('open', '')
    }
    HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
      this.removeAttribute('open')
    }
  })
  afterEach(() => {
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  const Q = (i: number, figure: unknown) => ({ id: `q${i}`, index: i, kind: 'numeric', input: 'integer', prompt: L('Find it.'), expression: 'P = ?', choices: null, figure })
  function routes(reviewOk: boolean): Route[] {
    const questions = [Q(0, RECT), Q(1, { type: 'hexagon' })]
    return [
      { path: '/curriculum', body: { worlds: [{ id: 8, key: 'geometry', order: 8, title: L('G'), description: L(''), unlocked: true,
        skills: [{ id: 42, key: 'perimeter', order: 1, title: L('Perimeter'), description: L(''), unlocked: true, stars: 0, best_score: 0, lesson_seen: true }] }] } },
      { method: 'POST', path: '/skills/42/sessions', body: { session_id: 's1', skill_id: 42, total: 2, questions } },
      { method: 'POST', path: '/sessions/s1/answer', body: { correct: false, correct_answer: '26', explanation: null, diagnosis: null, answered: 1, correct_count: 0 } },
      { method: 'POST', path: '/sessions/s1/finish', body: { correct_count: 0, total: 2, stars: 0, xp_gained: 0, total_xp: 0, level: 1, level_up: false, streak_days: 0, unlocked_skill_ids: [], new_badges: [], duration_ms: 1000, new_record: false } },
      reviewOk
        ? { path: '/sessions/s1/review', body: { session_id: 's1', questions: questions.map((q) => ({ ...q, your_answer: '40', correct_answer: '26', correct: false, explanation: null, diagnosis: null })) } }
        : { path: '/sessions/s1/review', status: 500, body: { error: 'internal' } },
    ]
  }
  async function start(reviewOk = true) {
    routeFetch(routes(reviewOk))
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/learn', name: 'learn', component: { template: '<div />' } },
        { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: { template: '<div />' } },
        { path: '/practice/:skillId(\\d+)', name: 'practice', component: PracticeView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
      ],
    })
    router.push('/practice/42')
    await router.isReady()
    useAuthStore().setUser(user() as never)
    const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
    await flushPromises()
    return wrapper
  }
  async function answer(w: Awaited<ReturnType<typeof start>>) {
    await w.find('input#answer').setValue('40')
    await w.find('form.answer-form').trigger('submit')
    await flushPromises()
  }

  it.each([true, false])('the figure is shown with the question and stays during feedback; an unknown one is skipped; review shows it (review API ok: %s)', async (reviewOk) => {
    const w = await start(reviewOk)
    const card = () => w.find('.qcard')
    expect(card().find('[data-testid="figure"]').attributes('data-type')).toBe('rect')
    // the figure comes before the expression
    expect(card().html().indexOf('data-testid="figure"')).toBeLessThan(card().html().indexOf('class="expression"'))
    await answer(w)
    expect(w.find('.feedback').exists()).toBe(true)
    expect(card().find('[data-testid="figure"]').exists()).toBe(true)
    await w.find('.feedback button.btn-lg').trigger('click')
    await flushPromises()
    // unknown figure type: the question works, nothing drawn
    expect(card().find('.expression').exists()).toBe(true)
    expect(card().find('[data-testid="figure"]').exists()).toBe(false)
    await answer(w)
    await w.find('.feedback button.btn-lg').trigger('click')
    await flushPromises()
    const items = w.findAll('.review-item')
    expect(items).toHaveLength(2)
    expect(items[0].find('[data-testid="figure"]').classes()).toContain('fig-sm')
    expect(items[0].find('svg').attributes('aria-label')).toContain('Rectangle')
    expect(items[1].find('[data-testid="figure"]').exists()).toBe(false)
    expect(w.find('[data-testid="figure"] [style]').exists()).toBe(false)
    w.unmount()
  })
})

// ---------------------------------------------------------------- notation and keypad details from the contract
describe('world 7 notation and minus key per skill', () => {
  it('2x^2 renders x squared (a letter power may follow its coefficient)', () => {
    expect(parseMath('x = 3 → 2x^2 + 5 = ?')).toEqual([
      { type: 'text', text: 'x = 3 → 2' },
      { type: 'pow', base: 'x', exp: '2' },
      { type: 'text', text: ' + 5 = ?' },
    ])
    expect(parseMath('A = 3.14 × 4^2')).toContainEqual({ type: 'pow', base: '4', exp: '2' })
  })

  it('minus key: the signed algebra skills (and unknown future ones), not one- and two-step equations', () => {
    for (const k of ['evaluate_expressions', 'simplify_like_terms', 'equations_negatives_fractions', 'future_skill', undefined])
      expect(negativesPossible('algebra_1', '2x + 3 = 11', k), String(k)).toBe(true)
    for (const k of ['one_step_equations', 'two_step_equations']) expect(negativesPossible('algebra_1', 'x + 7 = 12', k), k).toBe(false)
    // a signed number in the question still brings the minus key
    expect(negativesPossible('algebra_1', '3x = −12', 'two_step_equations')).toBe(true)
    for (const k of ['perimeter', 'area_circle_circumference', 'pythagoras', undefined]) expect(negativesPossible('geometry', 'A = ?', k)).toBe(false)
    expect(negativesPossible('integers_powers', '2 + 3', 'anything')).toBe(true)
  })
})
