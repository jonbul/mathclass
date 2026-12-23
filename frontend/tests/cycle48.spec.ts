/// <reference types="node" />
/**
 * Cycle 48 — world 18 (the study of functions): its scene, colour, reward and planet; graphs with
 * asymptotes (dashed, named, never crossed by a branch); four small graphs to choose from; one-sided
 * limits; statements as choices; descriptions for screen readers that do not give the answer.
 * The questions of fixtures/world18.json come from the generator.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import type { Locale } from '@/api/types'
import { MAP_SCENES, WORLD_THEMES, worldScene, worldTheme } from '@/utils/worlds'
import { croppedOnPhone, MOTIFS, sceneLayout } from '@/utils/scenery'
import { CELEBRATION_STYLE, REWARD_SHAPES, rewardFor } from '@/utils/rewards'
import { PLANET_WORLDS } from '@/utils/avatarArt'
import { negativesPossible } from '@/utils/answer'
import { curveTurn, figureModel, MINI_GRAPH, toFigure, type FigModel, type GraphFigure } from '@/utils/figure'
import { describeFigure } from '@/utils/figureSpeech'
import { matchLayout, parseMath } from '@/utils/math'
import { speakMath } from '@/utils/speech'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'
import PlanetArt from '@/components/PlanetArt.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import FigureView from '@/components/FigureView.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const Q = JSON.parse(read('./fixtures/world18.json')) as Record<'hyperbolas' | 'cubics' | 'oblique' | 'opening', any>
const LANGS: Locale[] = ['en', 'es', 'eu', 'ca', 'gl']
const plugins = { global: { plugins: [i18n] } }

describe('world 18: the glider valley', () => {
  it('has its own scene, colour, reward and planet', () => {
    expect(worldScene('function_study')).toBe('gliders')
    expect(MAP_SCENES).toContain('gliders')
    expect(worldTheme('function_study', 0)).toEqual({ name: 'petrol', icon: 'f″' })
    expect(new Set(WORLD_THEMES.map((t) => t.name)).size).toBe(WORLD_THEMES.length)
    expect(rewardFor('function_study')).toBe('glider')
    expect(REWARD_SHAPES.glider.length).toBeGreaterThan(2)
    expect(CELEBRATION_STYLE.glider).toBe('sail')
    expect(PLANET_WORLDS.at(-1)).toBe('function_study')
    expect(negativesPossible('function_study', 'f(x) = 2/(x + 1) → x = ?', 'asymptotes')).toBe(true)
  })

  it('draws every motif inside the screen, a banner and a planet', () => {
    const w = mount(WorldScenery, { props: { scene: 'gliders', count: 7 } })
    for (const kind of new Set(MOTIFS.gliders)) expect(w.findAll(`g.m-${kind}`).length, kind).toBeGreaterThan(0)
    expect(w.html()).not.toContain('style=')
    for (const d of sceneLayout('gliders', 7).decor) expect(croppedOnPhone(d.x)).toBe(false)
    const banner = mount(WorldBanner, { props: { scene: 'gliders' } })
    expect(banner.element.querySelectorAll('*').length).toBeGreaterThan(12)
    const planet = mount(PlanetArt, { props: { scene: 'gliders', state: 'current', percent: 40 } })
    expect(planet.find('.pa-motif').element.children.length).toBe(2)
  })

  it('light and dark palettes', () => {
    const files: [string, string[]][] = [
      ['../src/components/WorldScenery.vue', ['.sc-gliders {']],
      ['../src/components/WorldBanner.vue', ['.bn-gliders {']],
      ['../src/views/LearnView.vue', ['.scene-gliders {', '.theme-petrol {']],
    ]
    for (const [file, sels] of files) {
      for (const s of sels) {
        expect(read(file)).toContain(`\n${s}`)
        expect(read(file)).toContain(`:root[data-theme='dark'] ${s}`)
      }
    }
  })
})

/** The runs of a drawn curve in data coordinates. */
function runs(m: FigModel, cls: string): [number, number][][] {
  const f = m.frame!
  return m.paths
    .filter((p) => p.cls === cls)
    .flatMap((p) => p.d.split('M').filter((s) => s.trim()))
    .map((s) => {
      const n = s.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
      return Array.from({ length: n.length / 2 }, (_, i) => [(n[2 * i] - f.x0) / f.kx, (f.y0 - n[2 * i + 1]) / f.ky] as [number, number])
    })
}

