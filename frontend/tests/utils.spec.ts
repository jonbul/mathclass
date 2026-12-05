import { describe, expect, it } from 'vitest'
import { levelForXp, levelProgress, xpForLevel } from '@/utils/level'
import { pickL10n } from '@/utils/l10n'
import { isSubmittable, sanitizeAnswer } from '@/utils/answer'

describe('level', () => {
  it('matches the API formula', () => {
    expect(levelForXp(0)).toBe(1)
    expect(levelForXp(99)).toBe(1)
    expect(levelForXp(100)).toBe(2)
    expect(levelForXp(399)).toBe(2)
    expect(levelForXp(400)).toBe(3)
    expect(xpForLevel(3)).toBe(400)
  })
  it('computes progress to the next level', () => {
    const p = levelProgress(250)
    expect(p).toMatchObject({ level: 2, from: 100, to: 400, remaining: 150 })
    expect(p.ratio).toBeCloseTo(0.5)
  })
})

describe('pickL10n', () => {
  it('picks the locale and falls back to en', () => {
    expect(pickL10n({ en: 'Add', es: 'Sumar', eu: 'Batuketa' }, 'eu')).toBe('Batuketa')
    expect(pickL10n({ en: 'Add', es: '', eu: '' }, 'es')).toBe('Add')
    expect(pickL10n(null, 'en')).toBe('')
  })
  it('picks ca / gl when present', () => {
    const v = { en: 'Add', es: 'Sumar', eu: 'Batuketa', ca: 'Sumar-hi', gl: 'Sumar xa' }
    expect(pickL10n(v, 'ca')).toBe('Sumar-hi')
    expect(pickL10n(v, 'gl')).toBe('Sumar xa')
  })
  it('falls back to es, then en, when the current locale is missing or empty', () => {
    expect(pickL10n({ en: 'Add', es: 'Sumar', eu: 'Batuketa' }, 'ca')).toBe('Sumar')
    expect(pickL10n({ en: 'Add', es: 'Sumar', eu: 'Batuketa', gl: '' }, 'gl')).toBe('Sumar')
    expect(pickL10n({ en: 'Add', es: 'Sumar', eu: '' }, 'eu')).toBe('Sumar')
    expect(pickL10n({ en: 'Add', es: '' }, 'gl')).toBe('Add')
    expect(pickL10n({ ca: 'Només català' }, 'en')).toBe('Només català')
  })
})

describe('answer input', () => {
  it('keeps only numeric characters', () => {
    expect(sanitizeAnswer('12a')).toBe('12')
    expect(sanitizeAnswer('-3/4')).toBe('-3/4')
    expect(sanitizeAnswer('3,5')).toBe('3,5')
  })
  it('requires a digit', () => {
    expect(isSubmittable('  ')).toBe(false)
    expect(isSubmittable('-')).toBe(false)
    expect(isSubmittable('0')).toBe(true)
  })
})

import { formatDate, formatDateTime } from '@/utils/format'
describe('format', () => {
  it('formats Basque dates numerically', () => {
    const iso = new Date(2026, 11, 5, 9, 7).toISOString()
    expect(formatDate(iso, 'eu')).toBe('2026/12/05')
    expect(formatDateTime(iso, 'eu')).toBe('2026/12/05 09:07')
    expect(formatDate('garbage', 'en')).toBe('—')
  })
})
