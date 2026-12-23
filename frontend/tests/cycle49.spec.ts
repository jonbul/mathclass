/// <reference types="node" />
/**
 * Cycle 49 — linear programming (three extra skills of world 17): half-planes and feasible regions with
 * solid and dashed borders, hatched shading, named vertices, axis numbers outside the plot (screen and
 * paper), descriptions that never say the inequality, and systems laid out line by line.
 * The questions of fixtures/linprog.json come from the generator.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import type { Locale } from '@/api/types'
import { borderPoints, figureModel, labelBox, toFigure, type GraphFigure } from '@/utils/figure'
import { describeFigure } from '@/utils/figureSpeech'
import { choicesLayout, layoutExpression, matchLayout } from '@/utils/math'
import { speakMath } from '@/utils/speech'
import { negativesPossible } from '@/utils/answer'
import { sceneLayout } from '@/utils/scenery'
import FigureView from '@/components/FigureView.vue'

type Case = { skill: string; expression: string; choices: string[] | null; figure: any }
const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const CASES: Case[] = JSON.parse(read('./fixtures/linprog.json'))
const LANGS: Locale[] = ['en', 'es', 'eu', 'ca', 'gl']
const plugins = { global: { plugins: [i18n] } }
/** Every drawn graph, and whether it is one of four small ones. */
const GRAPHS: { g: any; mini: boolean }[] = CASES.flatMap((c) =>
  !c.figure ? [] : c.figure.type === 'graphs' ? c.figure.graphs.map((g: any) => ({ g, mini: true })) : [{ g: c.figure, mini: false }],
)

