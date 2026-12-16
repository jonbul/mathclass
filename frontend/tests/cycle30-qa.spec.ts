/**
 * Cycle 32 — QA of world 16: set-valued match items wrap (or stack) instead of overflowing, long
 * set definitions split inside their braces, matrix entries are never clipped and a zero
 * denominator is refused with its own message (both copies of the question markup), the app header
 * has an icon-only log out at 320px, review prose keeps `A ∩ B = …` together, the castle's
 * scenery clears its labels and the edges of the map.
 */
import { readFileSync } from 'node:fs'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { applyLocale, i18n } from '@/i18n'
import type { Locale, Question } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { braceElements, groupUnits, matchLayout, parseMath, splitBraceList } from '@/utils/math'
import { firstZeroDenominator, zeroDenominator } from '@/utils/matrix'
import { CLEAR_UP, DECOR_CLEAR, insidePhoneView, protectedBoxes, sceneLayout, SPRITE_REACH } from '@/utils/scenery'
import MathText from '@/components/MathText.vue'
import MatchInput from '@/components/MatchInput.vue'
import MatrixInput from '@/components/MatrixInput.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import AppHeader from '@/components/AppHeader.vue'
import WorldScenery from '@/components/WorldScenery.vue'
import { mockMatchMedia, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  document.body.innerHTML = ''
})

describe('splitBraceList', () => {
  it('splits after ", ", keeping { with the first and } with the last element', () => {
    expect(splitBraceList('{1, 2, 3, 4, 5, 6}', 2)).toEqual(['{1, 2, 3,', '4, 5, 6}'])
    expect(splitBraceList('{1, 2, 3, 4, 5, 6, 7}', 3)).toEqual(['{1, 2, 3,', '4, 5,', '6, 7}'])
    expect(splitBraceList('U = {1, 2, 3, 4, 5, 6, 7, 8}', 4)).toEqual(['U = {1, 2,', '3, 4,', '5, 6,', '7, 8}'])
    expect(splitBraceList('{10, 11, 12, 100}', 2)).toEqual(['{10, 11,', '12, 100}'])
  })
  it('never cuts a number, a pair or a nested set; short or unlisted texts stay whole', () => {
    expect(splitBraceList('{(1, 2), (3, 4), (5, 6)}', 3)).toEqual(['{(1, 2),', '(3, 4),', '(5, 6)}'])
    expect(splitBraceList('{{1, 2}, {3}}', 2)).toEqual(['{{1, 2},', '{3}}'])
    expect(splitBraceList('{1}', 3)).toEqual(['{1}'])
    expect(splitBraceList('A ∪ B', 3)).toEqual(['A ∪ B'])
    expect(splitBraceList('{1, 2, 3}', 1)).toEqual(['{1, 2, 3}'])
    expect(braceElements('{1, 2, 3, 4, 5}')).toBe(5)
    expect(braceElements('A ∪ B')).toBe(0)
  })
})

