/**
 * Cycle 27 — world 13 figures (docs/API.md "Figures" → `graph`, since cycle 27): circles drawn to
 * scale on square cells and clipped to the window, vector arrows whose head points exactly at the
 * tip, and screen-reader descriptions that say what is drawn (centre and radius; arrow name, start
 * and end) and never a computed answer (no length, components, sum or dot product). Also the
 * world 13 notation read aloud (u · v, |u|, m⊥, u ⊥ v).
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { circleRuns, CIRCLE_SAMPLES, figureModel, toFigure, type FigModel, type GraphFigure, type Pt } from '@/utils/figure'
import { describeFigure } from '@/utils/figureSpeech'
import { speakMath, symbolSegments, tFor } from '@/utils/speech'
import { negativesPossible } from '@/utils/answer'
import FigureView from '@/components/FigureView.vue'

const CIRCLE = {
  type: 'graph',
  x_range: [-4, 8],
  y_range: [-9, 3],
  x_step: 1,
  y_step: 1,
  points: [{ x: 2, y: -3, label: 'C' }],
  circles: [{ cx: 2, cy: -3, r: 5 }],
}
const VECTORS = {
  type: 'graph',
  x_range: [-2, 7],
  y_range: [-3, 6],
  x_step: 1,
  y_step: 1,
  points: [],
  vectors: [
    { from: [0, 0], to: [3, 4], label: 'u' },
    { from: [3, 4], to: [5, 1], label: 'v' },
  ],
}

/** Drawing-space path numbers → data space (inverse of the graph frame). */
function pathPoints(m: FigModel, cls: string): Pt[][] {
  const { x0, y0, kx, ky } = m.frame!
  return m.paths
    .filter((p) => p.cls === cls)
    .map((p) => {
      const nums = (p.d.match(/-?\d+(\.\d+)?/g) ?? []).map(Number)
      const out: Pt[] = []
      for (let i = 0; i + 1 < nums.length; i += 2) out.push([(nums[i] - x0) / kx, (y0 - nums[i + 1]) / ky])
      return out
    })
}

describe('graph circles (cycle 27)', () => {
  it('parses circles; bad ones are skipped, ones wholly outside the window dropped', () => {
    const f = toFigure({ ...CIRCLE, circles: [...CIRCLE.circles, { cx: 1, cy: 1 }, { cx: 1, cy: 1, r: -2 }, { cx: 'a', cy: 1, r: 1 }, { cx: 40, cy: 0, r: 2 }] }) as GraphFigure
    expect(f.circles).toEqual([{ cx: 2, cy: -3, r: 5 }])
    expect((toFigure({ ...CIRCLE, circles: undefined }) as GraphFigure).circles).toBeUndefined()
  })

  it('drawn round, to scale (square cells), centred at (cx, cy)', () => {
    const m = figureModel(CIRCLE)!
    expect(m.frame!.kx).toBeCloseTo(m.frame!.ky, 9)
    const [pts] = pathPoints(m, 'gcircle')
    expect(pts.length).toBeGreaterThan(CIRCLE_SAMPLES)
    // every drawn point is on the circle (path numbers are rounded to 0.1 px)
    for (const p of pts) expect(Math.abs(Math.hypot(p[0] - 2, p[1] + 3) - 5)).toBeLessThan(0.1 / m.frame!.kx + 1e-6)
    // it really goes all the way round
    const xs = pts.map((p) => p[0])
    const ys = pts.map((p) => p[1])
    expect(Math.min(...xs)).toBeCloseTo(-3, 1)
    expect(Math.max(...xs)).toBeCloseTo(7, 1)
    expect(Math.min(...ys)).toBeCloseTo(-8, 1)
    expect(Math.max(...ys)).toBeCloseTo(2, 1)
  })

  it('clipped to the window: only the arcs inside, ending on the edge', () => {
    const runs = circleRuns({ cx: 0, cy: 0, r: 5 }, [-3, 8], [-8, 8])
    expect(runs.length).toBe(1)
    for (const r of runs) for (const p of r) expect(p[0]).toBeGreaterThanOrEqual(-3 - 1e-9)
    // both ends on x = −3, at y = ±4
    const r = runs[0]
    expect(r[0][0]).toBeCloseTo(-3, 6)
    expect(r[r.length - 1][0]).toBeCloseTo(-3, 6)
    expect(new Set([Math.round(r[0][1]), Math.round(r[r.length - 1][1])])).toEqual(new Set([4, -4]))
    const m = figureModel({ ...CIRCLE, circles: [{ cx: 6, cy: 0, r: 4 }] })!
    for (const run of pathPoints(m, 'gcircle')) for (const p of run) {
      // the clip window is padded by the stroke width (3px)
      expect(p[0]).toBeLessThanOrEqual(8 + 3 / m.frame!.kx + 0.05)
      expect(p[1]).toBeLessThanOrEqual(3 + 3 / m.frame!.kx + 0.05)
    }
  })

  it('screen readers: the centre and the radius, as drawn, in every language', () => {
    expect(describeFigure(CIRCLE, 'en')).toContain('a circle with centre (2, minus 3) and radius 5')
    for (const loc of LOCALES) {
      const d = describeFigure(CIRCLE, loc)
      expect(d, loc).toMatch(/5/)
      expect(d, loc).not.toContain('figure.')
      // never the equation (that is what "which equation" questions ask)
      expect(d, loc).not.toMatch(/25|\^2|²/)
    }
  })
})