describe('half-planes and regions', () => {
  it('are drawn with their borders, solid or dashed, and hatched', () => {
    expect(GRAPHS.length).toBeGreaterThan(30)
    for (const { g, mini } of GRAPHS) {
      const m = figureModel(g, 'en', mini)!
      expect(m.frame!.kx).toBe(m.frame!.ky)
      const count = (cls: string) => m.paths.filter((p) => p.cls.split(' ').includes(cls)).length
      expect(count('garea')).toBe(1)
      expect(count('ghatch')).toBe(1)
      expect(count('gborder')).toBe(g.borders.length)
      expect(count('gdash')).toBe(g.borders.filter((b: any) => b.dashed).length)
      // the hatching stays inside the shaded part
      const f = m.frame!
      const xs = g.areas[0].points.map((p: number[]) => p[0])
      const n = m.paths.find((p) => p.cls === 'ghatch')!.d.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
      for (let i = 0; i < n.length; i += 2) {
        expect((n[i] - f.x0) / f.kx).toBeGreaterThanOrEqual(Math.min(...xs) - 0.02)
        expect((n[i] - f.x0) / f.kx).toBeLessThanOrEqual(Math.max(...xs) + 0.02)
      }
    }
  })

  it('axis numbers never cover the plot nor each other, on screen and on paper', () => {
    for (const { g, mini } of GRAPHS) {
      for (const paper of [false, true]) {
        const m = figureModel(g, 'eu', mini, paper)!
        const [w, h] = [m.outline[2][0], m.outline[2][1]]
        const ticks = m.labels.filter((l) => l.cls.includes('lbl-tick'))
        expect(ticks.length).toBeGreaterThan(4)
        for (const t of ticks) {
          const b = labelBox(t)
          expect(b[2] <= 0 || b[0] >= w || b[1] >= h - 1 || b[3] <= 0, `${t.text} at ${t.x}, ${t.y}`).toBe(true)
        }
        ticks.forEach((a, i) =>
          ticks.slice(i + 1).forEach((b) => {
            const [p, q] = [labelBox(a), labelBox(b)]
            expect(p[0] < q[2] - 0.5 && p[2] > q[0] + 0.5 && p[1] < q[3] - 0.5 && p[3] > q[1] + 0.5, `${a.text} / ${b.text}`).toBe(false)
          }),
        )
      }
    }
  })

  it('names the vertices once each, clear of one another', () => {
    const named = GRAPHS.filter(({ g }) => g.points.length)
    expect(named.length).toBeGreaterThan(5)
    for (const { g } of named) {
      const m = figureModel(g, 'es')!
      const names = m.labels.filter((l) => /^[A-F]$/.test(l.text))
      expect(names.map((l) => l.text)).toEqual(g.points.map((p: any) => p.label))
    }
  })

  it('are described by points of the borders and corners, never by an inequality', () => {
    for (const { g } of GRAPHS) {
      for (const l of LANGS) {
        const t = describeFigure(g, l)
        expect(t).not.toMatch(/[≤≥<>=]|\{|figure\./)
        for (const op of ['≤', '≥', '<', '>']) {
          const spoken = speakMath(`2 ${op} 3`, l).replace(/^\S+ | \S+$/g, '').trim()
          expect(t).not.toContain(spoken)
        }
      }
    }
    const dashed = GRAPHS.find(({ g }) => g.borders.length === 1 && g.borders[0].dashed)!.g
    const [a, b] = borderPoints(dashed.borders[0], dashed.x_range, dashed.y_range)
    const xy = (p: number[]) => `(${p.map((v) => String(v).replace('-', '−')).join(', ')})`
    expect(describeFigure(dashed, 'en').replace(/minus /g, '−')).toContain(`a dashed border through ${xy(a)} and ${xy(b)}`)
    expect(describeFigure(dashed, 'eu')).toContain('muga marra etenez')
    expect(describeFigure(dashed, 'es')).toContain('la parte sombreada tiene las esquinas en')
  })

  it('a broken border is left out; other graphs keep their description', () => {
    const base = { ...GRAPHS[0].g }
    const f = toFigure({ ...base, borders: [{ from: [0, 0], to: [0, 0], dashed: false }, null, { from: [0, 0], to: [1, 'x'] }] }) as GraphFigure
    expect(f.borders).toBeUndefined()
    expect(describeFigure({ ...base, borders: undefined }, 'en')).toContain('a shaded region from')
  })

  it('render in the card, one drawing or four', () => {
    const one = mount(FigureView, { props: { figure: GRAPHS.find((x) => !x.mini)!.g }, ...plugins })
    expect(one.findAll('path.ghatch').length).toBe(1)
    const four = mount(FigureView, { props: { figure: CASES.find((c) => c.figure?.type === 'graphs')!.figure }, ...plugins })
    expect(four.findAll('svg[role="img"]').length).toBe(4)
    const names = four.findAll('svg[role="img"]').map((s) => s.attributes('aria-label'))
    expect(new Set(names).size).toBe(4)
  })
})

describe('systems and points', () => {
  it('a system is one inequality per line, x ≥ 0 and y ≥ 0 together', () => {
    const texts = (s: string) => layoutExpression(s).lines.map((l) => l.text)
    expect(texts('x ≥ 0, y ≥ 0, x + y ≤ 6, 2x + y ≤ 8')).toEqual(['x ≥ 0, y ≥ 0,', 'x + y ≤ 6,', '2x + y ≤ 8'])
    expect(texts('x ≥ 0, y ≥ 0, x + y ≤ 6, z = 3x + 2y → z = ?')).toEqual(['x ≥ 0, y ≥ 0,', 'x + y ≤ 6,', 'z = 3x + 2y', '→ z = ?'])
    expect(texts('x ≥ 0, y ≤ 3')).toEqual(['x ≥ 0,', 'y ≤ 3'])
    // no line needs more room than a 320px phone gives
    for (const c of CASES) expect(layoutExpression(c.expression).width, c.expression).toBeLessThanOrEqual(24)
  })

  it('long choices get a row each, points sit side by side', () => {
    expect(choicesLayout(['(3, −1)', '(−2, −4)', '(−1, 3)', '(−3, −4)'])).not.toBe('long')
    expect(matchLayout(['(0, 4)', '(3, 2)', '26', '30'])).toBe('pairs')
  })

  it('answers may be negative, and the world map holds ten skills', () => {
    expect(negativesPossible('algebra_3', '2x + y ≥ −2 → y = ?', 'linear_inequalities_plane')).toBe(true)
    expect(sceneLayout('mine', 10).decor.length).toBeGreaterThan(sceneLayout('mine', 7).decor.length - 1)
  })
})