describe('MathText: a long set definition splits inside its braces instead of scrolling', () => {
  const U = 'U = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12}, A = {5, 6, 8, 12}, B = {2, 3, 5, 7, 9} → (A ∪ B)′ = ?'
  it('renders every line whole when it fits (jsdom measures nothing)', () => {
    const w = mount(MathText, { props: { text: U, display: true }, global: { plugins: [i18n] } })
    expect(w.findAll('.m-piece')).toHaveLength(0)
    expect(w.text()).toContain('{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12}')
  })
  it('breaks wide lists into pieces under each other, the braces kept with the first and last element', async () => {
    const w = mount(MathText, { props: { text: U, display: true }, global: { plugins: [i18n] } })
    // jsdom has no layout: drive the fit rule by making the box overflow until the pieces are enough
    const box = w.get('.m-expr-box').element as HTMLElement
    let calls = 0
    Object.defineProperty(box, 'clientWidth', { get: () => 100, configurable: true })
    Object.defineProperty(box, 'scrollWidth', { get: () => (w.findAll('.m-piece').length >= 4 ? 100 : 200 + (calls++ % 2)), configurable: true })
    ;(w.vm as unknown as { $forceUpdate: () => void }).$forceUpdate()
    await w.setProps({ text: U + ' ' })
    await new Promise((r) => setTimeout(r, 30))
    const pieces = w.findAll('.m-piece').map((p) => p.text())
    expect(pieces.length).toBeGreaterThanOrEqual(4)
    expect(pieces[0]).toMatch(/^\{1, 2/)
    for (const p of pieces) {
      expect(p).not.toMatch(/^\{$/)
      expect(p).not.toMatch(/^\}/)
    }
    expect(pieces.join(' ').replace(/\s+/g, ' ')).toContain('11, 12}')
  })
})

describe('prose keeps an inline set equation together', () => {
  it('A ∩ B = {2, 3} is one unit (no break before B or after the operator)', () => {
    const groups = groupUnits(parseMath('Remember that A ∩ B = {2, 3} and p ∧ q is false, x ∈ A.'))
    const units = groups.filter((g) => g.unit).map((g) => g.tokens.map((t) => (t.type === 'text' ? t.text : '')).join(''))
    expect(units).toContain('A ∩ B = {2, 3}')
    expect(units.some((u) => u.startsWith('p ∧ q'))).toBe(true)
    expect(units.some((u) => u.startsWith('x ∈ A'))).toBe(true)
    const w = mount(MathText, { props: { text: 'Remember that A ∩ B = {2, 3} and more.' }, global: { plugins: [i18n] } })
    const unit = w.get('.m-unit')
    expect(unit.text()).toBe('A ∩ B = {2, 3}')
  })
})

describe('match items: wide sets and matrices stack one per row, long sets wrap after their commas', () => {
  it('matchLayout', () => {
    expect(matchLayout(['A ∩ B', 'A ∪ B'].concat(['{1}', '{6, 8, 9, 10}', '{1, 2, 4, 5, 6, 8, 9, 10}']))).toBe('stacked')
    expect(matchLayout(['3 + 4', '5 − 2', '7', '3'])).toBe('pairs')
    expect(matchLayout(['[[1, 2, 3], [4, 5, 6], [7, 8, 9]]', '2'])).toBe('stacked')
    expect(matchLayout(['[[−12, 3], [4, −15]]', '2'])).toBe('stacked')
    expect(matchLayout(['[[1, 2], [3, 4]]', '2'])).toBe('pairs')
  })
  it('MatchInput marks the layout and asks MathText to wrap sets', () => {
    const w = mount(MatchInput, {
      props: { data: { left: ['A ∩ B', 'A ∪ B'], right: ['{1}', '{1, 2, 4, 5, 6, 8, 9, 10}'] }, feedback: null, submitting: false },
      global: { plugins: [i18n] },
    })
    expect(w.get('.mt-cols').attributes('data-layout')).toBe('stacked')
    expect(w.get('.mt-cols').classes()).toContain('mt-stacked')
    const wrapped = w.findAll('.mt-right .m-unit-wrap')
    expect(wrapped).toHaveLength(1)
    expect(wrapped[0].text()).toBe('{1, 2, 4, 5, 6, 8, 9, 10}')
    expect(w.findAll('.mt-right .m-unit-long')).toHaveLength(0)
  })
})

describe('matrix input: entries grow with what is typed, a zero denominator is refused', () => {
  it('zeroDenominator / firstZeroDenominator', () => {
    expect(zeroDenominator('1/0')).toBe(true)
    expect(zeroDenominator('-3/00')).toBe(true)
    expect(zeroDenominator('3 / 0.0')).toBe(true)
    expect(zeroDenominator('1/10')).toBe(false)
    expect(zeroDenominator('0/5')).toBe(false)
    expect(zeroDenominator('7')).toBe(false)
    expect(firstZeroDenominator([['1', '2'], ['3', '4/0']])).toEqual([1, 1])
    expect(firstZeroDenominator([['1', '2']])).toBeNull()
  })
  it('the box width and font follow the longest entry of each column (CSS custom properties)', async () => {
    const w = mount(MatrixInput, { props: { shape: { rows: 2, cols: 2 }, feedback: null, submitting: false, locale: 'en' }, global: { plugins: [i18n] } })
    const grid = w.get('.mx-grid').element as HTMLElement
    expect(grid.style.getPropertyValue('--rc')).toBe('6')
    const cells = w.findAll('input.mx-cell')
    await cells[0].setValue('-31/52')
    expect((cells[0].element as HTMLElement).style.getPropertyValue('--n')).toBe('6')
    expect(grid.style.getPropertyValue('--rc')).toBe('9')
    await cells[3].setValue('-7/32')
    expect((cells[3].element as HTMLElement).style.getPropertyValue('--n')).toBe('5')
    expect(grid.style.getPropertyValue('--rc')).toBe('11')
    expect(grid.style.getPropertyValue('--cols')).toBe('2')
  })
  const fill = async (cells: ReturnType<ReturnType<typeof mount>['findAll']>, vals: string[]) => {
    for (const [i, v] of vals.entries()) await cells[i].setValue(v)
  }
  it('MatrixInput: 1/0 is not sent, the message names the cell', async () => {
    const w = mount(MatrixInput, { props: { shape: { rows: 2, cols: 2 }, feedback: null, submitting: false, locale: 'en' }, global: { plugins: [i18n] }, attachTo: document.body })
    await fill(w.findAll('input.mx-cell'), ['3', '1/0', '2', '4'])
    await w.get('[data-testid="matrix-input"]').trigger('submit')
    expect(w.emitted('submit')).toBeUndefined()
    expect(w.get('.hint').text()).toBe("Row 1, column 2 divides by zero: the bottom of a fraction can't be 0")
    expect(document.activeElement).toBe(w.findAll('input.mx-cell')[1].element)
    await w.findAll('input.mx-cell')[1].setValue('1/2')
    await w.get('[data-testid="matrix-input"]').trigger('submit')
    expect(w.emitted('submit')![0]).toEqual(['[[3, 1/2], [2, 4]]'])
    w.unmount()
  })
  it('QuestionCard (exam, daily, duel) refuses it too', async () => {
    const q: Question = {
      id: 'q', index: 0, kind: 'numeric', input: 'matrix', prompt: L('Work out the matrix.'),
      expression: 'A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → A + B = ?', choices: null, figure: null, matrix: { rows: 2, cols: 2 },
    }
    const w = mount(QuestionCard, { props: { question: q, feedback: null, submitting: false, negatives: true, active: true }, global: { plugins: [i18n] }, attachTo: document.body })
    await fill(w.findAll('input.mx-cell'), ['3', '4', '1', '5/0'])
    await w.get('[data-testid="matrix-input"]').trigger('submit')
    expect(w.emitted('submit')).toBeUndefined()
    expect(w.get('.hint').text()).toContain('Row 2, column 2 divides by zero')
    w.unmount()
  })
  it('the message exists in the five languages (Catalan with ’)', () => {
    const t = (l: Locale) => String(i18n.global.t('matrixInput.zeroDenominator', { r: 1, c: 2 }, { locale: l }))
    const msgs = (['en', 'es', 'eu', 'ca', 'gl'] as const).map(t)
    for (const m of msgs) {
      expect(m).not.toContain('matrixInput.')
      expect(m).toMatch(/1/)
    }
    expect(new Set(msgs).size).toBe(5)
    expect(msgs.join('')).not.toContain("'' ")
  })
})

describe('app header at 320px', () => {
  it('log out keeps its name and has an icon for the narrow header', async () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    useAuthStore().setUser(user() as never)
    const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/:p(.*)*', component: { template: '<div/>' } }] })
    const w = mount(AppHeader, { global: { plugins: [pinia, router, i18n] } })
    const btn = w.get('[data-testid="logout"]')
    expect(btn.text()).toBe('Log out')
    expect(btn.find('svg.hdr-icon').exists()).toBe(true)
    expect(btn.find('svg').attributes('aria-hidden')).toBe('true')
    expect(btn.classes()).toContain('hdr-logout')
  })
})

