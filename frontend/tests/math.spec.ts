import { afterEach, describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { applyLocale, i18n } from '@/i18n'
import MathText from '@/components/MathText.vue'
import { hasMath, localizeDecimals, parseMath, prettyMinus, spokenMath } from '@/utils/math'
import type { Locale } from '@/api/types'

const tEn = (k: string, p: Record<string, string>) => i18n.global.t(k, p)

afterEach(() => applyLocale('en'))

describe('parseMath', () => {
  it('finds fractions', () => {
    expect(parseMath('3/4 + 1/4 = ?')).toEqual([
      { type: 'frac', num: '3', den: '4' },
      { type: 'text', text: ' + ' },
      { type: 'frac', num: '1', den: '4' },
      { type: 'text', text: ' = ?' },
    ])
    expect(parseMath('?/8')).toEqual([{ type: 'frac', num: '?', den: '8' }])
  })
  it('keeps the sign of a negative fraction outside the bar', () => {
    expect(parseMath('−3/4')).toEqual([
      { type: 'text', text: '−' },
      { type: 'frac', num: '3', den: '4' },
    ])
  })
  it('does not treat decimals, spaced division or ratios as fractions', () => {
    expect(hasMath('0,5/2')).toBe(false)
    expect(hasMath('1/2.5')).toBe(false)
    expect(hasMath('6 / 3')).toBe(false)
    expect(hasMath('3:4')).toBe(false)
    expect(hasMath('12 − 5 = ?')).toBe(false)
    expect(hasMath('1/2/3')).toBe(false)
  })
  it('finds powers in caret and superscript form', () => {
    expect(parseMath('2^3 = ?')).toEqual([
      { type: 'pow', base: '2', exp: '3' },
      { type: 'text', text: ' = ?' },
    ])
    expect(parseMath('10^-2')).toEqual([{ type: 'pow', base: '10', exp: '−2' }])
    expect(parseMath('(−2)^3')).toEqual([{ type: 'pow', base: '(−2)', exp: '3' }])
    expect(parseMath('5²')).toEqual([{ type: 'pow', base: '5', exp: '2' }])
    expect(parseMath('10⁰ = ?')[0]).toEqual({ type: 'pow', base: '10', exp: '0' })
  })
  it('finds square roots', () => {
    expect(parseMath('√49 = ?')).toEqual([
      { type: 'sqrt', arg: '49' },
      { type: 'text', text: ' = ?' },
    ])
    expect(parseMath('√(9/16)')).toEqual([{ type: 'sqrt', arg: '(9/16)' }])
  })
  it('leaves plain text untouched', () => {
    expect(parseMath('7 × 8 = ?')).toEqual([{ type: 'text', text: '7 × 8 = ?' }])
    expect(parseMath('')).toEqual([])
  })
})

describe('localizeDecimals', () => {
  it('uses the locale separator inside texts but leaves lists alone', () => {
    expect(localizeDecimals('0.75 = ?/100', 'es')).toBe('0,75 = ?/100')
    expect(localizeDecimals('0,75 + 1,5', 'en')).toBe('0.75 + 1.5')
    expect(localizeDecimals('2, 4, ?', 'en')).toBe('2, 4, ?')
  })
})

describe('prettyMinus', () => {
  it('shows signed numbers with a real minus sign, keeps spaced subtraction', () => {
    expect(prettyMinus('-4')).toBe('−4')
    expect(prettyMinus('3 + (-8) = -5')).toBe('3 + (−8) = −5')
    expect(prettyMinus('7 - 3')).toBe('7 - 3')
  })
})

describe('spokenMath', () => {
  it('reads fractions, powers and roots', () => {
    expect(spokenMath('3/4 + 1', tEn)).toBe('3 over 4 + 1')
    // cycle 20 audit: 2 and 3 are "squared" / "cubed"
    expect(spokenMath('2^3', tEn)).toBe('2 cubed')
    expect(spokenMath('2^4', tEn)).toBe('2 to the power of 4')
    expect(spokenMath('√49', tEn)).toBe('square root of 49')
    expect(spokenMath('√(9/16)', tEn)).toBe('square root of 9 over 16')
    expect(spokenMath('(2/3)^2', tEn)).toBe('(2 over 3) squared')
  })
})

describe('MathText component', () => {
  const render = (text: string, locale?: Locale) =>
    mount(MathText, { props: { text, locale }, global: { plugins: [i18n] }, attachTo: document.body })

  it('renders a stacked fraction with an accessible label', () => {
    const w = render('3/4 + 1/4 = ?')
    const fracs = w.findAll('.m-frac')
    expect(fracs).toHaveLength(2)
    expect(fracs[0].attributes('role')).toBe('img')
    expect(fracs[0].attributes('aria-label')).toBe('3 over 4')
    expect(fracs[0].find('.m-num').text()).toBe('3')
    expect(fracs[0].find('.m-den').text()).toBe('4')
    expect(w.text()).toContain('= ?')
    w.unmount()
  })

  it('renders powers as superscripts', () => {
    const w = render('2^3 = ?')
    const pow = w.find('.m-pow')
    expect(pow.attributes('aria-label')).toBe('2 cubed')
    expect(pow.find('.m-base').text()).toBe('2')
    expect(pow.find('sup.m-exp').text()).toBe('3')
    w.unmount()
  })

  it('renders a square root with a vinculum over the argument', () => {
    const w = render('√(9/16)')
    const root = w.find('.m-sqrt')
    expect(root.attributes('aria-label')).toBe('square root of 9 over 16')
    expect(root.find('.m-rad').attributes('aria-hidden')).toBe('true')
    // the parentheses are replaced by the bar; the fraction inside is stacked too
    expect(root.find('.m-arg .m-frac').exists()).toBe(true)
    expect(root.find('.m-arg').text()).not.toContain('(')
    w.unmount()
  })

  it('renders a power of a parenthesised negative number', () => {
    const w = render('(−2)^3')
    expect(w.find('.m-base').text()).toBe('(−2)')
    // cycle 20: the minus sign is spoken as a word
    expect(w.find('.m-pow').attributes('aria-label')).toBe('(minus 2) cubed')
    w.unmount()
  })

  it.each<[Locale, string, string, string]>([
    ['es', '3 sobre 4', '2 al cubo', 'raíz cuadrada de 49'],
    ['eu', '3 zati 4', '2 ber hiru', '49 zenbakiaren erro karratua'],
    ['ca', '3 sobre 4', '2 al cub', 'arrel quadrada de 49'],
    ['gl', '3 sobre 4', '2 ao cubo', 'raíz cadrada de 49'],
  ])('labels are translated (%s)', (loc, frac, pow, root) => {
    applyLocale(loc)
    const w = render('3/4, 2^3, √49')
    expect(w.find('.m-frac').attributes('aria-label')).toBe(frac)
    expect(w.find('.m-pow').attributes('aria-label')).toBe(pow)
    expect(w.find('.m-sqrt').attributes('aria-label')).toBe(root)
    w.unmount()
  })

  it('localizes decimals when given a locale', () => {
    const w = render('0.25 = 1/4', 'es')
    expect(w.text()).toContain('0,25')
    w.unmount()
  })

  it('never uses inline style attributes (CSP style-src self)', () => {
    const w = render('3/4 + 2^3 − √(9/16) + 5²')
    expect(w.element.parentElement?.querySelectorAll('[style]').length).toBe(0)
    expect(document.body.innerHTML).not.toContain('style=')
    w.unmount()
  })

  it('shows a negative correct answer with a minus sign', () => {
    const w = render('-8', 'en')
    expect(w.text()).toBe('−8')
    w.unmount()
  })

  it('plain text stays plain text', () => {
    const w = render('7 × 8 = ?')
    // cycle 20: only the × gets a spoken label ("times"); the text itself is unchanged
    expect(w.findAll('[role="img"]').map((x) => x.attributes('aria-label'))).toEqual(['times'])
    expect(w.text()).toBe('7 × 8 = ?')
    w.unmount()
  })
})
