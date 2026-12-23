/**
 * Cycle 28 — world 14 graph curves (docs/API.md "Figures" → `graph.curves`): a sampled exponential
 * curve (growth or decay) drawn like `poly`, clipped to the window; the screen-reader text says
 * the window, "a curve rising / falling" and the drawn points — never a value read off the curve.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { figureModel, polylineRuns, toFigure, type FigModel, type GraphFigure, type Pt } from '@/utils/figure'
import { describeFigure } from '@/utils/figureSpeech'
import FigureView from '@/components/FigureView.vue'

const samples = (f: (x: number) => number, x1: number, n: number) =>
  Array.from({ length: n + 1 }, (_, i) => {
    const x = (x1 * i) / n
    return [x, Math.round(f(x) * 100) / 100]
  })

/** N(t) = 300 × 2^t on [0, 4] × [0, 5000] (the 4800 at t = 4 is what is asked: never spoken). */
const GROWTH = {
  type: 'graph',
  x_range: [0, 4],
  y_range: [0, 5000],
  x_step: 1,
  y_step: 500,
  points: [{ x: 0, y: 300 }],
  curves: [{ points: samples((x) => 300 * 2 ** x, 4, 16) }],
}
/** m(t) = 640 × (1/2)^t on [0, 5] × [0, 700]. */
const DECAY = {
  type: 'graph',
  x_range: [0, 5],
  y_range: [0, 700],
  x_step: 1,
  y_step: 100,
  points: [{ x: 0, y: 640 }],
  curves: [{ points: samples((x) => 640 * 0.5 ** x, 5, 20) }],
}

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

describe('graph curves (cycle 28)', () => {
  it('parses curves: [x, y] pairs with x increasing; broken curves are dropped whole', () => {
    const f = toFigure(GROWTH) as GraphFigure
    expect(f.curves).toHaveLength(1)
    expect(f.curves![0].points[0]).toEqual([0, 300])
    expect(f.curves![0].points).toHaveLength(17)
    const bad = toFigure({
      ...GROWTH,
      curves: [{ points: [[0, 1], [1, 'a']] }, { points: [[0, 1], [0, 2]] }, { points: [[0, 1]] }, 'x', { points: [[1, 2], [0, 3]] }],
    }) as GraphFigure
    expect(bad.curves).toBeUndefined()
    expect((toFigure({ ...GROWTH, curves: undefined }) as GraphFigure).curves).toBeUndefined()
  })

  it('drawn like poly (the curve class), through the given points, inside the window', () => {
    const m = figureModel(GROWTH)!
    const runs = pathPoints(m, 'curve')
    expect(runs).toHaveLength(1)
    const pts = runs[0]
    expect(pts[0][0]).toBeCloseTo(0, 1)
    expect(pts[0][1]).toBeCloseTo(300, -1)
    expect(pts[pts.length - 1][1]).toBeCloseTo(4800, -1)
    for (const p of pts) {
      expect(p[0]).toBeGreaterThanOrEqual(-0.01)
      expect(p[0]).toBeLessThanOrEqual(4.01)
      expect(p[1]).toBeLessThanOrEqual(5000.5)
    }
    // the axes are not to scale (a tall window): it still fits the usual graph height
    const h = Math.max(...m.paths.filter((p) => p.cls === 'plot').flatMap((p) => (p.d.match(/-?\d+(\.\d+)?/g) ?? []).map(Number)))
    expect(h).toBeLessThanOrEqual(260)
  })

  it('a curve that leaves the window stops exactly on its edge', () => {
    const runs = polylineRuns([[0, 1], [1, 2], [2, 4], [3, 8]], [0, 0, 3, 5])
    expect(runs).toHaveLength(1)
    const last = runs[0][runs[0].length - 1]
    expect(last[1]).toBeCloseTo(5, 9)
    expect(last[0]).toBeCloseTo(2.25, 9)
    expect(polylineRuns([[0, 9], [1, 9]], [0, 0, 3, 5])).toEqual([])
  })

  it('screen-reader text: rising or falling, the start point, never a value read off the curve', () => {
    const g = describeFigure(GROWTH, 'en')
    expect(g).toContain('a curve rising from left to right')
    expect(g).toContain('(0, 300)')
    expect(g).not.toContain('4800')
    expect(g).not.toContain('2400')
    const d = describeFigure(DECAY, 'en')
    expect(d).toContain('a curve falling from left to right')
    expect(d).not.toContain('20')
    for (const loc of LOCALES) {
      const s = describeFigure(GROWTH, loc)
      expect(s, loc).not.toContain('figure.')
      expect(s, loc).not.toBe(describeFigure(DECAY, loc))
    }
    expect(describeFigure(GROWTH, 'ca')).toContain('d’esquerra')
  })

  it('FigureView draws the curve and labels the figure', () => {
    const w = mount(FigureView, { props: { figure: GROWTH }, global: { plugins: [i18n] } })
    expect(w.find('path.curve').exists()).toBe(true)
    expect(w.html()).toContain('a curve rising from left to right')
    w.unmount()
  })
})