describe('graph vectors (cycle 27)', () => {
  it('parses vectors ([x, y] ends, optional label); bad and zero ones skipped', () => {
    const f = toFigure({ ...VECTORS, vectors: [...VECTORS.vectors, { from: [1, 1], to: [1, 1] }, { from: [0, 0] }, { from: [0, 0], to: [30, 0] }, { from: { x: 1, y: 2 }, to: [2, 2] }] }) as GraphFigure
    expect(f.vectors).toEqual([
      { from: [0, 0], to: [3, 4], label: 'u' },
      { from: [3, 4], to: [5, 1], label: 'v' },
      { from: [1, 2], to: [2, 2] },
    ])
  })

  it('arrow: shaft from the tail, head point exactly on the tip, square cells', () => {
    const m = figureModel(VECTORS)!
    expect(m.frame!.kx).toBeCloseTo(m.frame!.ky, 9)
    const shafts = pathPoints(m, 'vec')
    const heads = pathPoints(m, 'vec-head')
    expect(shafts).toHaveLength(2)
    expect(heads).toHaveLength(2)
    const tol = 0.1 / m.frame!.kx + 1e-6
    // u: from (0, 0) toward (3, 4); the head's first point is the tip
    expect(shafts[0][0][0]).toBeCloseTo(0, 1)
    expect(shafts[0][0][1]).toBeCloseTo(0, 1)
    expect(Math.abs(heads[0][0][0] - 3)).toBeLessThan(tol)
    expect(Math.abs(heads[0][0][1] - 4)).toBeLessThan(tol)
    expect(Math.abs(heads[1][0][0] - 5)).toBeLessThan(tol)
    expect(Math.abs(heads[1][0][1] - 1)).toBeLessThan(tol)
    // the shaft runs along the vector's direction and stops at the head's base
    const s = shafts[0]
    const dir = Math.atan2(s[1][1] - s[0][1], s[1][0] - s[0][0])
    expect(dir).toBeCloseTo(Math.atan2(4, 3), 1)
    expect(Math.hypot(s[1][0], s[1][1])).toBeLessThan(5)
    // names next to the middle of each arrow
    const names = m.labels.filter((l) => l.cls.includes('lbl-vec')).map((l) => l.text)
    expect(names).toEqual(['u', 'v'])
  })

  it('screen readers: names, starts and ends only — never components, lengths or sums', () => {
    const d = describeFigure(VECTORS, 'en')
    expect(d).toContain('arrow u from (0, 0) to (3, 4)')
    expect(d).toContain('arrow v from (3, 4) to (5, 1)')
    // |u| = 5, u + v = (5, 1) is drawn only as v's end; (2, −3) = v's components; u · v = 3
    expect(d).not.toMatch(/length|\(2, minus 3\)|\(5, 5\)/)
    for (const loc of LOCALES) {
      const t = describeFigure(VECTORS, loc)
      expect(t, loc).toContain('(3, 4)')
      expect(t, loc).not.toContain('figure.')
    }
    expect(describeFigure({ ...VECTORS, vectors: [{ from: [0, 0], to: [2, 1] }] }, 'es')).toContain('una flecha de (0, 0) a (2, 1)')
  })

  it('FigureView renders circles and arrows, one labelled image, no inline styles', () => {
    for (const fig of [CIRCLE, VECTORS]) {
      const w = mount(FigureView, { props: { figure: fig }, global: { plugins: [i18n] } })
      expect(w.findAll('[role="img"]')).toHaveLength(1)
      expect(w.find(fig === CIRCLE ? 'path.gcircle' : 'path.vec-head').exists()).toBe(true)
      expect(w.html()).not.toContain('style=')
      w.unmount()
    }
  })

  it('fits a 390px phone: the 21 × 21 window stays inside the drawing width', () => {
    const m = figureModel({ type: 'graph', x_range: [-10, 10], y_range: [-10, 10], x_step: 1, y_step: 1, points: [{ x: -9, y: 9, label: 'A' }], vectors: [{ from: [-10, -10], to: [10, 10], label: 'u' }], circles: [{ cx: 0, cy: 0, r: 10 }] })!
    expect(m.width).toBeLessThanOrEqual(342)
    for (const l of m.labels) expect(l.text).not.toBe('')
  })
})