describe('castle scenery', () => {
  it('the bracket arch clears labels and buttons by its real height (it rises 37 above its centre)', () => {
    expect(CLEAR_UP.bracketarch).toBeGreaterThan(37)
    for (const count of [3, 4, 5, 6, 8]) {
      const boxes = protectedBoxes(count)
      for (const d of sceneLayout('castle', count).decor.filter((x) => x.kind === 'bracketarch')) {
        for (const b of boxes) {
          const hit = d.x + DECOR_CLEAR > b[0] && d.x - DECOR_CLEAR < b[2] && d.y + DECOR_CLEAR > b[1] && d.y - CLEAR_UP.bracketarch < b[3]
          expect(hit, `${count} bracketarch @${d.x},${d.y}`).toBe(false)
        }
      }
    }
  })
  it('a sprite not wholly inside the narrowest phone map is flagged wide and hidden on the 410–506px desktop cards and on tablets', () => {
    for (const count of [4, 5, 6, 8]) {
      const decor = sceneLayout('castle', count).decor
      for (const d of decor) expect(d.wide, `${d.kind} @${d.x}`).toBe(!insidePhoneView(d.x, SPRITE_REACH))
      expect(decor.some((d) => d.wide)).toBe(true)
      expect(decor.filter((d) => !d.wide).length).toBeGreaterThanOrEqual(count)
    }
    const w = mount(WorldScenery, { props: { scene: 'castle', count: 5 }, global: { plugins: [i18n] } })
    const hidden = w.findAll('g.decor-wide').length
    expect(hidden).toBe(sceneLayout('castle', 5).decor.filter((d) => d.wide).length)
  })
  it('every sprite left visible on a desktop card (410–506px) lies wholly inside it', () => {
    for (const count of [4, 5, 6, 8]) {
      for (const d of sceneLayout('castle', count).decor.filter((x) => !x.wide)) {
        for (let w = 410; w <= 506; w += 2) {
          const half = (w - 6) / 2
          expect(d.x - SPRITE_REACH).toBeGreaterThanOrEqual(300 - half)
          expect(d.x + SPRITE_REACH).toBeLessThanOrEqual(300 + half)
        }
      }
    }
  })
})

