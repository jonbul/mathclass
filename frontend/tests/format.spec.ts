import { afterEach, describe, expect, it, vi } from 'vitest'
import { decimalSeparator, formatDateTime, formatTime, localizeDecimal } from '@/utils/format'
import type { Locale } from '@/api/types'

const LOCALES: Locale[] = ['eu', 'es', 'en']

afterEach(() => vi.restoreAllMocks())

describe('24-hour times', () => {
  it('formatTime asks Intl for hourCycle h23 in every locale', () => {
    const spy = vi.spyOn(Date.prototype, 'toLocaleTimeString')
    for (const l of LOCALES) formatTime(new Date(2026, 11, 5, 15, 4, 5), l)
    expect(spy).toHaveBeenCalledTimes(3)
    for (const [, opts] of spy.mock.calls) expect(opts).toMatchObject({ hourCycle: 'h23' })
  })

  it('formatDateTime asks Intl for hourCycle h23 (non-Basque locales)', () => {
    const spy = vi.spyOn(Date.prototype, 'toLocaleString')
    formatDateTime(new Date(2026, 11, 5, 15, 4).toISOString(), 'en')
    formatDateTime(new Date(2026, 11, 5, 15, 4).toISOString(), 'es')
    expect(spy).toHaveBeenCalledTimes(2)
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
  it('is a comma for eu/es and a point for en', () => {
    expect(decimalSeparator('eu')).toBe(',')
    expect(decimalSeparator('es')).toBe(',')
    expect(decimalSeparator('en')).toBe('.')
  })
  it('localizes plain decimals only', () => {
    expect(localizeDecimal('3.5', 'eu')).toBe('3,5')
    expect(localizeDecimal('-0,25', 'en')).toBe('-0.25')
    expect(localizeDecimal('12', 'es')).toBe('12')
    expect(localizeDecimal('3/4', 'es')).toBe('3/4')
    expect(localizeDecimal('<', 'es')).toBe('<')
  })
})
