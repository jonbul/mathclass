import { afterEach, describe, expect, it, vi } from 'vitest'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { applyLocale, detectLocale, i18n, isLocale } from '@/i18n'
import { LOCALES } from '@/api/types'

function keys(o: object, prefix = ''): string[] {
  return Object.entries(o).flatMap(([k, v]) =>
    v && typeof v === 'object' ? keys(v, `${prefix}${k}.`) : [`${prefix}${k}`],
  )
}
function leaves(o: object): string[] {
  return Object.values(o).flatMap((v) => (v && typeof v === 'object' ? leaves(v) : [String(v)]))
}

const ALL = { en, es, eu, ca, gl }

describe('locales', () => {
  it('have the same keys (all five)', () => {
    const base = keys(en).sort()
    for (const loc of [es, eu, ca, gl]) expect(keys(loc).sort()).toEqual(base)
  })
  it('have no empty strings', () => {
    for (const [name, loc] of Object.entries(ALL)) {
      for (const s of leaves(loc)) expect(s.trim(), `${name}: empty text`).not.toBe('')
    }
  })
  it('translate every API error code', () => {
    for (const code of ['validation_error', 'invalid_credentials', 'unauthorized', 'password_change_required', 'forbidden', 'not_found', 'email_taken', 'username_taken', 'method_not_allowed', 'payload_too_large', 'rate_limited', 'internal']) {
      for (const loc of Object.values(ALL)) expect(loc.errors).toHaveProperty(code)
    }
  })
  it('ca and gl are real translations, not copies of es', () => {
    const esLeaves = leaves(es)
    // Proper nouns, codes and true cognates ("MathClass", "XP", "Perfil", "Mapa de mundos" in gl…)
    // may coincide; Galician legitimately shares more words with Spanish than Catalan does.
    const ratio = (loc: object) => leaves(loc).filter((s, i) => s === esLeaves[i]).length / esLeaves.length
    expect(ratio(ca)).toBeLessThan(0.15)
    expect(ratio(gl)).toBeLessThan(0.35)
    expect(ca.practice.check).toBe('Comprova')
    expect(gl.auth.password).toBe('Contrasinal')
  })
  it('registers ca and gl messages and pluralizes days', () => {
    expect(i18n.global.availableLocales).toEqual(expect.arrayContaining(['en', 'es', 'eu', 'ca', 'gl']))
    applyLocale('ca')
    expect(i18n.global.t('common.days', { n: 1 }, 1)).toBe('1 dia')
    expect(i18n.global.t('common.days', { n: 3 }, 3)).toBe('3 dies')
    applyLocale('gl')
    expect(i18n.global.t('common.days', { n: 1 }, 1)).toBe('1 día')
    expect(i18n.global.t('common.days', { n: 3 }, 3)).toBe('3 días')
    applyLocale('en')
  })
})

describe('locale list', () => {
  it('switcher order is EU · ES · CA · GL · EN', () => {
    expect(LOCALES).toEqual(['eu', 'es', 'ca', 'gl', 'en'])
  })
  it('accepts the two new codes', () => {
    expect(isLocale('ca')).toBe(true)
    expect(isLocale('gl')).toBe(true)
    expect(isLocale('fr')).toBe(false)
  })
})

describe('detectLocale', () => {
  afterEach(() => {
    vi.restoreAllMocks()
    localStorage.clear()
  })
  const browser = (langs: string[]) => vi.spyOn(navigator, 'languages', 'get').mockReturnValue(langs)

  it.each([
    [['ca-ES'], 'ca'],
    [['ca-ES-valencia', 'es-ES'], 'ca'],
    [['CA'], 'ca'],
    [['gl-ES', 'es'], 'gl'],
    [['gl'], 'gl'],
    [['fr-FR', 'gl-ES'], 'gl'],
    [['fr-FR', 'de'], 'eu'],
  ])('maps browser languages %j → %s', (langs, expected) => {
    localStorage.clear()
    browser(langs)
    expect(detectLocale()).toBe(expected)
  })

  it('a stored ca/gl choice wins over the browser', () => {
    browser(['es-ES'])
    localStorage.setItem('mc_locale', 'gl')
    expect(detectLocale()).toBe('gl')
  })

  it('applyLocale updates <html lang>', () => {
    applyLocale('ca')
    expect(document.documentElement.lang).toBe('ca')
    applyLocale('gl')
    expect(document.documentElement.lang).toBe('gl')
    applyLocale('en')
  })
})

describe('cycle-3 QA text fixes (ca / gl / es / eu)', () => {
  it('username taken', () => {
    expect(ca.errors.username_taken).toBe('Aquest nom d’usuari ja està en ús.')
    expect(gl.errors.username_taken).toBe('Ese nome de usuario xa está en uso.')
  })
  it('no plans', () => {
    expect(ca.claude.noPlans).toBe('Encara no hi ha plans')
    expect(gl.claude.noPlans).toBe('Aínda non hai plans')
  })
  it('ca username hint says "xifres", not "números"', () => {
    expect(ca.auth.usernameHint).toContain('xifres')
    expect(ca.auth.usernameHint).not.toContain('números')
    expect(ca.auth.usernameInvalid).toContain('xifres')
  })
  it('the Tester agent label is translated', () => {
    expect(ca.claude.agent.tester).toBe('Verificador')
    expect(gl.claude.agent.tester).toBe('Probador')
    expect(es.claude.agent.tester).toBe('Verificador')
    expect(eu.claude.agent.tester).toBe('Probatzailea')
    expect(en.claude.agent.tester).toBe('Tester')
    for (const l of [en, es, eu, ca, gl]) expect(l.claude.agent.infra).toBeTruthy()
  })
})

describe('cycle-4 strings (keypad hints, math labels)', () => {
  const NEW = ['hintInteger', 'hintNegative', 'hintDecimal', 'hintFraction', 'hintRatio'] as const
  it('exist in all five languages and differ per language', () => {
    for (const k of NEW) {
      const values = Object.values(ALL).map((loc) => loc.practice[k])
      expect(new Set(values).size, k).toBe(5)
    }
  })
  it('decimal hint has the placeholders; fraction/ratio hints show the symbol', () => {
    for (const loc of Object.values(ALL)) {
      expect(loc.practice.hintDecimal).toContain('{example}')
      expect(loc.practice.hintFraction).toContain('3/4')
      expect(loc.practice.hintRatio).toContain('3:4')
      expect(loc.practice.hintNegative).toContain('−')
      expect(loc.math.over).toMatch(/\{a\}.*\{b\}/)
      expect(loc.math.power).toMatch(/\{base\}.*\{exp\}/)
      expect(loc.math.sqrt).toContain('{x}')
    }
  })
  it('compile and interpolate in every locale', () => {
    for (const l of LOCALES) {
      applyLocale(l)
      expect(i18n.global.t('practice.hintRatio')).toContain('3:4')
      expect(i18n.global.t('practice.hintDecimal', { example: '3,5' })).toContain('3,5')
      expect(i18n.global.t('math.over', { a: '3', b: '4' })).toMatch(/^3 .+ 4$/)
    }
    applyLocale('en')
  })
})