describe('review prose: a unit wider than the line may break, never clipped or scrolled', () => {
  const text = 'Element by element: A ∪ B = {1, 3, 4, 5, 7, 9, 10}; B ∖ A = {1, 3, 7}'
  it('the long set equation is a wrapping unit, the short one stays one unbreakable run', () => {
    const w = mount(MathText, { props: { text }, global: { plugins: [i18n] } })
    const wrap = w.findAll('.m-unit-wrap')
    expect(wrap.map((u) => u.text())).toEqual(['A ∪ B = {1, 3, 4, 5, 7, 9, 10};'])
    expect(w.findAll('.m-unit-long')).toHaveLength(0)
    expect(w.findAll('.m-unit').map((u) => u.text())).toContain('B ∖ A = {1, 3, 7}')
    expect(w.text()).toContain('{1, 3, 4, 5, 7, 9, 10}')
  })
  it('the wrapping unit breaks only at spaces (CSS), and stays nowrap inside a displayed expression', () => {
    const css = readFileSync('src/components/MathText.vue', 'utf8')
    expect(css).toMatch(/\.m-unit-wrap \{\s*white-space: normal;/)
    expect(css).toMatch(/\.m-expr \.m-unit-wrap \{\s*white-space: nowrap;/)
  })
})

describe('profile at 320px: nothing can push the page wider', () => {
  it('the cards, the hero and the tiles use minmax(0, …) tracks and long words wrap (CSS)', () => {
    const css = readFileSync('src/views/ProfileView.vue', 'utf8')
    expect(css).toMatch(/\.profile \{[^}]*grid-template-columns: minmax\(0, 1fr\);/)
    expect(css).toMatch(/\.hero \{[^}]*grid-template-columns: auto minmax\(0, 1fr\) auto;/)
    expect(css).toMatch(/\.tiles \{[^}]*repeat\(2, minmax\(0, 1fr\)\)/)
    expect(css).toMatch(/\.who h1 \{[^}]*overflow-wrap: anywhere;/)
    expect(css).toMatch(/\.tile-label \{[^}]*overflow-wrap: anywhere;/)
  })
})
