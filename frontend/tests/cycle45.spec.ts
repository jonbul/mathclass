/**
 * Cycle 45 — everyday word problems: the prompt is a whole story and `expression` is empty. The
 * question card, the lesson example, the printed sheet and the announcer show the story as the
 * question and leave no empty line behind.
 */
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { applyLocale, i18n } from '@/i18n'
import type { Question, WorksheetQuestion as WsQuestion } from '@/api/types'
import { questionAnnouncement } from '@/composables/useAnnouncer'
import { normalizeLesson } from '@/stores/lessons'
import { negativesPossible } from '@/utils/answer'
import QuestionCard from '@/components/QuestionCard.vue'
import LessonContent from '@/components/LessonContent.vue'
import WorksheetQuestion from '@/components/WorksheetQuestion.vue'
import { mockMatchMedia } from './helpers'

const STORY = {
  en: 'There are 24 pupils in a class and 3/4 of them walk to school. How many pupils walk to school?',
  es: 'En una clase hay 24 alumnos y 3/4 de ellos van andando al colegio. ¿Cuántos alumnos van andando?',
  eu: 'Gela batean 24 ikasle daude, eta haien 3/4 oinez joaten dira eskolara. Zenbat ikasle joaten dira oinez?',
  ca: 'En una classe hi ha 24 alumnes i 3/4 d’ells van a peu a l’escola. Quants alumnes hi van a peu?',
  gl: 'Nunha clase hai 24 alumnos e 3/4 deles van a pé ao colexio. Cantos alumnos van a pé?',
}
const WHEEL = {
  en: 'The radius of a wheel is 20 cm. Use 3.14 for π.',
  es: 'El radio de una rueda mide 20 cm. Usa 3,14 como valor de π.',
  eu: 'Gurpil baten erradioak 20 cm ditu. Erabili 3,14 π-ren balio gisa.',
  ca: 'El radi d’una roda fa 20 cm. Fes servir 3,14 com a valor de π.',
  gl: 'O raio dunha roda mide 20 cm. Usa 3,14 como valor de π.',
}
const typed = (over: Partial<Question> = {}) =>
  ({ id: 'q', index: 0, kind: 'numeric', input: 'integer', prompt: STORY, expression: '', choices: null, figure: null, ...over }) as Question
const card = (question: Question) =>
  mount(QuestionCard, {
    props: { question, feedback: null, submitting: false, negatives: false, active: true, skillKey: 'problems_fractions' },
    global: { plugins: [i18n] },
  })
const plain = (s: string) => s.replace(/\s+/g, ' ')

beforeEach(() => {
  setActivePinia(createPinia())
  mockMatchMedia(false)
  applyLocale('es')
})