describe('world 13 notation read aloud (cycle 27)', () => {
  it('u · v with spaces is a dot product; a·x stays times; the Catalan l·l is a letter', () => {
    expect(speakMath('u · v = ?', 'en')).toBe('u dot v equals ?')
    expect(speakMath('a·x', 'en')).toContain('times')
    expect(speakMath('paral·lela', 'ca')).toBe('paral·lela')
    expect(symbolSegments('u · v', tFor('en'))).toEqual([{ text: 'u ' }, { text: '·', word: 'dot' }, { text: ' v' }])
  })

  it('|u| is a length; m⊥ / m∥ are slope names; u ⊥ v a relation — in every language', () => {
    expect(speakMath('u = (3, 4) → |u| = ?', 'en')).toBe('u equals (3, 4) then the length of u equals ?')
    expect(speakMath('y = 2x + 1 → m⊥ = ?', 'en')).toContain('m perpendicular equals ?')
    expect(speakMath('y = 2x + 1 → m∥ = ?', 'en')).toContain('m parallel equals ?')
    expect(speakMath('u ⊥ v', 'en')).toBe('u is perpendicular to v')
    expect(symbolSegments('|AB| = ?', tFor('es'))).toEqual([{ text: '|AB|', word: 'el módulo de AB' }, { text: ' = ?' }])
    for (const loc of LOCALES) {
      const s = speakMath('|u|, u · v, m⊥, m∥, u ⊥ v', loc)
      expect(s, loc).not.toMatch(/[|⊥∥]|math\./)
    }
  })

  it('answers of world 13 may be negative (slopes, components, dot products)', () => {
    expect(negativesPossible('coordinates', 'u = (2, 3), v = (4, 1) → u · v = ?', 'vector_length_dot')).toBe(true)
    expect(negativesPossible('coordinates', 'A(1, 2), B(3, 8) → m = ?', 'line_equations')).toBe(true)
  })
})
