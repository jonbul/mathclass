/// <reference types="node" />
/**
 * Cycle 24 — statistics figures (docs/API.md "Figures": `bar_chart`, `pie_chart`, `table`): bar
 * charts and pictograms drawn to scale, pie charts and spinners clockwise from 12 o'clock with
 * every sector named on the drawing (not colour alone), frequency tables as real tables, readable
 * at 390px, light and dark palettes, and screen-reader descriptions in five languages that never
 * say a value the drawing does not print (cycle 20 rule). Plus choice labels (likelihood words).
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import { LOCALES, type Question } from '@/api/types'
import { CHART, figureLabel, figureModel, FIGURE_TYPES, labelBox, niceStep, textWidth, toFigure, type FigLabel } from '@/utils/figure'
import { describeFigure, speakMath } from '@/utils/speech'
import { choiceLabel, LIKELIHOOD_KEYS } from '@/utils/choiceLabels'
import FigureView from '@/components/FigureView.vue'
import AnswerView from '@/components/AnswerView.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const overlaps = (a: number[], b: number[]) => a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
function collisions(ls: FigLabel[]): string[] {
  const out: string[] = []
  for (let i = 0; i < ls.length; i++) for (let j = i + 1; j < ls.length; j++) if (overlaps(labelBox(ls[i]), labelBox(ls[j]))) out.push(`${ls[i].text} × ${ls[j].text}`)
  return out
}
const nums = (d: string) => (d.match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number)
const notTick = (l: FigLabel) => !l.cls.includes('lbl-tick')

// the API's own examples (docs/API.md "Figures")
const BARS = { type: 'bar_chart', categories: ['🍎', '🍌', '🍇', '🍓'], values: [12, 7, 9, 4], axis_max: 14, axis_step: 2 }
const PICTO = { type: 'bar_chart', categories: ['🐱', '🐶', '🐰'], values: [8, 5, 6], axis_max: 10, axis_step: 2, glyph: '⭐', glyph_value: 2 }
const PIE = { type: 'pie_chart', sectors: [{ label: '🚶', angle: 90 }, { label: '🚌', angle: 180, text: '50%' }, { label: '🚗', angle: 90, text: '90°' }], spinner: false }
const SPINNER = { type: 'pie_chart', sectors: ['1', '2', '3', '3'].map((label) => ({ label, angle: 90 })), spinner: true }
const TABLE = { type: 'table', categories: ['🚲', '🚌', '🚗'], values: [6, 11, 4] }

// ---------------------------------------------------------------- validation
describe('statistics figures: validation', () => {
  it('knows the new types; old ones unchanged', () => {
    expect(FIGURE_TYPES).toEqual(['rect', 'triangle', 'circle', 'angles', 'cuboid', 'lshape', 'graph', 'bar_chart', 'pie_chart', 'table'])
  })

  it('reads the documented fields', () => {
    expect(toFigure(BARS)).toEqual({
      type: 'bar_chart',
      bars: [{ label: '🍎', value: 12, shown: null }, { label: '🍌', value: 7, shown: null }, { label: '🍇', value: 9, shown: null }, { label: '🍓', value: 4, shown: null }],
      max: 14, step: 2, glyph: null, glyph_value: 1,
    })
    expect(toFigure(PICTO)).toMatchObject({ glyph: '⭐', glyph_value: 2 })
    expect(toFigure(PIE)).toEqual({
      type: 'pie_chart',
      spinner: false,
      sectors: [{ label: '🚶', value: 90, shown: null }, { label: '🚌', value: 180, shown: '50%' }, { label: '🚗', value: 90, shown: '90°' }],
    })
    expect(toFigure(SPINNER)).toMatchObject({ spinner: true })
    expect(toFigure(TABLE)).toEqual({ type: 'table', rows: [{ label: '🚲', value: 6 }, { label: '🚌', value: 11 }, { label: '🚗', value: 4 }] })
    // no scale given → a nice one reaching the longest bar; a short scale is stretched
    expect(toFigure({ type: 'bar_chart', categories: ['A'], values: [37] })).toMatchObject({ max: 40, step: 5 })
    expect(toFigure({ type: 'bar_chart', categories: ['A'], values: [13], axis_max: 10, axis_step: 2 })).toMatchObject({ max: 14, step: 2 })
    expect(niceStep(37)).toBe(5)
    expect(niceStep(160)).toBe(20)
  })

  it('rejects broken charts (draw nothing, never an error)', () => {
    for (const bad of [
      { type: 'bar_chart' },
      { type: 'bar_chart', categories: ['A', 'B'], values: [1] },
      { type: 'bar_chart', categories: [''], values: [1] },
      { type: 'bar_chart', categories: ['A'], values: [-1] },
      { type: 'pie_chart', sectors: [{ label: 'A', angle: 0 }] },
      { type: 'pie_chart', sectors: [{ angle: 90 }] },
      { type: 'pie_chart', sectors: 'x' },
      { type: 'table', categories: [], values: [] },
    ])
      expect(toFigure(bad), JSON.stringify(bad)).toBeNull()
  })
})

// ---------------------------------------------------------------- bar charts drawn to scale
describe('bar charts: vertical bars to scale, values never printed', () => {
  it('every bar is exactly value × unit tall from the axis; a grid line and tick per step', () => {
    const m = figureModel(BARS, 'en')!
    expect(m.unit).toBeCloseTo(CHART.PLOT_H / 14)
    const bars = m.paths.filter((p) => p.cls === 'bar')
    expect(bars).toHaveLength(4)
    bars.forEach((b, i) => {
      const ys = nums(b.d).filter((_, k) => k % 2 === 1)
      expect(Math.max(...ys)).toBeCloseTo(CHART.PLOT_H, 1) // stands on the axis
      expect(Math.max(...ys) - Math.min(...ys)).toBeCloseTo(BARS.values[i] * m.unit!, 0)
    })
    expect(m.paths.filter((p) => p.cls === 'grid')).toHaveLength(7)
    const ticks = m.labels.filter((l) => l.cls.includes('lbl-tick')).map((l) => l.text)
    expect(ticks).toEqual(['0', '2', '4', '6', '8', '10', '12', '14'])
    // categories under their bars, in order, left to right
    const cats = m.labels.filter((l) => l.cls.includes('lbl-cat'))
    expect(cats.map((l) => l.text)).toEqual(['🍎', '🍌', '🍇', '🍓'])
    expect(cats.every((l) => l.y > CHART.PLOT_H)).toBe(true)
    expect(cats.map((l) => l.x)).toEqual([...cats.map((l) => l.x)].sort((a, b) => a - b))
    // nothing but ticks and categories: the values are read against the axis
    expect(m.labels.filter(notTick).every((l) => l.cls.includes('lbl-cat'))).toBe(true)
  })

  it('crowded scales: tick numbers never touch, the top one is always written', () => {
    const m = figureModel({ type: 'bar_chart', categories: ['A', 'B'], values: [150, 30], axis_max: 160, axis_step: 10 }, 'en')!
    const ticks = m.labels.filter((l) => l.cls.includes('lbl-tick'))
    expect(collisions(ticks)).toEqual([])
    expect(ticks.map((t) => t.text)).toContain('160')
    expect(ticks.map((t) => t.text)).toContain('0')
  })

  it('390px: six categories fit without overlaps, text stays ≥ 11px when scaled to the card', () => {
    const m = figureModel({ type: 'bar_chart', categories: ['🍎', '🍌', '🍇', '🍓', '🍒', '🥝'], values: [1, 2, 3, 4, 5, 6], axis_max: 6, axis_step: 1 }, 'en')!
    expect(collisions(m.labels)).toEqual([])
    expect(14 * Math.min(1, 320 / m.width)).toBeGreaterThanOrEqual(11)
    // the viewBox holds every label (emoji are about one em wide)
    const [vx, , vw] = m.viewBox.split(' ').map(Number)
    for (const l of m.labels) {
      const b = labelBox(l)
      expect(b[0]).toBeGreaterThanOrEqual(vx)
      expect(b[2]).toBeLessThanOrEqual(vx + vw)
    }
    expect(textWidth('🍎')).toBeGreaterThan(14)
  })

  it('pictogram: the glyph once per glyph_value, exactly half a glyph for the rest, and a key', () => {
    const m = figureModel(PICTO, 'en')!
    const g = m.glyph!
    expect(g.text).toBe('⭐')
    const rowY = (i: number) => i * (CHART.GLYPH + 8) + (CHART.GLYPH + 8) / 2
    const rows = [0, 1, 2].map((i) => g.items.filter((it) => Math.abs(it.y - rowY(i)) < 0.01))
    // 8/2 = 4 glyphs, 5/2 = 2½, 6/2 = 3; then the key
    expect(rows.map((r) => r.length)).toEqual([4, 3, 3])
    expect(rows[1].map((r) => r.frac)).toEqual([1, 1, 0.5])
    expect(g.items.filter((it) => it.frac < 1)).toHaveLength(1)
    expect(g.items).toHaveLength(4 + 3 + 3 + 1)
    expect(m.labels.find((l) => l.cls.includes('lbl-key'))!.text).toBe('= 2')
    // categories first (left of the glyphs)
    expect(m.labels.filter((l) => l.cls.includes('lbl-cat')).every((l) => l.x < 0 && l.anchor === 'end')).toBe(true)
    // no values printed
    expect(m.labels.some((l) => ['8', '5', '6'].includes(l.text))).toBe(false)
  })

  it('FigureView: half glyphs are clipped to their left half, each figure with its own ids', () => {
    const w = mount(
      { components: { FigureView }, template: '<div><FigureView :figure="f" locale="en" /><FigureView :figure="f" locale="en" /></div>', data: () => ({ f: PICTO }) },
      { global: { plugins: [i18n] } },
    )
    const figs = w.findAll('figure')
    const ids = figs.map((f) => f.get('clipPath').attributes('id'))
    expect(ids[0]).not.toBe(ids[1])
    expect(Number(figs[0].get('clipPath rect').attributes('width'))).toBeCloseTo(CHART.GLYPH / 2)
    const clipped = figs[0].findAll('text.glyph-t').filter((t) => t.attributes('clip-path'))
    expect(clipped).toHaveLength(1)
    expect(clipped[0].attributes('clip-path')).toBe(`url(#${ids[0]})`)
    expect(figs[0].findAll('text.glyph-t')).toHaveLength(11)
    expect(w.html()).not.toContain('style=')
    w.unmount()
  })
})

// ---------------------------------------------------------------- pie charts
describe('pie charts and spinners', () => {
  const angleOf = (d: string) => {
    const n = nums(d) // M 0 0 L x0 y0 A r r 0 large 1 x1 y1 Z
    let s = ((Math.atan2(n[10], n[9]) - Math.atan2(n[3], n[2])) * 180) / Math.PI
    if (s <= 0) s += 360
    return s
  }
  it('sector angles as sent, clockwise from 12 o’clock', () => {
    const m = figureModel(PIE, 'en')!
    const secs = m.paths.filter((p) => p.cls.startsWith('sec '))
    expect(secs.map((p) => Math.round(angleOf(p.d)))).toEqual([90, 180, 90])
    const first = nums(secs[0].d)
    expect(first[2]).toBeCloseTo(0, 0)
    expect(first[3]).toBeCloseTo(-CHART.PIE_R, 0)
    // the first sector ends at 3 o'clock (clockwise)
    expect(first[9]).toBeCloseTo(CHART.PIE_R, 0)
    expect(figureModel({ type: 'pie_chart', sectors: [{ label: 'A', angle: 270 }, { label: 'B', angle: 90 }] })!.paths[0].d).toMatch(/A 74 74 0 1 1/)
  })

  it('not colour alone: each sector named on the drawing with a leader line; the asked one has no text', () => {
    const m = figureModel(PIE, 'en')!
    expect(m.labels.filter((l) => l.cls.includes('lbl-sec')).map((l) => l.text)).toEqual(['🚶', '🚌 50%', '🚗 90°'])
    expect(m.paths.filter((p) => p.cls === 'leader')).toHaveLength(3)
    expect(new Set(m.paths.filter((p) => p.cls.startsWith('sec ')).map((p) => p.cls)).size).toBe(3)
    expect(m.labels.some((l) => /25|1\/4/.test(l.text))).toBe(false)
  })

  it('spinner: a pointer and a pin in the centre; repeated labels are fine', () => {
    const m = figureModel(SPINNER, 'en')!
    expect(m.paths.filter((p) => p.cls === 'pointer')).toHaveLength(1)
    expect(m.paths.filter((p) => p.cls === 'pin')).toHaveLength(1)
    expect(figureModel(PIE)!.paths.some((p) => p.cls === 'pointer')).toBe(false)
    expect(m.labels.map((l) => l.text)).toEqual(['1', '2', '3', '3'])
  })

  it('eight thin sectors: labels pushed apart, never overlapping; readable at 390px', () => {
    const f = { type: 'pie_chart', sectors: [{ label: '🍎', angle: 220 }, ...['🍌', '🍇', '🍓', '🍒', '🥝', '🍑', '🍐'].map((label) => ({ label, angle: 20, text: '20°' }))] }
    const m = figureModel(f, 'en')!
    expect(collisions(m.labels)).toEqual([])
    expect(14 * Math.min(1, 320 / m.width)).toBeGreaterThanOrEqual(11)
  })
})

// ---------------------------------------------------------------- tables
describe('frequency tables', () => {
  it('a real HTML table: headers in the figure language, one row per category, values printed', () => {
    expect(figureModel(TABLE, 'es')!.table).toEqual({ rows: [['🚲', '6'], ['🚌', '11'], ['🚗', '4']] })
    const w = mount(FigureView, { props: { figure: TABLE, locale: 'eu' }, global: { plugins: [i18n] } })
    expect(w.find('svg').exists()).toBe(false)
    expect(w.findAll('thead th').map((t) => [t.text(), t.attributes('scope')])).toEqual([['Kategoria', 'col'], ['Maiztasuna', 'col']])
    expect(w.findAll('tbody th').map((t) => [t.text(), t.attributes('scope')])).toEqual([['🚲', 'row'], ['🚌', 'row'], ['🚗', 'row']])
    expect(w.findAll('tbody td').map((t) => t.text())).toEqual(['6', '11', '4'])
    expect(w.get('caption').text()).toBe(describeFigure(TABLE, 'eu'))
    w.unmount()
  })
})

// ---------------------------------------------------------------- descriptions: never the answer
describe('chart descriptions (screen readers) in five languages', () => {
  it('English: what it is, categories, scale or key, printed texts; never a hidden value', () => {
    expect(describeFigure(BARS, 'en')).toBe('Bar chart: categories 🍎, 🍌, 🍇, 🍓, scale from 0 to 14 in steps of 2.')
    expect(describeFigure(PICTO, 'en')).toBe('Pictogram: categories 🐱, 🐶, 🐰, key: each ⭐ stands for 2.')
    expect(describeFigure(PIE, 'en')).toBe('Pie chart: sectors 🚶, 🚌, 🚗, 🚌 50%, 🚗 90 degrees.')
    expect(describeFigure(SPINNER, 'en')).toBe('Spinner: sectors 1, 2, 3, 3, all sectors the same size.')
    expect(describeFigure(TABLE, 'en')).toBe('Frequency table: 3 rows.')
  })

  for (const loc of LOCALES) {
    it(`${loc}: described, no raw keys, and no hidden value is ever said`, () => {
      const hidden: [unknown, string[]][] = [
        [BARS, ['12', '7', '9', '4']],
        [PICTO, ['8', '5', '6', '2.5', '4']],
        [PIE, ['25', '1/4']],
      ]
      for (const [f, vals] of hidden) {
        const d = describeFigure(f, loc)
        expect(d.length, loc).toBeGreaterThan(15)
        expect(d).not.toMatch(/figure\.|\{/)
        for (const v of vals) {
          expect(d, `${loc}: ${v} in "${d}"`).not.toMatch(new RegExp(`(?<![\\d.,/])${v.replace('.', '[.,]').replace('/', '\\/')}(?![\\d/])`))
          const spoken = speakMath(v, loc)
          if (spoken.length > 3) expect(d).not.toContain(spoken)
        }
      }
      // the asked sector (🚶, no text) never gets its angle; printed texts are read
      expect(describeFigure(PIE, loc)).not.toMatch(/🚶 \d/)
      expect(describeFigure(PIE, loc)).toContain('🚌 50')
    })
  }

  it('broken charts describe nothing', () => {
    expect(figureLabel({ type: 'bar_chart', categories: 'no' }, (k) => k)).toBe('')
    expect(describeFigure({ type: 'pie_chart', sectors: [] }, 'en')).toBe('')
  })

  it('FigureView: one role="img" with the description; drawing texts hidden', () => {
    for (const f of [BARS, PICTO, PIE, SPINNER]) {
      const w = mount(FigureView, { props: { figure: f, locale: 'ca' }, global: { plugins: [i18n] } })
      expect(w.get('svg').attributes('role')).toBe('img')
      expect(w.get('svg').attributes('aria-label')).toBe(describeFigure(f, 'ca'))
      expect(w.findAll('text').every((x) => x.attributes('aria-hidden') === 'true')).toBe(true)
      expect(w.html()).not.toContain('style=')
      w.unmount()
    }
  })
})

// ---------------------------------------------------------------- palette: light and dark
describe('chart palette', () => {
  const css = read('../src/components/FigureView.vue')
  it('bars and eight sector colours in light and dark; sectors separated by an edge', () => {
    const light = css.match(/\n\.fig \{([^}]*)\}/)![1]
    const dark = css.match(/:root\[data-theme='dark'\] \.fig \{([^}]*)\}/)![1]
    for (const v of ['--fig-bar', ...Array.from({ length: 8 }, (_, i) => `--fig-s${i}`)]) {
      expect(light, v).toContain(`${v}:`)
      expect(dark, v).toContain(`${v}:`)
    }
    for (let i = 0; i < 8; i++) expect(css).toMatch(new RegExp(`\\.sec-${i} \\{ fill: var\\(--fig-s${i}\\); \\}`))
    expect(css).toMatch(/\.sec \{[^}]*stroke: var\(--c-card\)/)
  })
})

// ---------------------------------------------------------------- choice labels
const LIKELY_Q: Question = {
  id: 'q1',
  index: 0,
  kind: 'choice',
  input: 'choice',
  prompt: { en: 'How likely is it?', es: '¿Qué probabilidad hay?', eu: 'Zein litekeena da?', ca: 'Com de probable és?', gl: 'Que probable é?' },
  expression: '🎲 → P = ?',
  choices: [...LIKELIHOOD_KEYS],
  choice_labels: LIKELIHOOD_KEYS.map((k) => ({ en: `EN ${k}`, es: `ES ${k}`, eu: `EU ${k}`, ca: `CA ${k}`, gl: `GL ${k}` })),
  figure: null,
}
describe('choice labels (likelihood words)', () => {
  it('maps a raw choice to its label in the user language; the client’s own words as fallback', () => {
    expect(choiceLabel(LIKELY_Q, 'likely', 'es')).toBe('ES likely')
    expect(choiceLabel(LIKELY_Q, 'nope', 'es')).toBeNull()
    expect(choiceLabel({ choices: ['3/4', '1/2'] }, '3/4', 'en')).toBeNull()
    const t = (k: string) => i18n.global.t(k, {}, { locale: 'gl' })
    expect(choiceLabel(null, 'even_chance', 'gl', t)).toBe('Igual de probable')
    for (const [name, loc] of Object.entries({ en, es, eu, ca, gl })) for (const k of LIKELIHOOD_KEYS) expect(loc.likelihood[k], `${name} ${k}`).toBeTruthy()
  })

  it('buttons show the labels but send the raw key; feedback/reviews show the label', async () => {
    const w = mount(QuestionCard, { props: { question: LIKELY_Q, feedback: null, submitting: false, negatives: false, active: true }, global: { plugins: [i18n] } })
    const buttons = w.findAll('button.choice')
    expect(buttons.map((b) => b.get('.choice-word').text())).toEqual(LIKELIHOOD_KEYS.map((k) => `EN ${k}`))
    await buttons[3].trigger('click')
    expect(w.emitted('submit')![0][0]).toBe('likely')
    w.unmount()
    const a = mount(AnswerView, { props: { answer: 'unlikely', question: LIKELY_Q, locale: 'ca' }, global: { plugins: [i18n] } })
    expect(a.get('[data-testid="answer-word"]').text()).toBe('CA unlikely')
    const plain = mount(AnswerView, { props: { answer: '3/4', question: { choices: ['3/4'] }, locale: 'en' }, global: { plugins: [i18n] } })
    expect(plain.find('[data-testid="answer-word"]').exists()).toBe(false)
  })
})
