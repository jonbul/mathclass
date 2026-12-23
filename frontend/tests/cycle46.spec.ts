/// <reference types="node" />
/**
 * Cycle 46 — world 17 (algebra III): its scene, colour, reward and planet; Ruffini's table (a real
 * table with named rows, the asked cell, never SVG); the minus key; systems of three equations
 * stacked one per line; the longest expressions stay within what a 320px screen shows.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import type { Locale } from '@/api/types'
import { MAP_SCENES, WORLD_THEMES, worldScene, worldTheme } from '@/utils/worlds'
import { croppedOnPhone, DECOR_HALF, MOTIFS, protectedBoxes, sceneLayout } from '@/utils/scenery'
import { CELEBRATION_STYLE, REWARD_SHAPES, rewardFor } from '@/utils/rewards'
import { PLANET_WORLDS, planetBackground } from '@/utils/avatarArt'
import { negativesPossible } from '@/utils/answer'
import { figureModel, toFigure } from '@/utils/figure'
import { describeFigure } from '@/utils/figureSpeech'
import { layoutExpression, parseMath, splitAtOperators, textWidth } from '@/utils/math'
import { speakMath } from '@/utils/speech'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'
import PlanetArt from '@/components/PlanetArt.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import FigureView from '@/components/FigureView.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const TABLE = {
  type: 'ruffini',
  root: -3,
  rows: [
    ['1', '−2', '−5', '8'],
    ['', '−3', '?', ''],
    ['1', '−5', '', ''],
  ],
}
const LANGS: Locale[] = ['en', 'es', 'eu', 'ca', 'gl']

describe('world 17: the mine of roots', () => {
  it('has its own scene, colour, reward and planet', () => {
    expect(worldScene('algebra_3')).toBe('mine')
    expect(MAP_SCENES).toContain('mine')
    expect(worldTheme('algebra_3', 0)).toEqual({ name: 'umber', icon: 'x⁴' })
    expect(new Set(WORLD_THEMES.map((t) => t.name + t.icon)).size).toBe(WORLD_THEMES.length)
    expect(rewardFor('algebra_3')).toBe('lamp')
    expect(REWARD_SHAPES.lamp.length).toBeGreaterThan(2)
    expect(CELEBRATION_STYLE.lamp).toBe('swing')
    expect(PLANET_WORLDS.at(-1)).toBe('algebra_3')
    // its own colour, not the first world's
    expect(planetBackground('algebra_3').shirt).not.toBe(planetBackground('numbers').shirt)
  })

  it('draws every motif, clear of nodes and never cut by a phone’s edge', () => {
    const w = mount(WorldScenery, { props: { scene: 'mine', count: 7 } })
    for (const kind of new Set(MOTIFS.mine)) expect(w.findAll(`g.m-${kind}`).length, kind).toBeGreaterThan(0)
    expect(w.html()).not.toContain('style=')
    w.unmount()
    const boxes = protectedBoxes(7)
    for (const d of sceneLayout('mine', 7).decor) {
      expect(MOTIFS.mine).toContain(d.kind)
      expect(croppedOnPhone(d.x)).toBe(false)
      for (const b of boxes) {
        const hit = d.x + DECOR_HALF > b[0] && d.x - DECOR_HALF < b[2] && d.y + DECOR_HALF > b[1] && d.y - DECOR_HALF < b[3]
        expect(hit, d.kind).toBe(false)
      }
    }
    const banner = mount(WorldBanner, { props: { scene: 'mine' } })
    expect(banner.element.querySelectorAll('*').length).toBeGreaterThan(20)
    const planet = mount(PlanetArt, { props: { scene: 'mine', state: 'current', percent: 40 } })
    expect(planet.find('.pa-motif').element.children.length).toBe(2)
  })

  it('light and dark palettes', () => {
    const files: [string, string[]][] = [
      ['../src/components/WorldScenery.vue', ['.sc-mine {']],
      ['../src/components/WorldBanner.vue', ['.bn-mine {']],
      ['../src/views/LearnView.vue', ['.scene-mine {', '.theme-umber {']],
    ]
    for (const [file, sels] of files) {
      const css = read(file)
      for (const s of sels) {
        expect(css).toContain(`\n${s}`)
        expect(css).toContain(`:root[data-theme='dark'] ${s}`)
      }
    }
  })
})

describe('Ruffini’s table', () => {
  it('is a real table: three named rows, the number on the left, the asked cell', () => {
    const w = mount(FigureView, { props: { figure: TABLE, locale: 'es' }, global: { plugins: [i18n] } })
    expect(w.find('svg').exists()).toBe(false)
    const rows = w.findAll('.fig-ruffini tr')
    expect(rows).toHaveLength(3)
    expect(rows.map((r) => r.find('th[scope="row"]').text())).toEqual(['Coeficientes', 'Productos−3', 'Sumas'])
    expect(rows.map((r) => r.findAll('td').length)).toEqual([4, 4, 4])
    expect(w.findAll('td.asked').map((c) => c.text())).toEqual(['?'])
    expect(w.find('caption').text()).toContain('Tabla de Ruffini')
    // nothing after the asked cell: the remainder box only appears once it is known
    expect(w.find('td.rest').exists()).toBe(false)
    w.unmount()
  })

  it('is named in the five languages', () => {
    const names = LANGS.map((l) => describeFigure(TABLE, l))
    expect(new Set(names).size).toBe(5)
    for (const n of names) {
      expect(n).toContain('Ruffini')
      expect(n).toContain('3')
      expect(n).not.toContain('figure.')
    }
  })

  it('refuses broken tables', () => {
    expect(toFigure(TABLE)).not.toBeNull()
    for (const bad of [
      { ...TABLE, root: 'x' },
      { ...TABLE, rows: TABLE.rows.slice(1) },
      { ...TABLE, rows: [['1', '2'], ['', '3', '4'], ['1', '5']] },
      { ...TABLE, rows: [[1, 2], ['', '3'], ['1', '5']] },
    ])
      expect(figureModel(bad)).toBeNull()
  })
})

describe('choices that are equations', () => {
  it('get a row each on a small phone; short ones stay side by side', () => {
    const q = (choices: string[]) => ({ kind: 'choice', prompt: { en: 'p' }, expression: 'x^4 = 1', choices }) as never
    const cls = (choices: string[]) => {
      const w = mount(QuestionCard, { props: { question: q(choices), feedback: null, submitting: false } as never, global: { plugins: [i18n] } })
      return w.find('.choices').classes()
    }
    expect(cls(['t^2 − 13t + 36 = 0', 't^2 + 13t + 36 = 0'])).toContain('choices-row')
    expect(cls(['−x + 6z = −9', '3x − 2z = −2'])).toContain('choices-row')
    expect(cls(['{−3, 2}', '{3}'])).not.toContain('choices-row')
    expect(read('../src/components/QuestionCard.vue')).toMatch(/max-width: 380px[\s\S]*\.choices\.choices-row \{\s*grid-template-columns: 1fr/)
  })
})

describe('world 17 notation', () => {
  it('stacks three equations, the conditions and the question one per line', () => {
    const l = layoutExpression('x + y + z = 6, y − 2z = 1, 3z = 4 → x = ?')
    expect(l.stacked).toBe(true)
    expect(l.lines).toHaveLength(4)
    const s = layoutExpression('x^2 + y^2 = 25, x^2 − y^2 = 7, x > 0, y > 0 → y = ?')
    expect(s.lines).toHaveLength(5)
  })

  it('draws the fractions and roots of the equations', () => {
    const types = (t: string) => parseMath(t).map((k) => k.type).filter((t) => t !== 'text')
    expect(types('(x + 3)/(x − 2) = 4')).toEqual(['frac'])
    expect(types('6/x + 5/(x + 1) = 4')).toEqual(['frac', 'frac'])
    expect(types('x + 12/x = −7')).toEqual(['frac'])
    expect(types('(x^2 + 3x)/(x − 2) = 10/(x − 2)')).toEqual(['frac', 'frac'])
    expect(types('√(2x + 1) = √(x + 5)')).toEqual(['sqrt', 'sqrt'])
    for (const l of LANGS) expect(speakMath('√(2x + 1) = x^2', l)).not.toContain('√')
  })

  it('the longest lines still fit a 320px screen once broken at their signs', () => {
    const long = ['(2x^4 − 11x^3 + 14x^2 − 13x + 10) ÷ (x − 3)', 'x^4 − 10x^3 + 35x^2 − 50x + 24 = 0']
    for (const t of long) for (const part of splitAtOperators(t)) expect(textWidth(part), part).toBeLessThanOrEqual(34)
  })

  it('offers the minus key on every world 17 skill', () => {
    expect(negativesPossible('algebra_3', 'x^2 = 4', 'biquadratic_equations')).toBe(true)
  })
})

describe('marks never cover what a player reads', () => {
  const rule = (file: string, sel: string) => {
    const css = readFileSync(file, 'utf8')
    const at = css.indexOf(`\n${sel} {`)
    expect(at, sel).toBeGreaterThan(0)
    return css.slice(at, css.indexOf('}', at))
  }
  it('puts ✓/✗ of a match on the corner and the key number on the border of a choice', () => {
    const mark = rule('src/components/MatchInput.vue', '.mt-mark')
    expect(mark).toContain('position: absolute')
    expect(mark).toMatch(/top: -/)
    expect(rule('src/components/QuestionCard.vue', '.kbd')).toMatch(/top: -/)
  })
})
