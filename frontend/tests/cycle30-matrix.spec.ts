/**
 * Cycle 30 — the matrix answer (docs/API.md "Matrix answers", `input: "matrix"`): a grid of
 * rows × cols labelled boxes between brackets, arrow keys between boxes, minus and fractions, an
 * empty or broken box is pointed out (never sent), the canonical string `[[1, -2], [3/5, 4]]` is
 * sent — in both copies of the question markup (QuestionCard for exam/daily/duel, PracticeView).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import type { Question } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { clearAnnouncement } from '@/composables/useAnnouncer'
import { reducedMotion } from '@/utils/motion'
import { cellValid, firstInvalidCell, initialCells, matrixAnswer, matrixShape, moveInGrid, parseMatrix, sanitizeCell } from '@/utils/matrix'
import MatrixInput from '@/components/MatrixInput.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import PracticeView from '@/views/PracticeView.vue'
import { mockMatchMedia, routeFetch, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const MQ: Question = {
  id: 'q', index: 0, kind: 'numeric', input: 'matrix', prompt: L('Work out the matrix.'),
  expression: 'A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → A + B = ?', choices: null, figure: null, matrix: { rows: 2, cols: 2 },
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  clearAnnouncement()
  mockMatchMedia(false)
  reducedMotion.value = false
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

describe('utils/matrix', () => {
  it('canonical answer string: rows in brackets, ", " between cells, ASCII minus, decimal point', () => {
    expect(matrixAnswer([['1', '−2'], ['3/5', '4']])).toBe('[[1, -2], [3/5, 4]]')
    expect(matrixAnswer([['1', '2', '3'], ['4', '5', '6']])).toBe('[[1, 2, 3], [4, 5, 6]]')
    expect(matrixAnswer([['0,5', '1']])).toBe('[[0.5, 1]]')
    expect(sanitizeCell(' −3 / 4x')).toBe('-3/4')
    expect(['1', '-2', '3/5', '-7/10', '0.5', '0,5'].every(cellValid)).toBe(true)
    expect(['', '-', '3/', '/4', '1-2', 'a'].some(cellValid)).toBe(false)
  })

  it('shape from the question, parse a matrix string, resume a given answer', () => {
    expect(matrixShape(MQ)).toEqual({ rows: 2, cols: 2 })
    expect(matrixShape({ ...MQ, input: 'integer' })).toBeNull()
    expect(matrixShape({ ...MQ, matrix: { rows: 0, cols: 2 } })).toBeNull()
    expect(parseMatrix('[[3/5, -7/10], [-1/5, 2/5]]')).toEqual([['3/5', '-7/10'], ['-1/5', '2/5']])
    expect(parseMatrix('[[1, 2], [3]]')).toBeNull()
    expect(parseMatrix('12')).toBeNull()
    expect(initialCells({ rows: 2, cols: 2 }, '[[1, -2], [3, 4]]')).toEqual([['1', '-2'], ['3', '4']])
    expect(initialCells({ rows: 2, cols: 3 }, '[[1, -2], [3, 4]]')).toEqual([['', '', ''], ['', '', '']])
    expect(firstInvalidCell([['1', ''], ['3', '4']])).toEqual([0, 1])
    expect(firstInvalidCell([['1', '2'], ['3', '4']])).toBeNull()
    expect(moveInGrid('ArrowDown', 0, 1, 2, 3)).toEqual([1, 1])
    expect(moveInGrid('ArrowRight', 1, 2, 2, 3)).toEqual([1, 2])
    expect(moveInGrid('Home', 1, 2, 2, 3)).toEqual([1, 0])
    expect(moveInGrid('a', 0, 0, 2, 2)).toBeNull()
  })
})

describe('MatrixInput', () => {
  const mk = (props: Record<string, unknown> = {}) =>
    mount(MatrixInput, { props: { shape: { rows: 2, cols: 3 }, feedback: null, submitting: false, locale: 'en', ...props }, global: { plugins: [i18n] }, attachTo: document.body })

  it('a labelled grid of rows × cols boxes in a named group', () => {
    const w = mk()
    const cells = w.findAll('input.mx-cell')
    expect(cells).toHaveLength(6)
    expect(cells[4].attributes('aria-label')).toBe('Row 2, column 2')
    expect(cells[4].attributes('id')).toBe('answer-r2c2')
    expect(w.get('[role="group"]').attributes('aria-label')).toBe('Answer: a 2 by 3 matrix')
    expect(w.get('.mx-grid').classes()).toContain('mx-c3')
    // sizes come from CSS custom properties only (cycle 32: the boxes grow with what is typed)
    expect(w.html()).not.toMatch(/style="[^"]*(?:[^-]width|font-size):/)
    w.unmount()
  })

  it('typing keeps digits, minus and /; arrow keys move between boxes; Enter sends the canonical string', async () => {
    const w = mk({ shape: { rows: 2, cols: 2 } })
    const cells = w.findAll('input.mx-cell')
    await cells[0].setValue('1')
    await cells[1].setValue('−2x')
    expect((cells[1].element as HTMLInputElement).value).toBe('-2')
    ;(cells[1].element as HTMLInputElement).focus()
    await cells[1].trigger('keydown', { key: 'ArrowDown' })
    expect(document.activeElement).toBe(cells[3].element)
    await cells[3].trigger('keydown', { key: 'ArrowLeft' })
    expect(document.activeElement).toBe(cells[2].element)
    await cells[2].setValue('3/5')
    await cells[3].setValue('4')
    await cells[3].trigger('keydown', { key: 'Enter' })
    expect(w.emitted('submit')![0]).toEqual(['[[1, -2], [3/5, 4]]'])
    w.unmount()
  })

  it('an empty or broken box is pointed out and focused, nothing is sent', async () => {
    const w = mk({ shape: { rows: 2, cols: 2 } })
    const cells = w.findAll('input.mx-cell')
    await cells[0].setValue('1')
    await cells[1].setValue('2')
    await cells[2].setValue('3/')
    await w.get('form').trigger('submit')
    expect(w.emitted('submit')).toBeUndefined()
    expect(w.get('.hint').text()).toBe('Row 2, column 1 is not a number')
    expect(document.activeElement).toBe(cells[2].element)
    await cells[2].setValue('3')
    await w.get('form').trigger('submit')
    expect(w.get('.hint').text()).toBe('Fill in row 2, column 2 first')
    w.unmount()
  })

  it('touch screens: a keypad with minus and / types into the focused box', async () => {
    mockMatchMedia(true)
    const w = mk({ shape: { rows: 1, cols: 2 } })
    expect(w.find('.keypad').exists()).toBe(true)
    const cells = w.findAll('input.mx-cell')
    expect(cells[0].attributes('inputmode')).toBe('none')
    await cells[1].trigger('focus')
    for (const k of ['-', '3', '/', '4']) await w.get(`.key[data-key="${k}"]`).trigger('click')
    expect((cells[1].element as HTMLInputElement).value).toBe('-3/4')
    w.unmount()
  })

  it('after the answer the boxes are read-only, marked, and the Check button is gone', () => {
    const w = mk({ shape: { rows: 2, cols: 2 }, feedback: { correct: false }, given: '[[1, 2], [3, 4]]' })
    const cells = w.findAll('input.mx-cell')
    expect(cells.every((c) => c.attributes('readonly') !== undefined)).toBe(true)
    expect(cells[3].classes()).toContain('bad')
    expect((cells[3].element as HTMLInputElement).value).toBe('4')
    expect(w.find('button[type="submit"]').exists()).toBe(false)
  })
})

describe('QuestionCard (exam, daily, duel) with a matrix question', () => {
  it('shows the grid instead of the answer box and sends the matrix; global keys never type into it', async () => {
    const w = mount(QuestionCard, {
      props: { question: MQ, feedback: null, submitting: false, negatives: true, active: true },
      global: { plugins: [i18n] },
      attachTo: document.body,
    })
    expect(w.find('input.answer-input').exists()).toBe(false)
    expect(w.findAll('[data-testid="m-matrix"]')).toHaveLength(2)
    window.dispatchEvent(new KeyboardEvent('keydown', { key: '5' }))
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' }))
    expect(w.emitted('submit')).toBeUndefined()
    const cells = w.findAll('input.mx-cell')
    expect(cells[0].attributes('id')).toBe('q-answer-r1c1')
    for (const [i, v] of ['3', '4', '1', '7'].entries()) await cells[i].setValue(v)
    await w.get('[data-testid="matrix-input"]').trigger('submit')
    expect(w.emitted('submit')![0]).toEqual(['[[3, 4], [1, 7]]'])
    w.unmount()
  })
})

describe('practice session with a matrix question', () => {
  it('sends the canonical string and shows the correct matrix as a grid', async () => {
    const calls = routeFetch([
      { path: '/curriculum', body: { worlds: [{ id: 16, key: 'logic_matrices', order: 16, title: L('W'), description: L(''), unlocked: true,
        skills: [{ id: 81, key: 'matrix_operations', order: 1, title: L('S'), description: L(''), unlocked: true, stars: 0, best_score: 0, lesson_seen: true }] }] } },
      { method: 'POST', path: '/skills/81/sessions', body: { session_id: 's1', skill_id: 81, total: 1, questions: [{ ...MQ, id: 'q0' }] } },
      { method: 'POST', path: '/sessions/s1/answer', body: { correct: false, correct_answer: '[[3, 4], [1, 7]]', explanation: null, diagnosis: null, answered: 1, correct_count: 0 } },
    ])
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/learn', component: { template: '<div />' } },
        { path: '/lesson/:skillId', name: 'lesson', component: { template: '<div />' } },
        { path: '/practice/:skillId(\\d+)', name: 'practice', component: PracticeView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
      ],
    })
    router.push('/practice/81')
    await router.isReady()
    useAuthStore().setUser(user() as never)
    const App = defineComponent({ template: '<RouterView />' })
    const w = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
    await flushPromises()
    expect(w.find('input#answer').exists()).toBe(false)
    const cells = w.findAll('input.mx-cell')
    expect(cells).toHaveLength(4)
    expect(document.activeElement).toBe(cells[0].element)
    for (const [i, v] of ['3', '4', '−1', '7'].entries()) await cells[i].setValue(v)
    await w.get('[data-testid="matrix-input"]').trigger('submit')
    await flushPromises()
    expect(calls.filter((c) => c.path === '/sessions/s1/answer').at(-1)!.body).toEqual({ question_id: 'q0', question_index: 0, answer: '[[3, 4], [-1, 7]]' })
    expect(w.find('.feedback [data-testid="m-matrix"]').exists()).toBe(true)
    expect(w.findAll('input.mx-cell').every((c) => c.attributes('readonly') !== undefined)).toBe(true)
    w.unmount()
  })
})
