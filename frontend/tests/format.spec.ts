import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  decimalSeparator,
  formatDate,
  formatDateTime,
  formatPercent,
  formatTime,
  hasIntlLocale,
  intlLocale,
  localizeDecimal,
} from '@/utils/format'
import type { Locale } from '@/api/types'

const LOCALES: Locale[] = ['eu', 'es', 'ca', 'gl', 'en']

afterEach(() => vi.restoreAllMocks())

describe('24-hour times', () => {
  it('formatTime asks Intl for hourCycle h23 in every locale', () => {
    const spy = vi.spyOn(Date.prototype, 'toLocaleTimeString')
    for (const l of LOCALES) formatTime(new Date(2026, 11, 5, 15, 4, 5), l)
    expect(spy).toHaveBeenCalledTimes(LOCALES.length)
    for (const [, opts] of spy.mock.calls) expect(opts).toMatchObject({ hourCycle: 'h23' })
  })

  it('formatDateTime asks Intl for hourCycle h23 (non-Basque locales)', () => {
    const spy = vi.spyOn(Date.prototype, 'toLocaleString')
    formatDateTime(new Date(2026, 11, 5, 15, 4).toISOString(), 'en')
    formatDateTime(new Date(2026, 11, 5, 15, 4).toISOString(), 'es')
    formatDateTime(new Date(2026, 11, 5, 15, 4).toISOString(), 'ca')
    formatDateTime(new Date(2026, 11, 5, 15, 4).toISOString(), 'gl')
    expect(spy).toHaveBeenCalledTimes(4)
    for (const [, opts] of spy.mock.calls) expect(opts).toMatchObject({ hourCycle: 'h23' })
  })

  it('shows afternoon and midnight on a 24h clock', () => {
    for (const l of LOCALES) {
      expect(formatTime(new Date(2026, 11, 5, 15, 4, 5), l)).toBe('15:04:05')
      expect(formatTime(new Date(2026, 11, 5, 0, 7, 9), l)).toBe('00:07:09')
      expect(formatDateTime(new Date(2026, 11, 5, 15, 4).toISOString(), l)).toContain('15:04')
    }
  })
})

describe('decimal separator', () => {
  it('is a comma for eu/es/ca/gl and a point for en', () => {
    expect(decimalSeparator('eu')).toBe(',')
    expect(decimalSeparator('es')).toBe(',')
    expect(decimalSeparator('ca')).toBe(',')
    expect(decimalSeparator('gl')).toBe(',')
    expect(decimalSeparator('en')).toBe('.')
  })
  it('localizes plain decimals only', () => {
    expect(localizeDecimal('3.5', 'eu')).toBe('3,5')
    expect(localizeDecimal('-0,25', 'en')).toBe('-0.25')
    expect(localizeDecimal('12', 'es')).toBe('12')
    expect(localizeDecimal('3/4', 'es')).toBe('3/4')
    expect(localizeDecimal('<', 'es')).toBe('<')
    expect(localizeDecimal('3.5', 'ca')).toBe('3,5')
    expect(localizeDecimal('0.25', 'gl')).toBe('0,25')
  })
})

describe('Catalan and Galician formatting', () => {
  const iso = new Date(2026, 11, 5, 15, 4).toISOString()

  it('uses the ca-ES / gl-ES Intl locales', () => {
    expect(intlLocale('ca')).toBe('ca-ES')
    expect(intlLocale('gl')).toBe('gl-ES')
    const spy = vi.spyOn(Date.prototype, 'toLocaleDateString')
    formatDate(iso, 'ca')
    formatDate(iso, 'gl')
    expect(spy.mock.calls.map((c) => c[0])).toEqual(['ca-ES', 'gl-ES'])
  })

  it('formats dates in the language when Intl has the data (Node ships full ICU)', () => {
    expect(hasIntlLocale('ca')).toBe(true)
    expect(hasIntlLocale('gl')).toBe(true)
    expect(formatDate(iso, 'ca')).toMatch(/^5 de des\.? (de |del )?2026$/)
    expect(formatDate(iso, 'gl')).toMatch(/^5 de dec\.? de 2026$/)
    for (const l of ['ca', 'gl'] as const) expect(formatDateTime(iso, l)).toMatch(/15:04$/)
  })

  it('uses a decimal comma and a spaced percent sign', () => {
    expect(new Intl.NumberFormat(intlLocale('ca')).format(3.5)).toBe('3,5')
    expect(new Intl.NumberFormat(intlLocale('gl')).format(3.5)).toBe('3,5')
    expect(formatPercent(0.6, 'ca').replace(/\s/g, ' ')).toBe('60 %')
    expect(formatPercent(0.6, 'gl').replace(/\s/g, ' ')).toBe('60 %')
  })

  describe('when the browser lacks the locale data', () => {
    const noIntl = () => vi.spyOn(Intl.DateTimeFormat, 'supportedLocalesOf').mockReturnValue([])

    it('detects the missing data', () => {
      noIntl()
      expect(hasIntlLocale('gl')).toBe(false)
    })

    it('falls back to numeric 24h formats instead of the browser default language', () => {
      noIntl()
      const dateSpy = vi.spyOn(Date.prototype, 'toLocaleDateString')
      const dtSpy = vi.spyOn(Date.prototype, 'toLocaleString')
      const tSpy = vi.spyOn(Date.prototype, 'toLocaleTimeString')
      for (const l of ['ca', 'gl'] as const) {
        expect(formatDate(iso, l)).toBe('05/12/2026')
        expect(formatDateTime(iso, l)).toBe('05/12/2026 15:04')
        expect(formatTime(new Date(2026, 11, 5, 0, 7, 9), l)).toBe('00:07:09')
        expect(formatPercent(0.6, l)).toBe('60\u00a0%')
      }
      expect(formatPercent(0.6, 'en')).toBe('60%')
      expect(dateSpy).not.toHaveBeenCalled()
      expect(dtSpy).not.toHaveBeenCalled()
      expect(tSpy).not.toHaveBeenCalled()
    })

    it('survives an Intl that throws', () => {
      vi.spyOn(Intl.DateTimeFormat, 'supportedLocalesOf').mockImplementation(() => {
        throw new RangeError('no ICU')
      })
      expect(formatDate(iso, 'gl')).toBe('05/12/2026')
    })
  })
})