describe('graphs with asymptotes', () => {
  it('two branches, one on each side of the dashed vertical line, never across it', () => {
    for (const fig of [Q.oblique.figure, ...Q.hyperbolas.figure.graphs]) {
      const m = figureModel(fig)!
      const c = fig.lines.find((l: any) => l.kind === 'vertical').at
      const branches = runs(m, 'curve')
      expect(branches.length).toBe(2)
      expect(branches[0].every(([x]) => x < c + 0.01)).toBe(true)
      expect(branches[1].every(([x]) => x > c - 0.01)).toBe(true)
      expect(m.paths.filter((p) => p.cls === 'mirror')).toHaveLength(2)
      // both named, the vertical one under the plot
      const names = m.labels.filter((l) => l.cls.includes('lbl-line'))
      expect(names.map((l) => l.text).sort()).toEqual(fig.lines.map((l: any) => l.label).sort())
      expect(names.find((l) => l.text.startsWith('x'))!.y).toBeGreaterThan(m.outline[2][1])
    }
  })

  it('the oblique asymptote is drawn with its slope', () => {
    const fig = Q.oblique.figure
    const line = fig.lines.find((l: any) => l.kind === 'oblique')
    const [, [a, b]] = runs(figureModel(fig)!, 'mirror').sort((u, v) => Math.abs(u[0][0] - u[1][0]) - Math.abs(v[0][0] - v[1][0]))
    for (const [x, y] of [a, b]) expect(y).toBeCloseTo(line.slope * x + line.at, 0)
    expect((toFigure({ ...fig, lines: [{ kind: 'oblique', at: 1, label: 'y' }] }) as GraphFigure).lines).toBeUndefined()
  })

  it('is described as drawn: lines, rising or falling, turning points; never the formula', () => {
    for (const l of LANGS) {
      const d = describeFigure(Q.hyperbolas.figure.graphs[0], l)
      expect(d).not.toContain('figure.')
      expect(d).not.toContain('/(')
    }
    expect(curveTurn([[0, 3], [1, 1], [2, 2]], [-6, 6])).toBe('min')
    expect(curveTurn([[0, 0], [1, 1], [2, 0]], [-6, 6])).toBe('max')
    expect(curveTurn([[0, 0], [1, 1], [2, 2]], [-6, 6])).toBeNull()
  })

  it('a curve to be recognised says its whole points, not which way it opens', () => {
    const d = describeFigure(Q.opening.figure, 'en')
    expect(d).toContain('it goes through (')
    expect(d).toContain('A (')
    expect(d).not.toMatch(/upwards|downwards|rising|falling/)
  })
})

describe('numbers of the axes', () => {
  it('stay outside a graph that must be read: they never hide the curve or an asymptote', () => {
    for (const fig of [Q.oblique.figure, Q.opening.figure, ...Q.cubics.figure.graphs]) {
      const m = figureModel(fig, 'en', fig !== Q.oblique.figure && fig !== Q.opening.figure)!
      const [w, h] = m.outline[2]
      const ticks = m.labels.filter((l) => l.cls.includes('lbl-tick'))
      expect(ticks.length).toBeGreaterThan(4)
      for (const l of ticks) expect(l.x < 0 || l.y > h, l.text).toBe(true)
      expect(w).toBeGreaterThan(80)
    }
  })
})

describe('four graphs to choose from', () => {
  it('each one is a drawing of its own under its letter, with full-size numbers', () => {
    const w = mount(FigureView, { props: { figure: Q.cubics.figure, locale: 'es' }, ...plugins })
    expect(w.findAll('.fig-graph-name').map((n) => n.text())).toEqual(['A', 'B', 'C', 'D'])
    const svgs = w.findAll('svg')
    expect(svgs).toHaveLength(4)
    const labels = svgs.map((s) => s.attributes('aria-label')!)
    expect(labels[0]).toMatch(/^Gráfica A: /)
    expect(new Set(labels.map((l) => l.slice(10))).size).toBe(4)
    // two of them fit side by side in a 320px screen and stay readable (shown at 80% or more)
    for (const s of svgs) expect(Number(s.attributes('width'))).toBeLessThanOrEqual(152)
    expect(MINI_GRAPH.W).toBeLessThan(120)
    w.unmount()
  })

  it('all or nothing: a broken graph never moves the letters', () => {
    const f = Q.cubics.figure
    expect(figureModel(f)).not.toBeNull()
    expect(figureModel({ ...f, graphs: [...f.graphs.slice(0, 3), { type: 'graph' }] })).toBeNull()
    expect(figureModel({ ...f, graphs: f.graphs.slice(0, 1) })).toBeNull()
  })

  it('the function comes before the graphs, the choices are letters', () => {
    const labels = Q.cubics.choices.map((_: string, i: number) => Object.fromEntries(LANGS.map((l) => [l, `Graph ${'ABCD'[i]}`])))
    const w = mount(QuestionCard, {
      props: { question: { ...Q.cubics, choice_labels: labels }, feedback: null, submitting: false, negatives: true, active: true } as never,
      ...plugins,
    })
    const html = w.html()
    expect(html.indexOf('class="expression"')).toBeLessThan(html.indexOf('fig-graph-set'))
    expect(w.findAll('.choice-word').map((c) => c.text())).toEqual(['Graph A', 'Graph B', 'Graph C', 'Graph D'])
    w.unmount()
  })
})

