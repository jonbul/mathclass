/// <reference types="node" />
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import { figureModel, labelBox, type FigModel } from '@/utils/figure'
import { parseMath, spokenMath } from '@/utils/math'
import MathText from '@/components/MathText.vue'
import FigureView from '@/components/FigureView.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const tr = (k: string, p?: Record<string, unknown>) => i18n.global.t(k, (p ?? {}) as Record<string, string>)
const mt = (text: string) => mount(MathText, { props: { text }, global: { plugins: [i18n] } })

// ---------------------------------------------------------------- symbolic exponents
describe('MathText: symbolic exponents (cycle-13 leftover)', () => {
  it('parses x^n, x^(n − 1) and x^(n + 1) as powers', () => {
    expect(parseMath('x^n')).toEqual([{ type: 'pow', base: 'x', exp: 'n' }])
    expect(parseMath('x^(n − 1)')).toEqual([{ type: 'pow', base: 'x', exp: 'n − 1' }])
    expect(parseMath('x^(n + 1)/(n + 1)')).toEqual([{ type: 'frac', num: 'x^(n + 1)', den: 'n + 1' }])
    expect(parseMath('x^n/2')).toEqual([{ type: 'frac', num: 'x^n', den: '2' }])
    // numeric powers over a number keep their old rendering
    expect(parseMath('x^3/3')[0]).toEqual({ type: 'pow', base: 'x', exp: '3' })
    expect(parseMath('the derivative of x^n is n·x^(n − 1).')).toEqual([
      { type: 'text', text: 'the derivative of ' },
      { type: 'pow', base: 'x', exp: 'n' },
      { type: 'text', text: ' is n·' },
      { type: 'pow', base: 'x', exp: 'n − 1' },
      { type: 'text', text: '.' },
    ])
  })

  it('renders them as superscripts, no caret left', () => {
    for (const [text, exp] of [
      ['x^n', 'n'],
      ['d/dx x^(n − 1)', 'n − 1'],
      ['∫ x^n dx = x^(n + 1) + C', 'n + 1'],
    ] as const) {
      const w = mt(text)
      expect(w.text(), text).not.toContain('^')
      const sups = w.findAll('sup.m-exp').map((s) => s.text())
      expect(sups, text).toContain(exp)
    }
  })

  it('speaks them ("x to the power of n − 1")', () => {
    expect(spokenMath('x^(n − 1)', tr)).toBe('x to the power of n − 1')
    expect(spokenMath('x^n', tr)).toBe('x to the power of n')
  })

  it('keeps words and numeric powers as before', () => {
    expect(parseMath('x^2')).toEqual([{ type: 'pow', base: 'x', exp: '2' }])
    expect(parseMath('2^(−3)')).toEqual([{ type: 'pow', base: '2', exp: '−3' }])
    // a caret followed by a word is not a power
    expect(parseMath('x^nope').some((t) => t.type === 'pow')).toBe(false)
  })
})

// ---------------------------------------------------------------- graph tick halo
const GRAPH = { type: 'graph', x_range: [-2, 6], y_range: [-2, 8], x_step: 1, y_step: 2, poly: [3, -4, 1], points: [{ x: 3, y: 0, label: '(3, 0)' }], tangent_at: 3 }
// the y axis in the middle of the window: the parabola runs right through the y tick numbers
const STEEP = { type: 'graph', x_range: [-6, 6], y_range: [-3, 9], x_step: 1, y_step: 1, poly: [-2, 0, 1], points: [], tangent_at: -1 }

