/**
 * Cycle 30 — world 16 notation (docs/API.md "World 16 notation"): matrices drawn as bracketed
 * grids and read "2 by 2 matrix, row 1: 1, 2; row 2: 3, 4"; entries (A + B)₂₁, det(A), A⁻¹, Aᵀ;
 * sets {…}, ∪ ∩ ∖ ∅, complements A′ / (A ∪ B)′ (only with set notation: elsewhere A′ stays a
 * prime), n(A); logic ¬ ∧ ∨ → ↔ ≡ ("if p then q") and the truth values T / F shown with each
 * language's letters (V/F, E/F) and read as words — in five languages; expression layout (the
 * implication is never the "→ asked" separator) and the choice grid (matrices never clipped).
 */
import { beforeEach, describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { applyLocale, i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { choicesLayout, layoutExpression, parseMath, textWidth } from '@/utils/math'
import { speakAnswer, speakMath } from '@/utils/speech'
import MathText from '@/components/MathText.vue'
import AnswerView from '@/components/AnswerView.vue'

const mountMath = (text: string, display = false) => mount(MathText, { props: { text, display }, global: { plugins: [i18n] } })

beforeEach(() => applyLocale('en'))

describe('matrices', () => {
  it('parsed as one grid token, entries kept whole (negatives, fractions, decimal commas)', () => {
    expect(parseMath('[[1, 2], [3, 4]]')).toEqual([{ type: 'matrix', rows: [['1', '2'], ['3', '4']] }])
    expect(parseMath('A = [[2, −1, 0], [3, 4, 1]]')[1]).toEqual({ type: 'matrix', rows: [['2', '−1', '0'], ['3', '4', '1']] })
    expect(parseMath('[[3/5, −7/10], [−1/5, 2/5]]')[0]).toEqual({ type: 'matrix', rows: [['3/5', '−7/10'], ['−1/5', '2/5']] })
    expect(parseMath('[[0,5, 1], [2, 3]]')[0]).toEqual({ type: 'matrix', rows: [['0,5', '1'], ['2', '3']] })
    // ragged rows are not a matrix
    expect(parseMath('[[1, 2], [3]]').every((t) => t.type === 'text')).toBe(true)
  })

  it('drawn as a grid between brackets, one cell per entry, a fraction stacked inside its cell', () => {
    const w = mountMath('A = [[3/5, −7/10], [−1/5, 2/5]]')
    const m = w.get('[data-testid="m-matrix"]')
    expect(m.findAll('.m-mat-br')).toHaveLength(2)
    expect(m.find('.m-mat-grid').classes()).toContain('m-mat-c2')
    expect(m.findAll('.m-mat-cell')).toHaveLength(4)
    expect(m.findAll('.m-mat-cell .m-frac')).toHaveLength(4)
    expect(w.text()).not.toContain('[')
    expect(m.attributes('role')).toBe('img')
    expect(m.attributes('aria-label')).toBe('2 by 2 matrix, row 1: 3 over 5, minus 7 over 10; row 2: minus 1 over 5, 2 over 5')
    expect(mountMath('[[2, −1, 0], [3, 4, 1]]').get('.m-mat-grid').classes()).toContain('m-mat-c3')
  })

  it('read aloud in five languages', () => {
    const want: Record<string, string> = {
      en: '2 by 2 matrix, row 1: 1, 2; row 2: 3, 4',
      es: 'matriz de 2 por 2, fila 1: 1, 2; fila 2: 3, 4',
      ca: 'matriu de 2 per 2, fila 1: 1, 2; fila 2: 3, 4',
      gl: 'matriz de 2 por 2, fila 1: 1, 2; fila 2: 3, 4',
      eu: '2 bider 2 matrizea, 1. errenkada: 1, 2; 2. errenkada: 3, 4',
    }
    for (const l of LOCALES) expect(speakMath('[[1, 2], [3, 4]]', l), l).toBe(want[l])
    // a matrix answer (correct_answer, ASCII minus) in the announcement
    expect(speakAnswer('[[1, -2], [3/5, 4]]', 'en')).toBe('2 by 2 matrix, row 1: 1, minus 2; row 2: 3 over 5, 4')
  })

  it('det(A), A⁻¹, Aᵀ, entries (A + B)₂₁', () => {
    expect(parseMath('det(A) = ?')[0]).toEqual({ type: 'det', arg: '(A)' })
    expect(parseMath('A⁻¹')).toEqual([{ type: 'mop', m: 'A', op: 'inv', mark: '⁻¹' }])
    expect(parseMath('Aᵀ = ?')[0]).toEqual({ type: 'mop', m: 'A', op: 'transpose', mark: 'ᵀ' })
    expect(parseMath('(A + B)₂₁ = ?')[0]).toEqual({ type: 'entry', m: '(A + B)', r: '2', c: '1' })
    expect(parseMath('(A⁻¹)₁₂')[0]).toEqual({ type: 'entry', m: '(A⁻¹)', r: '1', c: '2' })
    expect(speakMath('det(A) = ?', 'en')).toBe('the determinant of A equals ?')
    expect(speakMath('A⁻¹ = ?', 'en')).toBe('the inverse of A equals ?')
    expect(speakMath('Aᵀ', 'es')).toBe('la traspuesta de A')
    expect(speakMath('(A + B)₂₁ = ?', 'en')).toBe('the entry in row 2, column 1 of A plus B equals ?')
    expect(speakMath('(A⁻¹)₁₂', 'en')).toBe('the entry in row 1, column 2 of the inverse of A')
    for (const l of LOCALES) expect(speakMath('det(A)', l), l).not.toContain('det(')
    // drawn: the subscript digits of an entry, the inverse mark
    const w = mountMath('(AB)₂₁ = ?')
    expect(w.get('[data-testid="m-entry"] sub').text()).toBe('21')
    // series sums of world 14 are untouched (S₁₀ is not an entry)
    expect(parseMath('S₁₀ = ?')[0]).toEqual({ type: 'sub', base: 'S', sub: '10' })
  })

  it('a matrix answer in the feedback is drawn as a grid', () => {
    const w = mount(AnswerView, { props: { answer: '[[3/5, -7/10], [-1/5, 2/5]]', locale: 'en' }, global: { plugins: [i18n] } })
    expect(w.find('[data-testid="m-matrix"]').exists()).toBe(true)
  })
})

describe('sets', () => {
  it('∪ ∩ ∖ ∅ and {…} read aloud; n(A) is "n of A" (es "cardinal de A")', () => {
    expect(speakMath('A ∪ B = ?', 'en')).toBe('A union B equals ?')
    expect(speakMath('A ∩ B', 'es')).toBe('A intersección B')
    expect(speakMath('A ∖ B', 'en')).toBe('A minus B')
    expect(speakMath('{1, 3, 5}', 'en')).toBe('the set 1, 3, 5')
    expect(speakMath('∅', 'en')).toBe('the empty set')
    expect(speakMath('n(A ∪ B) = ?', 'en')).toBe('n of A union B equals ?')
    expect(speakMath('n(A)', 'es')).toBe('cardinal de A')
    for (const l of LOCALES) expect(speakMath('A ∪ B', l), l).not.toContain('∪')
  })

  it('complements: A′ and (A ∪ B)′ with set notation; A′ stays a prime elsewhere', () => {
    expect(parseMath('A′ ∪ B')[0]).toEqual({ type: 'mop', m: 'A', op: 'complement', mark: '′' })
    expect(parseMath('n((A ∪ B)′) = ?')[0]).toEqual({ type: 'count', s: '(A ∪ B)′' })
    expect(speakMath('A′ ∩ B', 'en')).toBe('the complement of A intersection B')
    expect(speakMath('n((A ∪ B)′) = ?', 'en')).toBe('n of the complement of A union B equals ?')
    expect(speakMath('U = {1, 2, 3}, B = {2} → B′ = ?', 'en')).not.toContain('prime')
    // a shaded-region choice alone
    expect(speakMath('B′', 'en')).toBe('the complement of B')
    expect(speakMath('U = {1, 2, 3}, A = {1} → A′ = ?', 'es')).toContain('el complementario de A')
    // world 13 transformations and world 15 derivatives keep their prime
    expect(parseMath('A′(3, 2)')[0]).toMatchObject({ type: 'prime', f: 'A' })
    expect(speakMath('f′(2)', 'en')).toBe('f prime of 2')
    // drawn and labelled
    const w = mountMath('n(A ∩ B) = ?')
    expect(w.find('[aria-label="n of A intersection B"]').exists()).toBe(true)
  })
})

describe('logic', () => {
  it('connectives read aloud; the implication is "if p then q"', () => {
    expect(speakMath('¬p ∧ q', 'en')).toBe('not p and q')
    expect(speakMath('p ∨ q', 'es')).toBe('p o q')
    expect(speakMath('p ↔ q', 'en')).toBe('p if and only if q')
    expect(speakMath('p → q', 'en')).toBe('if p then q')
    expect(speakMath('(p ∧ ¬q) → r', 'en')).toBe('if p and not q then r')
    expect(speakMath('¬(p ∧ q) ≡ ?', 'en')).toBe('not (p and q) is equivalent to ?')
    const want: Record<string, string> = { en: 'if p then q', es: 'si p entonces q', ca: 'si p aleshores q', gl: 'se p entón q', eu: 'p bada, orduan q' }
    for (const l of LOCALES) expect(speakMath('p → q', l), l).toBe(want[l])
    expect(mountMath('p → q').find('[aria-label="if p then q"]').exists()).toBe(true)
  })

  it('truth values: one letter per language (T/F, V/F, E/F), read as words', () => {
    const letters: Record<string, string> = { en: 'T', es: 'V', ca: 'V', gl: 'V', eu: 'E' }
    for (const l of LOCALES) {
      applyLocale(l)
      const w = mountMath('p = T, q = F: (p ∧ ¬q) → q', true)
      const truth = w.findAll('[data-testid="m-truth"]')
      expect(truth.map((x) => x.text()), l).toEqual([letters[l], 'F'])
      expect(w.text(), l).not.toMatch(l === 'en' ? /V|E\b/ : /\bT\b/)
    }
    applyLocale('en')
    expect(speakMath('p = T, q = F', 'es')).toMatch(/^p \S.* verdadero, q .* falso$/)
    expect(speakMath('T, F, F, T', 'eu')).toBe('egia, faltsua, faltsua, egia')
    // a truth-table column (a match item) alone
    expect(parseMath('T, F, F, F').filter((t) => t.type === 'truth')).toHaveLength(4)
    // T and F elsewhere stay letters
    expect(parseMath('T = 2π').every((t) => t.type === 'text')).toBe(true)
    expect(parseMath('F = ma').every((t) => t.type === 'text')).toBe(true)
  })
})

describe('layout', () => {
  it('the implication is maths inside a line, not the "→ asked" separator', () => {
    expect(layoutExpression('p → q ≡ ?').lines.map((l) => l.text)).toEqual(['p → q ≡ ?'])
    expect(layoutExpression('(p ∧ q) → r').lines).toHaveLength(1)
    expect(layoutExpression('f(x) = 2x → f(3) = ?').lines.map((l) => l.text)).toEqual(['f(x) = 2x', '→ f(3) = ?'])
  })

  it('evaluate: the values, then the statement on its own line', () => {
    expect(layoutExpression('p = T, q = F: (p ∧ ¬q) → q').lines.map((l) => l.text)).toEqual(['p = T, q = F:', '(p ∧ ¬q) → q'])
  })

  it('two matrices and the asked operation: one per line, aligned on "="', () => {
    const L = layoutExpression('A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → A + B = ?')
    expect(L.stacked).toBe(true)
    expect(L.lines.map((l) => l.text)).toEqual(['A = [[2, −1], [3, 4]]', 'B = [[1, 5], [−2, 3]]', '→ A + B = ?'])
    // the set lists and counts of sets_venn too
    expect(layoutExpression('n(U) = 30, n(A) = 18, n(B) = 12, n(A ∩ B) = 5 → n((A ∪ B)′) = ?').lines).toHaveLength(5)
  })

  it('matrix width: columns at their widest entry, brackets and padding counted', () => {
    expect(textWidth('[[1, 2], [3, 4]]')).toBeGreaterThan(textWidth('1  2'))
    expect(textWidth('[[−12, 3], [4, 5]]')).toBeGreaterThan(textWidth('[[1, 3], [4, 5]]'))
  })

  it('choices: 2 × 2 matrices fit a cell, matrices with 3 columns get a row of their own', () => {
    expect(choicesLayout(['[[1, 2], [3, 4]]', '[[4, 3], [2, 1]]'])).not.toBe('long')
    expect(choicesLayout(['[[3/5, −7/10], [−1/5, 2/5]]', '[[1, 2], [3, 4]]'])).not.toBe('short')
    expect(choicesLayout(['[[2, −1, 0], [3, 4, 1]]', '[[1, 2], [3, 4]]'])).toBe('long')
  })
})
