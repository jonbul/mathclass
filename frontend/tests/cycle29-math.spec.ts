/**
 * Cycle 29 — world 15 (advanced calculus) notation: second derivatives f″(x), a prime with its
 * argument ("f prime of 2"), Leibniz dy/dx and d/dx stacked, integral limits that are fractions,
 * decimals or letters drawn as sub/superscripts, the indefinite ∫, nested roots and e^(kx); read
 * aloud in the five languages, and counted by the choice grid's width estimate (long choices never
 * clipped, cycle 27) — in both copies of the question markup (QuestionCard and PracticeView).
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { choicesLayout, groupUnits, parseMath, textWidth } from '@/utils/math'
import { speakMath } from '@/utils/speech'
import MathText from '@/components/MathText.vue'

const mountMath = (text: string, display = false) => mount(MathText, { props: { text, display }, global: { plugins: [i18n] } })
const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')

describe('world 15 notation: parsing', () => {
  it('primes: f′, f″ (or ′′), with the bracket after them as their argument', () => {
    expect(parseMath('f′(x)')).toEqual([{ type: 'prime', f: 'f', arg: '(x)' }])
    expect(parseMath('f′(2) = ?')).toEqual([{ type: 'prime', f: 'f', arg: '(2)' }, { type: 'text', text: ' = ?' }])
    expect(parseMath('f″(x) = 6x')[0]).toEqual({ type: 'prime', f: 'f', order: 2, arg: '(x)' })
    expect(parseMath('f′′(1)')[0]).toEqual({ type: 'prime', f: 'f', order: 2, arg: '(1)' })
    expect(parseMath('y′ = 2y')[0]).toEqual({ type: 'prime', f: 'y' })
    expect(parseMath('y″')).toEqual([{ type: 'prime', f: 'y', order: 2 }])
    // a nested argument stays whole
    expect(parseMath('g′(f(x))')).toEqual([{ type: 'prime', f: 'g', arg: '(f(x))' }])
  })

  it('Leibniz notation: dy/dx, d²y/dx², the operator d/dx', () => {
    expect(parseMath('dy/dx = 3x^2')[0]).toEqual({ type: 'deriv', f: 'y', v: 'x', order: 1 })
    expect(parseMath('d²y/dx²')).toEqual([{ type: 'deriv', f: 'y', v: 'x', order: 2 }])
    expect(parseMath('d^2y/dx^2')).toEqual([{ type: 'deriv', f: 'y', v: 'x', order: 2 }])
    expect(parseMath('dP/dt = 0.2P')[0]).toEqual({ type: 'deriv', f: 'P', v: 't', order: 1 })
    expect(parseMath('d/dx (x^3)')[0]).toEqual({ type: 'deriv', f: '', v: 'x', order: 1 })
    // words with d and a slash are left alone
    expect(parseMath('and/or').every((t) => t.type === 'text')).toBe(true)
    expect(parseMath('add/dx').every((t) => t.type !== 'deriv')).toBe(true)
  })

  it('integral limits: numbers, negatives, decimals, fractions in brackets, letters, Unicode', () => {
    expect(parseMath('∫_0^2 (3x^2 + 1) dx')[0]).toEqual({ type: 'int', lo: '0', hi: '2' })
    expect(parseMath('∫_−1^2 (x) dx')[0]).toEqual({ type: 'int', lo: '−1', hi: '2' })
    expect(parseMath('∫_-2^0 (x) dx')[0]).toEqual({ type: 'int', lo: '−2', hi: '0' })
    expect(parseMath('∫_0^(1/2) (4x) dx')[0]).toEqual({ type: 'int', lo: '0', hi: '1/2' })
    expect(parseMath('∫_1^k (2x) dx')[0]).toEqual({ type: 'int', lo: '1', hi: 'k' })
    expect(parseMath('∫_0^1.5 (x) dx')[0]).toEqual({ type: 'int', lo: '0', hi: '1.5' })
    expect(parseMath('∫₀² (x^2) dx')[0]).toEqual({ type: 'int', lo: '0', hi: '2' })
    expect(parseMath('∫₋₁³ (x) dx')[0]).toEqual({ type: 'int', lo: '−1', hi: '3' })
    // the indefinite integral: the sign alone
    expect(parseMath('∫ (3x^2) dx')[0]).toEqual({ type: 'int', lo: '', hi: '' })
  })

  it('roots with nested brackets, e^(kx), (ax + b)^n', () => {
    expect(parseMath('√(2(x + 1))')).toEqual([{ type: 'sqrt', arg: '(2(x + 1))' }])
    expect(parseMath('√(3x + 1)')).toEqual([{ type: 'sqrt', arg: '(3x + 1)' }])
    expect(parseMath('e^(3x)')).toEqual([{ type: 'pow', base: 'e', exp: '3x' }])
    expect(parseMath('e^(−0.5x)')).toEqual([{ type: 'pow', base: 'e', exp: '−0.5x' }])
    expect(parseMath('(2x + 1)^5')).toEqual([{ type: 'pow', base: '(2x + 1)', exp: '5' }])
    expect(parseMath('(x^2 + 3)^(1/2)')).toEqual([{ type: 'pow', base: '(x^2 + 3)', exp: '1/2' }])
  })

  it('a differential equation and an integral stay one unbreakable unit each', () => {
    const units = groupUnits(parseMath('Solve dy/dx = 6x^2, y(0) = 3 → y(1) = ?')).filter((g) => g.unit)
    expect(units.length).toBeGreaterThanOrEqual(1)
    expect(units[0].tokens[0]).toMatchObject({ type: 'deriv' })
    const g2 = groupUnits(parseMath('Work out ∫_0^2 (x^2 − 2x) dx = ?')).filter((g) => g.unit)
    expect(g2).toHaveLength(1)
    expect(g2[0].tokens[0]).toMatchObject({ type: 'int' })
    // `dx` belongs to the integral's unit
    expect(g2[0].tokens.map((t) => (t.type === 'text' ? t.text : '')).join('')).toContain('dx')
    // the operator d/dx needs what follows it
    const g3 = groupUnits(parseMath('d/dx (x^3) = ?')).filter((g) => g.unit)
    expect(g3).toHaveLength(1)
  })
})

describe('world 15 notation: read aloud', () => {
  it('English: "f prime of x", "d y by d x", "the integral from 0 to 2 of"', () => {
    expect(speakMath('f′(x) = ?', 'en')).toBe('f prime of x equals ?')
    expect(speakMath('f″(2)', 'en')).toBe('f double prime of 2')
    expect(speakMath('dy/dx = 2x', 'en')).toBe('d y by d x equals 2 x')
    expect(speakMath('d²y/dx²', 'en')).toBe('d squared y by d x squared')
    expect(speakMath('d/dx (x^3)', 'en')).toContain('d by d x of')
    expect(speakMath('∫_0^2 (3x^2) dx', 'en')).toBe('integral from 0 to 2 of (3 x squared) d x')
    expect(speakMath('∫_0^(1/2) (x) dx', 'en')).toContain('integral from 0 to 1 over 2 of')
    expect(speakMath('∫ (2x) dx', 'en')).toBe('integral of (2 x) d x')
    expect(speakMath('e^(2x)', 'en')).toBe('e to the power of 2 x')
    expect(speakMath('√(2x + 1)', 'en')).toBe('square root of 2 x plus 1')
  })

  it('every language says each piece in its own words, never the raw notation', () => {
    const cases = ['f′(x)', 'f″(x)', 'dy/dx', 'd²y/dx²', 'd/dx (x^2)', '∫_0^2 (x) dx', '∫ (x) dx']
    for (const loc of LOCALES) {
      for (const c of cases) {
        const s = speakMath(c, loc)
        expect(s, `${loc} ${c}`).not.toMatch(/[′″∫²]|\/d|dx|\bdy\b/)
        expect(s.length, `${loc} ${c}`).toBeGreaterThan(3)
      }
    }
    expect(speakMath('f′(2)', 'es')).toBe('f prima de 2')
    expect(speakMath('f″(x)', 'ca')).toBe('f segona de x')
    expect(speakMath('dy/dx', 'gl')).toBe('de y de x')
    expect(speakMath('dy/dx = 3y', 'es')).toBe('de y de x igual a 3 y')
    expect(speakMath('dy/dx', 'eu')).toBe('d y d x')
    expect(speakMath('dy/dx', 'ca')).toBe('d y d x')
    expect(speakMath('∫_1^3 (x) dx', 'es')).toContain('integral de 1 a 3 de')
  })
})

describe('world 15 notation: rendering', () => {
  it('dy/dx is a stacked fraction with an upright d, labelled as words', () => {
    const w = mountMath('dy/dx = 3x^2')
    const d = w.get('[data-testid="m-deriv"]')
    expect(d.attributes('role')).toBe('img')
    expect(d.attributes('aria-label')).toBe('d y by d x')
    expect(d.get('.m-num').text()).toBe('dy')
    expect(d.get('.m-den').text()).toBe('dx')
    expect(d.findAll('.m-d')).toHaveLength(2)
    const d2 = mountMath('d²y/dx²').get('[data-testid="m-deriv"]')
    expect(d2.findAll('sup')).toHaveLength(2)
  })

  it('f″(x) shows a double prime in the prime font, then its argument', () => {
    const w = mountMath('f″(x) = 6x')
    const p = w.get('.m-prime')
    expect(p.attributes('aria-label')).toBe('f double prime of x')
    expect(p.get('.m-prime-glyph').text()).toBe('″')
    expect(p.get('.m-prime-arg').text()).toBe('(x)')
    expect(mountMath('f′(2)').get('.m-prime-glyph').text()).toBe('′')
  })

  it('integral limits as superscript / subscript beside the sign; none for ∫ alone', () => {
    const w = mountMath('∫_0^(1/2) (4x) dx')
    expect(w.get('.m-int-hi').text()).toBe('1/2')
    expect(w.get('.m-int-lo').text()).toBe('0')
    expect(w.get('.m-int').attributes('aria-label')).toBe('integral from 0 to 1 over 2 of')
    const i = mountMath('∫ (4x) dx')
    expect(i.find('.m-int-lims').exists()).toBe(false)
    expect(i.get('.m-int').attributes('aria-label')).toBe('integral of')
  })
})

describe('world 15 choices: width estimate', () => {
  it('integral limits, primes with arguments and Leibniz fractions are counted', () => {
    // a wider limit makes the integral wider
    expect(textWidth('∫_0^(1/2)')).toBeGreaterThan(textWidth('∫_0^2'))
    expect(textWidth('f″(x)')).toBeGreaterThan(textWidth('f′'))
    expect(textWidth('f′(x) = 3x^2 − 4x + 1')).toBeGreaterThan(textWidth('3x^2 − 4x + 1'))
    expect(textWidth('dy/dx')).toBeGreaterThan(1.5)
  })

  it('long derivative / DE choices get one row each; short values stay in a grid', () => {
    expect(choicesLayout(['f′(x) = (x^2 + 1)^2 + 4x(x^2 + 1)', 'f′(x) = 3(x^2 + 1)^2', 'f′(x) = 2x(x^2 + 1)^3', 'f′(x) = 6x(x^2 + 1)^3'])).toBe('long')
    // the same choice without the prime's argument counted would look shorter
    expect(textWidth('f′(x) = (x^2 + 1)^2 + 4x(x^2 + 1)')).toBeGreaterThan(16)
    expect(choicesLayout(['y = 2x^3 + 5', 'y = 6x + 5', 'y = 2x^3 + 5x', 'y = x^3 + 5'])).not.toBe('short')
    expect(choicesLayout(['dy/dx = 0.3y', 'dy/dx = 0.3x', 'dy/dx = 0.3', 'dy/dx = y^2'])).not.toBe('short')
    expect(choicesLayout(['3e^(3x)', 'e^(3x)', '3xe^(3x − 1)', 'e^(3x)/3'])).not.toBe('short')
    expect(choicesLayout(['16/3', '8', '4/3', '32/3'])).toBe('short')
  })

  it('QuestionCard and PracticeView (two copies of the question markup) both size choices with choicesLayout and draw them with MathText', () => {
    for (const f of ['../src/components/QuestionCard.vue', '../src/views/PracticeView.vue']) {
      const src = read(f)
      expect(src, f).toContain('choicesLayout(choices.value')
      expect(src, f).toMatch(/<MathText v-else :text="c"/)
    }
  })
})

describe('world 15 quotients (docs/API.md "World 15 notation")', () => {
  it('a bracket raised to a power stays whole under the fraction bar (no stray caret)', () => {
    expect(parseMath('(x^2 + 4x − 1)/(x + 2)^2')).toEqual([{ type: 'frac', num: 'x^2 + 4x − 1', den: '(x + 2)^2' }])
    expect(parseMath('7/(x + 2)^2')).toEqual([{ type: 'frac', num: '7', den: '(x + 2)^2' }])
    expect(parseMath('−7/(x + 2)^2')).toEqual([{ type: 'text', text: '−' }, { type: 'frac', num: '7', den: '(x + 2)^2' }])
    expect(parseMath('2/(2x + 1)')).toEqual([{ type: 'frac', num: '2', den: '2x + 1' }])
    expect(parseMath('(2x + 1)/2')).toEqual([{ type: 'frac', num: '2x + 1', den: '2' }])
    expect(parseMath('2/x')).toEqual([{ type: 'frac', num: '2', den: 'x' }])
    expect(parseMath('f(x) = (2x + 1)/(x − 3) → f′(4) = ?')[1]).toEqual({ type: 'frac', num: '2x + 1', den: 'x − 3' })
    // the readings of earlier worlds are unchanged
    expect(parseMath('e^(3x)/3')).toEqual([{ type: 'frac', num: 'e^(3x)', den: '3' }])
    expect(parseMath('8^(2/3)')).toEqual([{ type: 'pow', base: '8', exp: '2/3' }])
    expect(parseMath('(1/2)^t')).toEqual([{ type: 'pow', base: '(1/2)', exp: 't' }])
    expect(parseMath('3/4')).toEqual([{ type: 'frac', num: '3', den: '4' }])
    expect(parseMath('ln(2x + 1)')).toEqual([{ type: 'log', name: 'ln', base: '', arg: '(2x + 1)' }])
    // rendered: the power is drawn in the denominator, never a literal ^
    const w = mountMath('(x^2 + 4x − 1)/(x + 2)^2')
    expect(w.text()).not.toContain('^')
    expect(w.find('.m-den .m-pow').exists()).toBe(true)
  })

  it('read aloud with clear numerator and denominator', () => {
    expect(speakMath('7/(x + 2)^2', 'en')).toContain('7')
    expect(speakMath('7/(x + 2)^2', 'en')).toContain('squared')
    expect(speakMath('2/(2x + 1)', 'en')).toBe('the fraction with numerator 2 and denominator 2 x plus 1')
  })
})

describe('ln(2x + 1): the bracket sits right after the name', () => {
  it('a bracketed argument gets the tight class; a spaced one keeps its gap', () => {
    expect(mountMath('ln(2x + 1)').find('.m-log-arg').classes()).toContain('m-log-arg-br')
    expect(mountMath('log₂ 8').find('.m-log-arg').classes()).not.toContain('m-log-arg-br')
    expect(mountMath('ln(2x + 1)').get('.m-log').attributes('aria-label')).toBe('natural log of 2 x plus 1')
  })
})