describe('graph: tick numbers sit on a plate over the curve (cycle-13 leftover)', () => {
  for (const [name, f] of Object.entries({ GRAPH, STEEP })) {
    it(`${name}: every tick number inside the plot has a plate drawn after the curve and tangent`, () => {
      const m = figureModel(f) as FigModel
      const cls = m.paths.map((p) => p.cls)
      const plates = m.paths.filter((p) => p.cls === 'tick-bg')
      expect(plates.length).toBeGreaterThan(0)
      const firstPlate = cls.indexOf('tick-bg')
      expect(firstPlate).toBeGreaterThan(cls.indexOf('curve'))
      if (cls.includes('tangent')) expect(firstPlate).toBeGreaterThan(cls.indexOf('tangent'))
      // marked dots stay on top of plates
      if (cls.includes('pt')) expect(cls.lastIndexOf('tick-bg')).toBeLessThan(cls.indexOf('pt'))
      // each y tick number left of a mid-window y axis is covered by a plate
      const W = Math.max(...m.outline.map((p) => p[0]))
      const H = Math.max(...m.outline.map((p) => p[1]))
      const yTicks = m.labels.filter((l) => l.cls.includes('lbl-tick') && l.anchor === 'end' && l.text !== '0')
      expect(yTicks.length).toBeGreaterThan(2)
      for (const l of yTicks) {
        const r = labelBox(l)
        if (r[0] < 0) continue
        // the part of the number inside the plot
        const b = [r[0], Math.max(r[1], 0), Math.min(r[2], W), Math.min(r[3], H)]
        const covered = plates.some((p) => {
          const n = p.d.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
          const xs = [n[0], n[2], n[4], n[6]]
          const ys = [n[1], n[3], n[5], n[7]]
          return Math.min(...xs) <= b[0] + 0.5 && Math.max(...xs) >= b[2] - 0.5 && Math.min(...ys) <= b[1] + 0.5 && Math.max(...ys) >= b[3] - 0.5
        })
        expect(covered, `${name} tick ${l.text}`).toBe(true)
      }
    })
  }

  it('plates never leave the plot (no light boxes on the page background in dark mode)', () => {
    // y axis on the left edge: its numbers sit outside the plot and get no plate
    const edge = { type: 'graph', x_range: [0, 10], y_range: [0, 20], x_step: 1, y_step: 2, poly: [1, 1.5], points: [] }
    const m = figureModel(edge) as FigModel
    const W = Math.max(...m.outline.map((p) => p[0]))
    const H = Math.max(...m.outline.map((p) => p[1]))
    for (const f of [edge, GRAPH, STEEP]) {
      const mm = figureModel(f) as FigModel
      for (const p of mm.paths.filter((x) => x.cls === 'tick-bg')) {
        const n = p.d.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
        const w = Math.max(...mm.outline.map((q) => q[0]))
        const h = Math.max(...mm.outline.map((q) => q[1]))
        for (let i = 0; i < n.length; i += 2) {
          expect(n[i]).toBeGreaterThanOrEqual(0)
          expect(n[i]).toBeLessThanOrEqual(w)
          expect(n[i + 1]).toBeGreaterThanOrEqual(0)
          expect(n[i + 1]).toBeLessThanOrEqual(h)
        }
      }
    }
    // the edge graph's y numbers are all outside the plot: no plate for them
    const yNums = m.labels.filter((l) => l.cls.includes('lbl-tick') && l.anchor === 'end')
    expect(yNums.length).toBeGreaterThan(0)
    expect(yNums.every((l) => labelBox(l)[2] <= 0)).toBe(true)
    expect(W).toBeGreaterThan(0)
    expect(H).toBeGreaterThan(0)
  })

  it('is styled in the plot colour, with the number halo in the plot colour too', () => {
    const css = read('../src/components/FigureView.vue')
    expect(css).toMatch(/\.tick-bg \{[^}]*fill: var\(--fig-plot\)/)
    expect(css).toMatch(/\.lbl-tick \{[^}]*stroke: var\(--fig-plot\)/)
  })

  it('renders the plates in the SVG, before (under) the numbers', () => {
    const w = mount(FigureView, { props: { figure: STEEP }, global: { plugins: [i18n] } })
    const html = w.html()
    expect(w.findAll('path.tick-bg').length).toBeGreaterThan(0)
    expect(html.lastIndexOf('tick-bg')).toBeLessThan(html.indexOf('<text'))
  })
})