describe('world 18 notation', () => {
  it('limits at infinity and one-sided limits, read aloud in every language', () => {
    expect(parseMath('lim x→+∞ (6x^2 − x)/(2x^2 + 5) = ?').map((t) => t.type)).toEqual(['lim', 'text', 'frac', 'text'])
    expect(parseMath('lim x→−2⁺ 3/(x + 2)')[0]).toEqual({ type: 'lim', v: 'x', to: '−2', side: '⁺' })
    expect(parseMath('lim x→3 (x + 1)')[0]).toEqual({ type: 'lim', v: 'x', to: '3' })
    expect(speakMath('lim x→2⁻ 1/(x − 2)', 'en')).toContain('from the left')
    expect(speakMath('lim x→−∞ (x^2 + 1)', 'es')).toContain('infinito')
    for (const l of LANGS) {
      const s = ['lim x→2⁺ 1/(x − 2)', 'lim x→−∞ (x^3)', '+∞'].map((t) => speakMath(t, l))
      expect(s.join()).not.toMatch(/[⁺∞]|math\./)
    }
  })

  it('limits to match are stacked on a phone when half a screen is too narrow', () => {
    expect(matchLayout(['lim x→+∞ (−6x^2 − 1)/(3x^2 + 5)', '−2'])).toBe('stacked')
    expect(matchLayout(['√(x + 7)', 'x ≥ −7'])).toBe('pairs')
    // QA: these spilled out of their card at 390 and 412 px
    expect(matchLayout(['(x^2 + 8x + 14)/(x + 5)', 'y = x + 3'])).toBe('stacked')
    expect(matchLayout(['lim x→+∞ (2x + 5)/(x^2 + 4)', '0'])).toBe('stacked')
    expect(matchLayout(['(x^2 + 3x − 2)/(x + 5)', 'y = 2'])).toBe('stacked')
    expect(matchLayout(['(x^2 − x − 22)/(x + 5)', 'y = 2'])).toBe('stacked')
    expect(matchLayout(['(−3x − 16)/(x + 5)', 'y = −3'])).toBe('pairs')
    expect(matchLayout(['(−3x − 1)/(x − 1)', 'y = −3'])).toBe('pairs')
    expect(matchLayout(['3/4', '0.75'])).toBe('pairs')
  })

  it('axis numbers leave room for the larger font of a worksheet', () => {
    const g = { type: 'graph', x_range: [-6, 6], y_range: [-6, 6], x_step: 1, y_step: 1, poly: [-10, -6, -1], points: [{ x: -3, y: -1 }] }
    const xs = (paper: boolean) => {
      const l = figureModel(g, 'en', false, paper)!.labels.filter((l) => l.cls.includes('lbl-tick') && l.anchor === 'middle')
      return l.map((l) => l.x).sort((a, b) => a - b)
    }
    const gap = (v: number[]) => Math.min(...v.slice(1).map((x, i) => x - v[i]))
    expect(xs(false).length).toBeGreaterThan(xs(true).length)
    // "−6" is about 23 units wide at 15px in the widest fallback font
    expect(gap(xs(true))).toBeGreaterThan(24)
  })

  it('statements about a graph get a row each', () => {
    const t = (s: string) => Object.fromEntries(LANGS.map((l) => [l, s]))
    const cls = (labels: string[]) => {
      const question = { kind: 'choice', prompt: t('p'), expression: 'y = f(x)', choices: labels.map((_, i) => `k${i}`), choice_labels: labels.map(t) }
      const w = mount(QuestionCard, { props: { question, feedback: null, submitting: false, negatives: true, active: true } as never, ...plugins })
      return w.find('.choices').classes()
    }
    expect(cls(['It has a maximum at x = 2', 'It grows when x > 1'])).toContain('choices-long')
    expect(cls(['It is growing', 'It is falling'])).not.toContain('choices-long')
  })
})
