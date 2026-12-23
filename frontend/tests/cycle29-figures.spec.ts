/// <reference types="node" />
/**
 * Cycle 29 — world 15 shaded regions (docs/API.md "Figures" → `graph.areas`): the region under a
 * curve (split at the root where it crosses the axis) or between a parabola and a line, filled
 * translucently over the grid and under the axes, curves and points, light and dark. The
 * screen-reader text says what is drawn — the window, the curve(s), "a shaded region from x = 0 to
 * x = 2" — and never the area (it is the answer).
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { figureModel, isStraight, labelBox, toFigure, type FigModel, type GraphFigure, type Pt } from '@/utils/figure'
import { describeFigure } from '@/utils/figureSpeech'
import FigureView from '@/components/FigureView.vue'

// a variable path: Vite rewrites `new URL('<literal>', import.meta.url)` into an asset URL
const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const FIGURE_VIEW_SRC = read('../src/components/FigureView.vue')
const r2 = (n: number) => Math.round(n * 100) / 100
/** The region between y = f(x) and the x-axis from a to b, as the backend sends it. */
const region = (f: (x: number) => number, a: number, b: number, n = 20) => ({
  from: a,
  to: b,
  points: [[a, 0], ...Array.from({ length: n + 1 }, (_, i) => [r2(a + ((b - a) * i) / n), r2(f(a + ((b - a) * i) / n))]), [b, 0]],
})

