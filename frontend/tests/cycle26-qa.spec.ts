/// <reference types="node" />
/**
 * Cycle 26 QA fixes: money expressions fit at 390px, decimals shown with the locale separator
 * (and lists / times / points left alone), the time keypad, a larger clock, a real prime mark.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { i18n } from '@/i18n'
import { charCells, layoutExpression, localizeDecimals, textWidth } from '@/utils/math'
import { inputMode, keypadLayout } from '@/utils/answer'
import { symbolSegments } from '@/utils/speech'
import MathText from '@/components/MathText.vue'
import MatchInput from '@/components/MatchInput.vue'
import OrderInput from '@/components/OrderInput.vue'
import NumberLineInput from '@/components/NumberLineInput.vue'
import AnswerView from '@/components/AnswerView.vue'
import FigureView from '@/components/FigureView.vue'

const read = (p: string) => readFileSync(resolve(__dirname, '..', p), 'utf8')
const G = { global: { plugins: [i18n] } }

describe('long money expressions fit (no clipped "= ?")', () => {
  // widths measured in Chromium with the number font at weight 900: em per whole expression
  const MEASURED_EM = { '1.23 € + 7.50 € + 3.37 € = ?': 14.9, '20,00 € − 12,98 € = ?': 11.34 }
  it('the width estimate times the CSS cell is never below the measured width', () => {
    const css = read('src/components/MathText.vue')
    const cell = Number(css.match(/var\(--m-w\) \* ([\d.]+)\)/)![1])
    for (const [expr, em] of Object.entries(MEASURED_EM)) {
      const w = layoutExpression(expr).width
      const cls = Math.min(48, Math.max(6, Math.ceil(w / 2) * 2))
      expect(cls * cell, expr).toBeGreaterThanOrEqual(em)
    }
  })
  it('the euro sign is wide, point and comma narrow', () => {
    expect(charCells('€')).toBeGreaterThan(1.3)
    expect(charCells('.')).toBeLessThan(1)
    expect(textWidth('20,00 €')).toBeGreaterThan(textWidth('20,00 m'))
  })
  it('huge expressions still scroll inside their box (cycle 20 behaviour)', () => {
    const css = read('src/components/MathText.vue')
    expect(css).toMatch(/\.m-expr-box \{[^}]*overflow-x: auto/)
    expect(css).toMatch(/max\(0\.5em/)
  })
})

describe('decimals use the locale separator in choices, items, labels and answers', () => {
  it('localizeDecimals leaves lists, times, points and versions alone', () => {
    expect(localizeDecimals('3.20', 'es')).toBe('3,20')
    expect(localizeDecimals('3,20 €', 'en')).toBe('3.20 €')
    expect(localizeDecimals('3,5,7', 'en')).toBe('3,5,7')
    expect(localizeDecimals('3, 5, 7', 'es')).toBe('3, 5, 7')
    expect(localizeDecimals('(2, -3)', 'es')).toBe('(2, -3)')
    expect(localizeDecimals('4:05', 'es')).toBe('4:05')
    expect(localizeDecimals('1.2.3', 'es')).toBe('1.2.3')
  })
  for (const loc of ['es', 'eu', 'ca', 'gl'] as const) {
    it(`${loc}: match, order, number line and AnswerView show 3,20`, () => {
      i18n.global.locale.value = loc as never
      const m = mount(MatchInput, { props: { data: { left: ['3.20', '1.5'], right: ['A', 'B'] }, feedback: null, submitting: false }, ...G })
      expect(m.text()).toContain('3,20')
      expect(m.text()).not.toContain('3.20')
      const o = mount(OrderInput, { props: { data: { items: ['0.25', '0.5', '0.75'], direction: 'asc' }, feedback: null, submitting: false }, ...G })
      expect(o.text()).toContain('0,25')
      expect(o.text()).not.toContain('0.25')
      const n = mount(NumberLineInput, { props: { data: { min: '0', max: '1', step: '0.25', labels: ['0', '0.25', '0.5', '0.75', '1'] }, feedback: null, submitting: false }, ...G })
      expect(n.text()).toContain('0,75')
      const q = { kind: 'numeric', prompt: { en: '', es: '', eu: '', ca: '', gl: '' }, expression: '' }
      const a = mount(AnswerView, { props: { answer: '3.20', question: q as never, locale: loc }, ...G })
      expect(a.text()).toBe('3,20')
      const c = mount(MathText, { props: { text: '12.20', locale: loc, display: true }, ...G })
      expect(c.text()).toBe('12,20')
      i18n.global.locale.value = 'en' as never
    })
  }
})

describe('time answers use the numeric keypad with a colon key', () => {
  it('inputmode is numeric for a time and the pad has digits and ":"', () => {
    expect(inputMode('time', false)).toBe('numeric')
    const { keys } = keypadLayout({ input: 'time', decimal: ',', negatives: false })
    expect(keys).toContain(':')
    for (const d of '0123456789') expect(keys).toContain(d)
  })
  it('a point keeps the keypad with brackets, comma and minus', () => {
    const { keys } = keypadLayout({ input: 'point', decimal: ',', negatives: false })
    for (const k of ['(', ')', ',', '-']) expect(keys).toContain(k)
  })
})

describe('the clock is larger on wide screens', () => {
  it('the clock figure scales up to 260px but never past its box', () => {
    const css = read('src/components/FigureView.vue')
    const rule = css.match(/\.fig-md\.fig-clock \.fig-svg \{([^}]*)\}/)![1]
    expect(rule).toMatch(/width: clamp\(170px, [\d.]+vw, 260px\)/)
    expect(rule).toMatch(/max-width: 100%/)
    const w = mount(FigureView, { props: { figure: { type: 'clock', hour: 3, minute: 25 }, locale: 'en' }, ...G })
    expect(w.find('figure').classes()).toContain('fig-clock')
  })
})

describe('the prime mark is a real prime', () => {
  it('uses a prime font stack (some fallbacks draw U+2032 as an acute accent)', () => {
    expect(read('src/styles/main.css')).toMatch(/--font-prime:[^;]*DejaVu Sans/)
    expect(read('src/components/MathText.vue')).toMatch(/\.m-prime-glyph \{\s*font-family: var\(--font-prime\)/)
    expect(read('src/components/FigureView.vue')).toMatch(/text\.lbl-prime \{\s*font-family: var\(--font-prime\)/)
  })
  it('text primes and drawn labels get the prime class', () => {
    expect(symbolSegments("A′ = B", (k) => k).some((s) => s.prime && s.text === '′')).toBe(true)
    const m = mount(MathText, { props: { text: 'A′(1, 2)' }, ...G })
    expect(m.find('.m-prime-glyph').text()).toBe('′')
    const f = mount(FigureView, {
      props: { figure: { type: 'graph', x_min: -6, x_max: 6, y_min: -6, y_max: 6, points: [{ x: 1, y: 2, label: 'A′' }] }, locale: 'en' },
      ...G,
    })
    const labels = f.findAll('text.lbl-prime')
    if (f.text().includes('′')) expect(labels.length).toBeGreaterThan(0)
  })
})
