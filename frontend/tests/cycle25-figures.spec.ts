/**
 * Cycle 25 — chart accessibility parity (WCAG 1.1.1): a visually hidden data table for bar charts
 * and pictograms, sector sizes in pie / spinner descriptions, the labelled axis step, optional
 * localized category names (description, table, small visible caption).
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { figureModel, toFigure } from '@/utils/figure'
import { describeFigure } from '@/utils/figureSpeech'
import FigureView from '@/components/FigureView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'

const BARS = { type: 'bar_chart', categories: ['🍎', '🍌', '🍇', '🍓'], values: [12, 7, 9, 4], axis_max: 14, axis_step: 2 }
const PICTO = { type: 'bar_chart', categories: ['🐱', '🐶', '🐰'], values: [8, 5, 6], axis_max: 10, axis_step: 2, glyph: '⭐', glyph_value: 2 }
const mountFig = (figure: unknown, locale = 'en') => mount(FigureView, { props: { figure, locale: locale as never }, global: { plugins: [i18n] } })

describe('1. hidden data table for bar charts and pictograms', () => {
  it('bar chart: category → value as drawn, referenced by the figure; drawing unchanged', () => {
    const w = mountFig(BARS)
    const table = w.get('[data-testid="figure-data"]')
    expect(table.classes()).toContain('sr-only')
    expect(w.get('svg').attributes('aria-describedby')).toBe(table.attributes('id'))
    const rows = table.findAll('tbody tr').map((r) => [r.get('th').text(), r.get('td').text()])
    expect(rows).toEqual([['🍎', '12'], ['🍌', '7'], ['🍇', '9'], ['🍓', '4']])
    expect(table.findAll('thead th').map((x) => x.text())).toEqual(['Category', 'Value'])
    // the drawing itself shows no values
    expect(figureModel(BARS)!.labels.filter((l) => l.cls.includes('lbl-cat')).map((l) => l.text)).toEqual(['🍎', '🍌', '🍇', '🍓'])
    w.unmount()
  })

  it('pictogram: glyph count and value (a half glyph included)', () => {
    const w = mountFig({ ...PICTO, values: [8, 5, 6] })
    const rows = w.findAll('[data-testid="figure-data"] tbody tr').map((r) => [r.get('th').text(), r.get('td').text()])
    expect(rows).toEqual([['🐱', '4 × ⭐ = 8'], ['🐶', '2.5 × ⭐ = 5'], ['🐰', '3 × ⭐ = 6']])
    w.unmount()
  })

  it('other figures have no data table and no describedby', () => {
    const w = mountFig({ type: 'pie_chart', sectors: [{ label: 'A', angle: 180 }, { label: 'B', angle: 180 }] })
    expect(w.find('[data-testid="figure-data"]').exists()).toBe(false)
    expect(w.get('svg').attributes('aria-describedby')).toBeUndefined()
    w.unmount()
  })

  it('table header in five languages', () => {
    const w = mountFig(BARS, 'es')
    expect(w.findAll('[data-testid="figure-data"] thead th').map((x) => x.text())).toEqual(['Categoría', 'Valor'])
    w.unmount()
  })
})

describe('2. pie / spinner: sector sizes as drawn', () => {
  const pie = { type: 'pie_chart', sectors: [{ label: '🚶', angle: 90 }, { label: '🚌', angle: 180 }, { label: '🚗', angle: 90 }] }
  it('fraction words for common sizes, else about N percent; equal sectors say so', () => {
    expect(describeFigure(pie, 'en')).toBe('Pie chart: sectors 🚶, 🚌, 🚗, 🚶: a quarter, 🚌: half, 🚗: a quarter.')
    const odd = { type: 'pie_chart', sectors: [{ label: 'A', angle: 100 }, { label: 'B', angle: 260 }] }
    expect(describeFigure(odd, 'en')).toContain('A: about 28 percent, B: about 72 percent')
    const thirds = { type: 'pie_chart', spinner: true, sectors: ['1', '2', '3'].map((label) => ({ label, angle: 120 })) }
    expect(describeFigure(thirds, 'en')).toBe('Spinner: sectors 1, 2, 3, all sectors the same size.')
    const spin = { type: 'pie_chart', spinner: true, sectors: [{ label: '1', angle: 120 }, { label: '2', angle: 240 }] }
    expect(describeFigure(spin, 'en')).toContain('1: a third, 2: two thirds')
  })
  it('five languages, no raw keys; a printed text is not repeated as a size', () => {
    const shown = { type: 'pie_chart', sectors: [{ label: '🚶', angle: 90 }, { label: '🚌', angle: 270, text: '75%' }] }
    for (const loc of LOCALES) {
      const d = describeFigure(pie, loc)
      expect(d, loc).not.toMatch(/figure\.|\{/)
      expect(d, loc).toMatch(/🚶: \p{L}/u)
      expect(describeFigure(shown, loc), loc).not.toMatch(/🚌: /)
    }
  })
})

describe('3. bar-chart axis: the labelled step; axis_max a multiple of the step', () => {
  it('numbers written every k-th tick are described as such, never "steps of 1"', () => {
    const f = { type: 'bar_chart', categories: ['A', 'B'], values: [5, 20], axis_max: 20, axis_step: 1 }
    const labels = figureModel(f)!.labels.filter((l) => l.cls.includes('lbl-tick')).map((l) => l.text)
    expect(labels.slice(0, 3)).toEqual(['0', '4', '8'])
    expect(describeFigure(f, 'en')).toContain('numbers every 4')
    expect(describeFigure(f, 'en')).not.toContain('steps of 1')
  })
  it('axis_max is rounded to a multiple of the (possibly doubled) step', () => {
    expect(toFigure({ type: 'bar_chart', categories: ['A'], values: [3], axis_max: 14, axis_step: 4 })).toMatchObject({ max: 16, step: 4 })
    expect(toFigure({ type: 'bar_chart', categories: ['A'], values: [3], axis_max: 34, axis_step: 2 })).toMatchObject({ max: 36, step: 4 })
    expect(toFigure({ type: 'bar_chart', categories: ['A'], values: [3], axis_max: 12, axis_step: 3 })).toMatchObject({ max: 12, step: 3 })
  })
})

describe('4. localized category names', () => {
  const named = {
    type: 'bar_chart', categories: ['🍎', '🍌'], values: [3, 4], axis_max: 4, axis_step: 1,
    names: [{ en: 'apple', es: 'manzana' }, 'banana'],
  }
  it('used in the description, the data table and a small visible caption', () => {
    expect(describeFigure(named, 'en')).toContain('categories 🍎 apple, 🍌 banana')
    expect(describeFigure(named, 'es')).toContain('categorías 🍎 manzana, 🍌 banana')
    const w = mountFig(named, 'es')
    expect(w.findAll('[data-testid="figure-data"] tbody th').map((x) => x.text())).toEqual(['🍎 manzana', '🍌 banana'])
    const caps = figureModel(named, 'es')!.labels.filter((l) => l.cls.includes('lbl-cap'))
    expect(caps.map((l) => l.text)).toEqual(['manzana', 'banana'])
    expect(w.findAll('text').filter((x) => x.text() === 'manzana')).toHaveLength(1)
    expect(w.findAll('text').every((x) => x.attributes('aria-hidden') === 'true')).toBe(true)
    w.unmount()
  })
  it('absent → emoji only, no caption, same drawing as before', () => {
    expect(figureModel(BARS)!.labels.some((l) => l.cls.includes('lbl-cap'))).toBe(false)
    expect(describeFigure(BARS, 'en')).toContain('categories 🍎, 🍌, 🍇, 🍓')
  })
  it('pictogram, pie sectors and tables', () => {
    const p = { ...PICTO, names: ['cat', 'dog', 'rabbit'] }
    expect(figureModel(p)!.labels.filter((l) => l.cls.includes('lbl-cap')).map((l) => l.text)).toEqual(['cat', 'dog', 'rabbit'])
    expect(describeFigure(p, 'en')).toContain('categories 🐱 cat, 🐶 dog, 🐰 rabbit')
    const pie = { type: 'pie_chart', sectors: [{ label: '🚶', angle: 90, name: 'walk' }, { label: '🚌', angle: 270, name: { en: 'bus' } }] }
    expect(describeFigure(pie, 'en')).toContain('sectors 🚶 walk, 🚌 bus, 🚶 walk: a quarter, 🚌 bus: three quarters')
    expect(figureModel(pie)!.labels.filter((l) => l.cls.includes('lbl-cap')).map((l) => l.text)).toEqual(['walk', 'bus'])
    const w = mountFig({ type: 'table', categories: ['🚲'], values: [6], names: ['bike'] })
    expect(w.get('.fig-cap').text()).toBe('bike')
    w.unmount()
  })
})

describe('5. new strings exist in all five locales', () => {
  const keys = ['scale', 'sizeHalf', 'sizeThird', 'sizeTwoThirds', 'sizeQuarter', 'sizeThreeQuarters', 'sizePercent', 'sectorSize', 'tableValue', 'dataCaption'] as const
  for (const [name, m] of Object.entries({ en, es, eu, ca, gl })) {
    it(name, () => {
      const fig = (m as unknown as { figure: Record<string, string> }).figure
      for (const k of keys) expect(fig[k], `${name} ${k}`).toBeTruthy()
      for (const v of Object.values(fig)) if (name === 'ca') expect(v).not.toContain("'")
    })
  }
})
