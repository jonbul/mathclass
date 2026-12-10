/**
 * Cycle 28 — world 14 (exponentials, logarithms & series) notation: negative and fractional
 * exponents (a small stacked fraction up high), logarithm bases as subscripts, series subscripts,
 * cube / fourth roots; all read aloud in the five languages ("log base 2 of 8"), and the choice
 * grid's width estimate for them (long choices never clipped, cycle 27).
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { choicesLayout, expFraction, groupUnits, parseMath, textWidth } from '@/utils/math'
import { speakMath } from '@/utils/speech'
import MathText from '@/components/MathText.vue'

const mountMath = (text: string, display = false) => mount(MathText, { props: { text, display }, global: { plugins: [i18n] } })

describe('world 14 notation: parsing', () => {
  it('negative and fractional exponents', () => {
    expect(parseMath('2^(−3)')).toEqual([{ type: 'pow', base: '2', exp: '−3' }])
    expect(parseMath('2^-3')).toEqual([{ type: 'pow', base: '2', exp: '−3' }])
    expect(parseMath('2⁻³')).toEqual([{ type: 'pow', base: '2', exp: '−3' }])
    expect(parseMath('8^(2/3)')).toEqual([{ type: 'pow', base: '8', exp: '2/3' }])
    expect(parseMath('(4/9)^(1/2)')).toEqual([{ type: 'pow', base: '(4/9)', exp: '1/2' }])
    expect(parseMath('2ⁿ')).toEqual([{ type: 'pow', base: '2', exp: 'n' }])
    expect(expFraction('2/3')).toEqual(['2', '3'])
    expect(expFraction('−1/2')).toEqual(['−1', '2'])
    expect(expFraction('-1/2')).toEqual(['−1', '2'])
    expect(expFraction('m/n')).toEqual(['m', 'n'])
    expect(expFraction('−3')).toBeNull()
    expect(expFraction('n + 1')).toBeNull()
  })

  it('logarithms (docs/API.md "World 14 notation"): Unicode and underscore bases, the argument, ln', () => {
    expect(parseMath('log₂ 8 = ?')).toEqual([{ type: 'log', name: 'log', base: '2', arg: '8' }, { type: 'text', text: ' = ?' }])
    expect(parseMath('log₁₀ 1000')).toEqual([{ type: 'log', name: 'log', base: '10', arg: '1000' }])
    expect(parseMath('log₂₅ 5')).toEqual([{ type: 'log', name: 'log', base: '25', arg: '5' }])
    expect(parseMath('log₂ (1/8) = ?')[0]).toEqual({ type: 'log', name: 'log', base: '2', arg: '(1/8)' })
    expect(parseMath('log₃ (9^4)')).toEqual([{ type: 'log', name: 'log', base: '3', arg: '(9^4)' }])
    expect(parseMath('log₂ (x − 1) = 3')[0]).toEqual({ type: 'log', name: 'log', base: '2', arg: '(x − 1)' })
    expect(parseMath('log₂ 4 + log₂ 8 = log₂ ?')).toEqual([
      { type: 'log', name: 'log', base: '2', arg: '4' },
      { type: 'text', text: ' + ' },
      { type: 'log', name: 'log', base: '2', arg: '8' },
      { type: 'text', text: ' = ' },
      { type: 'log', name: 'log', base: '2', arg: '?' },
    ])
    expect(parseMath('log₂ x = 5')[0]).toEqual({ type: 'log', name: 'log', base: '2', arg: 'x' })
    expect(parseMath('ln 7 ÷ ln 2')).toEqual([
      { type: 'log', name: 'ln', base: '', arg: '7' },
      { type: 'text', text: ' ÷ ' },
      { type: 'log', name: 'ln', base: '', arg: '2' },
    ])
    expect(parseMath('log_2(8)')).toEqual([{ type: 'log', name: 'log', base: '2', arg: '(8)' }])
    expect(parseMath('log_b(x)')).toEqual([{ type: 'log', name: 'log', base: 'b', arg: '(x)' }])
    expect(parseMath('log 100')).toEqual([{ type: 'log', name: 'log', base: '', arg: '100' }])
    // a base without a simple argument still gets its subscript
    expect(parseMath('the log₂ of a number')[1]).toEqual({ type: 'log', name: 'log', base: '2' })
    // words are never logarithms
    expect(parseMath('blog login logo lnx').every((t) => t.type === 'text')).toBe(true)
  })

  it('a power of a power with a bracketed exponent inside', () => {
    expect(parseMath('(a^(−2))^3 = a^?')).toEqual([
      { type: 'pow', base: '(a^(−2))', exp: '3' },
      { type: 'text', text: ' = ' },
      { type: 'pow', base: 'a', exp: '?' },
    ])
    expect(parseMath('(a^2)^3 × a^(−4) = a^?')[0]).toEqual({ type: 'pow', base: '(a^2)', exp: '3' })
    expect(parseMath('(1/2)^(−3)')).toEqual([{ type: 'pow', base: '(1/2)', exp: '−3' }])
    expect(parseMath('m(t) = 640 × (1/2)^t')[1]).toEqual({ type: 'pow', base: '(1/2)', exp: 't' })
    expect(parseMath('A(t) = 2000 × 1.1^t')[1]).toEqual({ type: 'pow', base: '1.1', exp: 't' })
  })

  it('subscripts and roots', () => {
    expect(parseMath('S_10 = ?')[0]).toEqual({ type: 'sub', base: 'S', sub: '10' })
    expect(parseMath('S_∞')).toEqual([{ type: 'sub', base: 'S', sub: '∞' }])
    expect(parseMath('a₁ = 3')[0]).toEqual({ type: 'sub', base: 'a', sub: '1' })
    expect(parseMath('Sₙ')[0]).toEqual({ type: 'sub', base: 'S', sub: 'n' })
    expect(parseMath('∛8')).toEqual([{ type: 'sqrt', arg: '8', index: 3 }])
    expect(parseMath('∜16')).toEqual([{ type: 'sqrt', arg: '16', index: 4 }])
    expect(parseMath('√16')).toEqual([{ type: 'sqrt', arg: '16' }])
  })

  it('an equation with a logarithm stays one unbreakable unit', () => {
    const g = groupUnits(parseMath('Find x if log₂ x = 5 today'))
    const unit = g.find((x) => x.unit)!
    expect(unit.tokens[0]).toMatchObject({ type: 'log', base: '2', arg: 'x' })
    expect(unit.tokens.map((t) => (t.type === 'text' ? t.text : '')).join('')).toBe(' = 5')
    // the change-of-base choice is one unit too
    expect(groupUnits(parseMath('ln 7 ÷ ln 2')).filter((x) => x.unit)).toHaveLength(1)
  })
})

describe('world 14 notation: read aloud', () => {
  it('English', () => {
    expect(speakMath('log₂ 8 = ?', 'en')).toBe('log base 2 of 8 equals ?')
    expect(speakMath('log_2(8)', 'en')).toBe('log base 2 of 8')
    expect(speakMath('log₂ (1/8) = ?', 'en')).toBe('log base 2 of 1 over 8 equals ?')
    expect(speakMath('log₂ 4 + log₂ 8 = log₂ ?', 'en')).toBe('log base 2 of 4 plus log base 2 of 8 equals log base 2 of ?')
    expect(speakMath('log₃ (9^4)', 'en')).toBe('log base 3 of 9 to the power of 4')
    expect(speakMath('log 100', 'en')).toBe('log of 100')
    expect(speakMath('ln 7 ÷ ln 2', 'en')).toBe('natural log of 7 divided by natural log of 2')
    expect(speakMath('(a^(−2))^3', 'en')).toBe('(a to the power of minus 2) cubed')
    expect(speakMath('27^(1/3)', 'en')).toBe('27 to the power of 1 over 3')
    expect(speakMath('2^(−3)', 'en')).toBe('2 to the power of minus 3')
    expect(speakMath('8^(2/3)', 'en')).toBe('8 to the power of 2 over 3')
    expect(speakMath('16^(−1/2)', 'en')).toBe('16 to the power of minus 1 over 2')
    expect(speakMath('a⁻²', 'en')).toBe('a to the power of minus 2')
    expect(speakMath('aⁿ · aᵐ', 'en')).toContain('a to the power of n')
    expect(speakMath('S_10 = ?', 'en')).toBe('S sub 10 equals ?')
    expect(speakMath('S_∞', 'en')).toBe('S sub infinity')
    expect(speakMath('∛8', 'en')).toBe('cube root of 8')
  })

  it('every language says the base and never the raw notation', () => {
    const expected: Record<string, string[]> = {
      en: ['log base 2 of 8', 'to the power of minus 1 over 2'],
      es: ['logaritmo en base 2 de 8', 'elevado a menos 1 sobre 2'],
      eu: ['8-ren 2 oinarriko logaritmoa', 'ber'],
      ca: ['logaritme en base 2 de 8', 'elevat a menys 1 sobre 2'],
      gl: ['logaritmo en base 2 de 8', 'elevado a menos 1 sobre 2'],
    }
    for (const loc of LOCALES) {
      const s = speakMath('log₂ 8 = 3, 16^(−1/2), ln 7, S_n, ∛8', loc)
      for (const piece of expected[loc]) expect(s, loc).toContain(piece)
      expect(s, loc).not.toMatch(/log₂|_|\^|∛|math\./)
    }
  })
})

describe('world 14 notation: rendering', () => {
  it('a fractional exponent is a small stacked fraction, labelled as words', () => {
    const w = mountMath('8^(2/3) = ?')
    const frac = w.find('[data-testid="m-exp-frac"]')
    expect(frac.exists()).toBe(true)
    expect(frac.find('.m-exp-num').text()).toBe('2')
    expect(frac.find('.m-exp-den').text()).toBe('3')
    expect(w.find('.m-pow').attributes('aria-label')).toBe('8 to the power of 2 over 3')
    // a negative whole exponent stays a plain superscript
    const n = mountMath('2^(−3)')
    expect(n.find('[data-testid="m-exp-frac"]').exists()).toBe(false)
    expect(n.find('sup.m-exp').text()).toBe('−3')
  })

  it('a logarithm shows its base as a subscript and reads "log base 2 of 8"', () => {
    const w = mountMath('log₂ 8 + log₂ (1/4)')
    const logs = w.findAll('.m-log')
    expect(logs).toHaveLength(2)
    expect(logs[0].find('.m-log-name').text()).toBe('log')
    expect(logs[0].find('sub.m-sub').text()).toBe('2')
    expect(logs[0].attributes('role')).toBe('img')
    expect(logs[0].attributes('aria-label')).toBe('log base 2 of 8')
    expect(logs[0].find('.m-log-arg').text()).toBe('8')
    expect(logs[1].attributes('aria-label')).toBe('log base 2 of 1 over 4')
    expect(logs[1].find('.m-log-arg .m-frac').exists()).toBe(true)
    expect(w.text()).not.toMatch(/[_₂]/)
    const s = mountMath('S_10 = ?')
    expect(s.find('.m-subs sub').text()).toBe('10')
    expect(s.find('.m-subs').attributes('aria-label')).toBe('S sub 10')
    const r = mountMath('∛27')
    expect(r.find('.m-root-index').text()).toBe('3')
    expect(r.find('.m-sqrt').attributes('aria-label')).toBe('cube root of 27')
  })
})

describe('world 14 choices: width estimate', () => {
  it('subscripts and stacked exponents are counted, so long choices get wider cells', () => {
    expect(textWidth('log₂ 8')).toBeGreaterThan(4)
    expect(textWidth('8^(2/3)')).toBeLessThan(textWidth('8^(2/3)'.replace(/[()]/g, '')) + 1)
    expect(choicesLayout(['log₃ 7', 'log₇ 3', '7/3', 'log₃ 4'])).toBe('short')
    // the change-of-base choices of log_basics are too wide for the short grid
    expect(choicesLayout(['ln 7 ÷ ln 2', 'ln 2 ÷ ln 7', 'ln 7 − ln 2', '7 ÷ 2'])).toBe('wide')
    expect(choicesLayout(['S_∞ = 8/(1 − 1/2) = 16', 'S_∞ = 8', 'S_∞ = 4', 'S_∞ = 12'])).toBe('wide')
    expect(choicesLayout(['log₂ 8 + log₂ 4 = log₂ 32', 'log₂ 12', '5', '6'])).toBe('long')
  })
})