describe('question card', () => {
  it('shows the story as a paragraph, with no empty expression line', () => {
    const w = card(typed())
    expect(w.find('h1.prompt').classes()).toContain('story')
    expect(plain(w.find('h1.prompt').text())).toContain('¿Cuántos alumnos van andando?')
    expect(w.find('.expression').exists()).toBe(false)
    // the answer box is described by things that exist
    const ids = w.find('input.answer-input').attributes('aria-describedby')!.split(' ')
    for (const id of ids) expect(w.find(`[id="${id}"]`).exists(), id).toBe(true)
  })

  it('writes the decimals of each language as the server sends them', () => {
    expect(plain(card(typed({ prompt: WHEEL, input: 'decimal' })).find('h1').text())).toContain('3,14')
  })

  it('offers calculations as choices', () => {
    const choices = ['24 ÷ 4 × 3', '24 ÷ 3 × 4', '24 − 3/4', '24 ÷ 4']
    const w = card(typed({ kind: 'choice', input: 'choice', choices }))
    expect(w.findAll('.choice')).toHaveLength(4)
    expect(w.find('.expression').exists()).toBe(false)
  })

  it('brings a story that starts above the screen back into view, and only then', async () => {
    const scrollBy = vi.fn()
    vi.stubGlobal('scrollBy', scrollBy)
    const w = card(typed())
    const h1 = w.find('h1').element
    Object.defineProperty(h1, 'offsetHeight', { value: 200 })
    const top = vi.spyOn(h1, 'offsetTop', 'get')
    const focus = () => ((w.vm as unknown as { focus: () => void }).focus(), nextTick())
    top.mockReturnValue(150)
    await focus()
    expect(scrollBy).not.toHaveBeenCalled()
    top.mockReturnValue(-90)
    await focus()
    expect(scrollBy).toHaveBeenCalledWith({ top: -110 })
    vi.unstubAllGlobals()
  })

  it('leaves questions with an expression or a figure as they were', () => {
    const w = card(typed({ prompt: { en: 'Solve', es: 'Resuelve', eu: 'Ebatzi', ca: 'Resol', gl: 'Resolve' }, expression: '7 + 5 = ?' }))
    expect(w.find('h1.prompt').classes()).not.toContain('story')
    expect(w.find('.expression').exists()).toBe(true)
    expect(w.find('input.answer-input').attributes('aria-describedby')).toContain('-expr')
  })

  it('needs no minus key in the new world 7 skill', () => {
    expect(negativesPossible('algebra_1', '', 'problems_equations')).toBe(false)
    expect(negativesPossible('algebra_1', '', 'equations_negatives_fractions')).toBe(true)
  })
})

describe('lesson, worksheet and announcer', () => {
  const T = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
  const lesson = (expression: string, steps: unknown[]) =>
    normalizeLesson({ title: T('t'), intro: T('i'), steps: [T('uno')], example: { prompt: STORY, expression, figure: null, steps, answer: '18' } } as never, 1)
  const mountLesson = (l: ReturnType<typeof lesson>) => mount(LessonContent, { props: { lesson: l }, global: { plugins: [i18n] } })

  it('a lesson example without expression is still shown, with its steps', async () => {
    const w = mountLesson(lesson('', [{ text: T('divide'), expression: '24 ÷ 4 = 6' }, { text: T('multiplica'), expression: '6 × 3 = 18' }]))
    expect(plain(w.find('.lc-ex-prompt.story').text())).toContain('24 alumnos')
    expect(w.find('.lc-ex-expr').exists()).toBe(false)
    await w.find('.lc-next').trigger('click')
    expect(w.findAll('.lc-ex-step')).toHaveLength(1)
  })

  it('a lesson with no example at all still hides the section; one with an expression is unchanged', () => {
    expect(mountLesson(lesson('', [])).find('.lc-example').exists()).toBe(false)
    const w = mountLesson(lesson('7 + 5 = ?', []))
    expect(w.find('.lc-ex-expr').exists()).toBe(true)
    expect(w.find('.lc-ex-prompt.story').exists()).toBe(false)
  })

  it('prints the story and an answer line, without an empty expression', () => {
    const q = {
      number: 1, format: 'write', input: 'integer', prompt: STORY, expression: '', instruction: null, figure: null, choices: null,
      match: null, order: null, number_line: null, matrix: null, answer: { text: '18', letter: null, label: null, letters: null }, working: null,
    } as unknown as WsQuestion
    const w = mount(WorksheetQuestion, { props: { question: q, locale: 'eu' } as never, global: { plugins: [i18n] } })
    expect(plain(w.find('.ws-prompt').text())).toContain('Zenbat ikasle joaten dira oinez?')
    expect(w.find('.ws-expr').exists()).toBe(false)
    expect(w.find('.ws-answer').exists()).toBe(true)
  })

  it('is announced once, whole', () => {
    const t = (k: string) => (k === 'practice.progress' ? 'Pregunta 2 de 10' : k)
    expect(questionAnnouncement(t, 2, 10, { prompt: STORY.es, expression: '', locale: 'es' })).toBe(`Pregunta 2 de 10. ${STORY.es}`)
  })
})
