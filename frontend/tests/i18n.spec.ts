import { describe, expect, it } from 'vitest'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'

function keys(o: object, prefix = ''): string[] {
  return Object.entries(o).flatMap(([k, v]) =>
    v && typeof v === 'object' ? keys(v, `${prefix}${k}.`) : [`${prefix}${k}`],
  )
}

describe('locales', () => {
  it('have the same keys', () => {
    const base = keys(en).sort()
    expect(keys(es).sort()).toEqual(base)
    expect(keys(eu).sort()).toEqual(base)
  })
  it('translate every API error code', () => {
    for (const code of ['validation_error', 'invalid_credentials', 'unauthorized', 'password_change_required', 'forbidden', 'not_found', 'email_taken', 'username_taken', 'rate_limited', 'internal']) {
      expect(eu.errors).toHaveProperty(code)
    }
  })
})
