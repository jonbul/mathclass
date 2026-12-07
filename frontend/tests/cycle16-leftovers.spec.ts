/// Cycle 16 leftovers: Catalan typographic apostrophes, Galician "vendo-te", friends-list wording.
import { describe, expect, it } from 'vitest'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'

/** Every message of a locale with its dotted key. */
function entries(o: object, prefix = ''): [string, string][] {
  return Object.entries(o).flatMap(([k, v]) =>
    v && typeof v === 'object' ? entries(v, `${prefix}${k}.`) : [[`${prefix}${k}`, String(v)] as [string, string]],
  )
}

describe('Catalan apostrophes', () => {
  it('the whole ca locale uses ’ (never a straight \') inside words', () => {
    // a straight apostrophe glued to a letter on either side: l'app, d'{n}, s'ha …
    const bad = entries(ca).filter(([, s]) => /\p{L}'|'\p{L}/u.test(s))
    expect(bad.map(([k, s]) => `${k}: ${s}`)).toEqual([])
  })
  it('the privacy block uses ’ everywhere it elides', () => {
    for (const [k, s] of entries(ca.privacy)) expect(s, k).not.toContain("'")
    expect(ca.privacy.intro).toContain('l’app')
    expect(ca.privacy.storeAccount).toContain('nom d’usuari')
  })
})

describe('Galician "vendo-te"', () => {
  it('privacy seeBoard and the profile hint say friends will keep seeing YOU', () => {
    expect(gl.privacy.seeBoard).toContain('seguirán vendo-te')
    expect(gl.profile.showOnLeaderboardHint).toContain('seguirán vendo-te')
    expect(gl.privacy.seeBoard).not.toMatch(/seguirán vendo[^-]/)
    expect(gl.profile.showOnLeaderboardHint).not.toMatch(/seguirán vendo[^-]/)
  })
})

describe('privacy seeBoard: where friends still see you', () => {
  it('names the friends list and the friends leaderboard in all five languages', () => {
    expect(en.privacy.seeBoard).toContain('in your friends list and friends leaderboard')
    expect(es.privacy.seeBoard).toContain('en tu lista de amistades y en la clasificación de amistades')
    expect(eu.privacy.seeBoard).toContain('zure lagun-zerrendan eta lagunen sailkapenean')
    expect(ca.privacy.seeBoard).toContain('a la teva llista d’amistats i a la classificació d’amistats')
    expect(gl.privacy.seeBoard).toContain('na túa lista de amizades e na clasificación de amizades')
  })
})