/** y = x² − 4 on 0 ≤ x ≤ 3: below the axis up to 2, above after it (area 23/3 — never spoken). */
const CROSSING = {
  type: 'graph',
  x_range: [-1, 4],
  y_range: [-5, 6],
  x_step: 1,
  y_step: 6,
  poly: [-4, 0, 1],
  points: [],
  areas: [region((x) => x * x - 4, 0, 2), region((x) => x * x - 4, 2, 3, 10)],
}
/** y = x² and y = 2x enclose 0 ≤ x ≤ 2 (area 4/3). */
const BETWEEN = {
  type: 'graph',
  x_range: [-1, 3],
  y_range: [-1, 5],
  x_step: 1,
  y_step: 5,
  poly: [0, 0, 1],
  points: [],
  curves: [{ points: [[-0.5, -1], [2.5, 5]] }],
  areas: [
    {
      from: 0,
      to: 2,
      points: [
        ...Array.from({ length: 11 }, (_, i) => [r2(i / 5), r2(2 * (i / 5))]),
        ...Array.from({ length: 11 }, (_, i) => [r2(2 - i / 5), r2((2 - i / 5) ** 2)]),
      ],
    },
  ],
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

describe('graph areas (cycle 29)', () => {
  it('parses areas; a broken entry (from ≥ to, too few or bad points) is dropped whole', () => {
    const f = toFigure(CROSSING) as GraphFigure
    expect(f.areas).toHaveLength(2)
    expect(f.areas![0]).toMatchObject({ from: 0, to: 2 })
    expect(f.areas![0].points[0]).toEqual([0, 0])
    const bad = toFigure({
      ...CROSSING,
      areas: [
        { from: 2, to: 0, points: [[0, 0], [1, 1], [2, 0]] },
        { from: 0, to: 2, points: [[0, 0], [1, 1]] },
        { from: 0, to: 2, points: [[0, 0], [1, 'x'], [2, 0]] },
        { from: 0, to: 1, points: [[0, 0], [0.5, 1], [1, 0]] },
      ],
    }) as GraphFigure
    expect(bad.areas).toHaveLength(1)
    expect(bad.areas![0].to).toBe(1)
    // no areas field: none
    expect((toFigure({ ...CROSSING, areas: undefined }) as GraphFigure).areas).toBeUndefined()
  })

  it('draws one filled polygon per region, over the grid and under the axes, curve and points', () => {
    const m = figureModel(toFigure(CROSSING)!)!
    const order = m.paths.map((p) => p.cls)
    expect(order.filter((c) => c === 'garea')).toHaveLength(2)
    const firstArea = order.indexOf('garea')
    expect(firstArea).toBeGreaterThan(order.indexOf('plot'))
    expect(firstArea).toBeGreaterThan(order.indexOf('grid'))
    expect(firstArea).toBeLessThan(order.indexOf('axis'))
    expect(order.lastIndexOf('garea')).toBeLessThan(order.indexOf('curve'))
    // the polygon is the region as sent: closed, its vertices on the curve and the axis
    const [below, above] = pathPoints(m, 'garea')
    expect(m.paths.find((p) => p.cls === 'garea')!.d.trim().endsWith('Z')).toBe(true)
    for (const [x, y] of below.slice(1, -1)) expect(y).toBeCloseTo(x * x - 4, 1)
    for (const [, y] of below) expect(y).toBeLessThanOrEqual(0.01)
    for (const [, y] of above) expect(y).toBeGreaterThanOrEqual(-0.01)
    // inside the window
    for (const [x, y] of [...below, ...above]) {
      expect(x).toBeGreaterThanOrEqual(-1 - 1e-6)
      expect(x).toBeLessThanOrEqual(4 + 1e-6)
      expect(y).toBeGreaterThanOrEqual(-5 - 1e-6)
      expect(y).toBeLessThanOrEqual(6 + 1e-6)
    }
  })

  it('between a parabola and a line: both drawn, the region between them shaded', () => {
    const m = figureModel(toFigure(BETWEEN)!)!
    expect(m.paths.filter((p) => p.cls === 'curve')).toHaveLength(2)
    expect(m.paths.filter((p) => p.cls === 'garea')).toHaveLength(1)
    expect(isStraight([[-0.5, -1], [2.5, 5]])).toBe(true)
    expect(isStraight([[0, 0], [1, 1], [2, 4]])).toBe(false)
  })

  it('screen readers hear what is drawn — never an area value', () => {
    expect(describeFigure(CROSSING, 'en')).toBe(
      'Coordinate graph: x from minus 1 to 4, y from minus 5 to 6, a parabola, a shaded region from x = 0 to x = 2, a shaded region from x = 2 to x = 3.',
    )
    expect(describeFigure(BETWEEN, 'en')).toContain('a parabola, a straight line, a shaded region from x = 0 to x = 2')
    for (const loc of LOCALES) {
      const s = describeFigure(CROSSING, loc)
      expect(s, loc).not.toMatch(/23|7[.,]6|7[.,]7/)
      expect((s.match(/x = 2/g) ?? []).length, loc).toBe(2)
      const b = describeFigure(BETWEEN, loc)
      expect(b, loc).not.toMatch(/4\/3|1[.,]33/)
    }
    expect(describeFigure(CROSSING, 'es')).toContain('una región sombreada de x = 0 a x = 2')
    expect(describeFigure(CROSSING, 'eu')).toContain('x = 0 eta x = 2 arteko eremu itzaleztatua')
  })

  it('FigureView: one labelled image; the shaded fill is translucent in light and dark', () => {
    const w = mount(FigureView, { props: { figure: CROSSING, locale: 'en' }, global: { plugins: [i18n] } })
    expect(w.findAll('path.garea')).toHaveLength(2)
    expect(w.html()).not.toContain('style=')
    w.unmount()
    const css = FIGURE_VIEW_SRC
    expect(css).toMatch(/\.garea \{[^}]*fill: var\(--fig-shade\)[^}]*fill-opacity: 0\.\d+/)
    const light = css.slice(0, css.indexOf(":root[data-theme='dark'] .fig {"))
    const dark = css.slice(css.indexOf(":root[data-theme='dark'] .fig {"))
    expect(light).toContain('--fig-shade:')
    expect(dark.slice(0, dark.indexOf('}'))).toContain('--fig-shade:')
  })
})

describe('world 15 optimisation figures: symbolic labels (docs/API.md: rect / cuboid with "x", "60 − 2x")', () => {
  const FENCE = { type: 'rect', w: 8, h: 3, labels: { w: '60 − 2x', h: 'x' } }
  const BOX = { type: 'cuboid', l: 6, w: 3, h: 2, labels: { l: '24 − 2x', w: '9 − 2x', h: 'x' } }
  it.each([FENCE, BOX])('%o: every label inside the drawing, read aloud as maths', (fig) => {
    const m = figureModel(fig)!
    const [vx, vy, vw, vh] = m.viewBox.split(' ').map(Number)
    for (const l of m.labels) {
      const b = labelBox(l)
      expect(b[0], l.text).toBeGreaterThanOrEqual(vx - 0.5)
      expect(b[2], l.text).toBeLessThanOrEqual(vx + vw + 0.5)
      expect(b[1], l.text).toBeGreaterThanOrEqual(vy - 0.5)
      expect(b[3], l.text).toBeLessThanOrEqual(vy + vh + 0.5)
    }
    expect(m.labels.map((l) => l.text).join(' ')).toContain('− 2x')
    const s = describeFigure(fig, 'en')
    expect(s).toContain('minus 2 x')
  })
})
