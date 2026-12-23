/**
 * Cycle 42 — the shared parts of the question screens: useTimedPlay (exam, daily, duel),
 * useLeaveGuard, the review list, the feedback panel, and what QuestionCard does only in practice.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { defineComponent, h, ref } from 'vue'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { applyLocale, i18n } from '@/i18n'
import { ApiError } from '@/api/client'
import type { AnswerResult, Question, ReviewQuestion } from '@/api/types'
import { useLeaveGuard } from '@/composables/useLeaveGuard'
import { useTimedPlay } from '@/composables/useTimedPlay'
import { resumedAnswers } from '@/utils/answerFlow'
import { answeredQuestion, missedOf, mistakesOf } from '@/utils/review'
import QuestionCard from '@/components/QuestionCard.vue'
import ReviewItems from '@/components/play/ReviewItems.vue'
import ReviewSection from '@/components/play/ReviewSection.vue'
import TimedFeedback from '@/components/play/TimedFeedback.vue'
import { mockMatchMedia } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const q = (i: number, over: Partial<Question> = {}): Question => ({ id: `q${i}`, index: i, kind: 'numeric', prompt: L(`Question ${i}`), expression: `${i} + 1 = ?`, choices: null, ...over })
const result = (correct: boolean, over: Partial<AnswerResult> = {}): AnswerResult => ({ correct, correct_answer: null, explanation: null, answered: 1, correct_count: 1, ...over })
const mounted: VueWrapper[] = []
const show = (c: unknown, props: Record<string, unknown> = {}, slots = {}) => {
  const w = (mount as (c: unknown, o: unknown) => VueWrapper)(c, { props, slots, global: { plugins: [i18n], stubs: { RouterLink: true } }, attachTo: document.body })
  mounted.push(w)
  return w
}

beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  vi.stubGlobal('scrollTo', vi.fn())
})
afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount())
  vi.unstubAllGlobals()
})

describe('useTimedPlay', () => {
  function play(send: (q: Question, a: string) => Promise<AnswerResult>, over: { review?: ReviewQuestion[]; done?: (boolean | null)[] } = {}) {
    const questions = [q(0), q(1), q(2)]
    const finish = vi.fn()
    const answered = vi.fn()
    let p!: ReturnType<typeof useTimedPlay<Question>>
    show(
      defineComponent({
        setup() {
          p = useTimedPlay<Question>({
            questions: () => questions,
            total: ref(3),
            send,
            review: async () => ({ questions: over.review ?? [] }),
            overCodes: ['exam_expired'],
            finish,
            answered,
          })
          return () => h('div')
        },
      }),
    )
    const open = p.placeAt(over.done ?? [])
    return { p, finish, answered, open }
  }
  const rq = (i: number, correct: boolean | null): ReviewQuestion => ({ id: `q${i}`, index: i, expression: '', your_answer: correct === null ? null : '1', correct_answer: '2', correct, explanation: null })

  it('goes to the next unanswered question, wraps to skipped ones and finishes after the last', async () => {
    const { p, finish } = play(async () => result(true), { done: [null, true, null] })
    expect(p.idx.value).toBe(0)
    await p.submit(' 1 ')
    expect(p.isLast.value).toBe(false)
    p.next()
    expect(p.idx.value).toBe(2) // 1 was answered before
    expect(p.feedback.value).toBeNull()
    await p.submit('3')
    expect(p.isLast.value).toBe(true)
    p.next()
    expect(finish).toHaveBeenCalledTimes(1)
    expect(p.outcomes.value).toEqual([true, true, true])
  })
  it('says when everything is answered already', () => {
    expect(play(async () => result(true), { done: [true, false, true] }).open).toBe(false)
  })
  it('sends the trimmed answer once, and reports it for the review', async () => {
    const send = vi.fn(async () => result(false))
    const { p, answered } = play(send)
    await Promise.all([p.submit(' 5 '), p.submit('6')])
    expect(send).toHaveBeenCalledTimes(1)
    expect(answered).toHaveBeenCalledWith(expect.objectContaining({ id: 'q0' }), '5', expect.objectContaining({ correct: false }))
    expect(p.outcomes.value).toEqual([false, null, null])
  })
  it('a lost reply is rebuilt from the review, without the correct answer', async () => {
    const { p } = play(async () => Promise.reject(new ApiError('network', 0)), { review: [rq(0, false)] })
    await p.submit('1')
    expect(p.feedback.value).toMatchObject({ correct: false, correct_answer: null })
    expect(p.actionError.value).toBeNull()
  })
  it('"time is over" finishes; another error is shown and the question stays', async () => {
    const a = play(async () => Promise.reject(new ApiError('exam_expired', 409)))
    await a.p.submit('1')
    expect(a.finish).toHaveBeenCalled()
    const b = play(async () => Promise.reject(new ApiError('internal', 500)))
    await b.p.submit('1')
    expect(b.finish).not.toHaveBeenCalled()
    expect(b.p.actionError.value).toBeInstanceOf(ApiError)
    expect(b.p.submitting.value).toBe(false)
  })
})

describe('review helpers', () => {
  const rows = [{ id: 'a', your_answer: '1', correct_answer: '1', correct: true }, { id: 'b', your_answer: '2', correct_answer: '3', correct: false }, { id: 'c', your_answer: null, correct_answer: null, correct: null }]
  it('resumedAnswers: outcomes in question order, only answered ones kept, no help', () => {
    const r = resumedAnswers([{ id: 'c' }, { id: 'b' }, { id: 'x' }, { id: 'a' }], rows.map((x) => ({ ...x, explanation: L('why') })))
    expect(r.outcomes).toEqual([null, false, null, true])
    expect(r.answers.map((x) => [x.id, x.explanation, x.diagnosis])).toEqual([['b', null, null], ['a', null, null]])
  })
  it('missedOf counts unanswered questions as wrong; mistakesOf (practice) does not', () => {
    const qs = rows.map((r, index) => ({ ...r, index, expression: '', explanation: null }))
    expect(missedOf(qs).map((x) => x.id)).toEqual(['b', 'c'])
    expect(mistakesOf(qs).map((x) => x.id)).toEqual(['b'])
  })
  it('answeredQuestion keeps the question, the answer and the help it is given', () => {
    const r = answeredQuestion(q(2, { figure: null }), '9', result(false, { correct_answer: '3' }), { explanation: L('e'), diagnosis: null })
    expect(r).toMatchObject({ id: 'q2', index: 2, your_answer: '9', correct_answer: '3', correct: false, explanation: L('e'), diagnosis: null, choices: null })
  })
})

describe('useLeaveGuard', () => {
  async function app(sameScreen: boolean) {
    const busy = ref(true)
    let g!: ReturnType<typeof useLeaveGuard>
    const Play = defineComponent({
      setup() {
        g = useLeaveGuard({ ask: () => busy.value, home: () => '/home', sameScreen })
        return () => h('p', 'play')
      },
    })
    const Page = { render: () => h('p', 'page') }
    const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/play/:id', component: Play }, { path: '/home', component: Page }, { path: '/other', component: Page }] })
    await router.push('/play/1')
    const w = mount({ render: () => h(RouterView) }, { global: { plugins: [router, i18n] } })
    mounted.push(w)
    await flushPromises()
    return { router, busy, g: () => g, at: () => router.currentRoute.value.fullPath }
  }
  it('holds the navigation, Stay keeps the player, Leave goes where they were heading', async () => {
    const a = await app(false)
    await a.router.push('/other?x=1')
    expect(a.at()).toBe('/play/1')
    expect(a.g().quitOpen.value).toBe(true)
    a.g().cancelQuit()
    expect(a.g().quitOpen.value).toBe(false)
    await a.router.push('/other?x=1')
    a.g().confirmQuit()
    await flushPromises()
    expect(a.at()).toBe('/other?x=1')
  })
  it('after Stay, Leave without a destination goes home', async () => {
    const a = await app(false)
    await a.router.push('/other')
    a.g().cancelQuit()
    a.g().confirmQuit()
    await flushPromises()
    expect(a.at()).toBe('/home')
  })
  it('asks on the same screen only when told to, and never when there is nothing to lose', async () => {
    const plain = await app(false)
    await plain.router.push('/play/2')
    expect(plain.at()).toBe('/play/2')
    const strict = await app(true)
    await strict.router.push('/play/1?tab=2') // same page
    expect(strict.at()).toBe('/play/1?tab=2')
    await strict.router.push('/play/2')
    expect(strict.at()).toBe('/play/1?tab=2')
    strict.busy.value = false
    await strict.router.push('/other')
    expect(strict.at()).toBe('/other')
  })
})

describe('what stays different between the screens', () => {
  const wrong: ReviewQuestion = { id: 'w', index: 0, prompt: L('P'), expression: '1 + 1', your_answer: '3', correct_answer: '2', correct: false, explanation: L('Because'), diagnosis: { code: 'c', message: L('You added one more') } }
  const right: ReviewQuestion = { ...wrong, id: 'r', your_answer: '2', correct: true, diagnosis: null }

  it('the review after a session: mistakes with the answer, "Why?" and the explanation, no marks', () => {
    const w = show(ReviewItems, { items: [wrong, { ...wrong, id: 'n', your_answer: null }] })
    expect(w.findAll('.review-item')).toHaveLength(2)
    expect(w.find('.ri-mark').exists()).toBe(false)
    expect(w.find('.why-icon').exists()).toBe(true)
    expect(w.find('dd.struck').exists()).toBe(true)
    expect(w.findAll('.ri-yours')[1].text()).toContain('No answer')
  })
  it('the offline review: every question marked right or wrong; a right one shows no correction', () => {
    const w = show(ReviewItems, { items: [wrong, right], graded: true })
    const items = w.findAll('[data-testid="offline-review-item"]')
    expect(items.map((i) => i.classes().includes('ok'))).toEqual([false, true])
    expect(items.map((i) => i.find('.ri-correct').exists())).toEqual([true, false])
    expect(items[1].find('.struck').exists()).toBe(false)
    expect(w.find('.why-icon').exists()).toBe(false)
  })
  it('ReviewSection: loading, then what the screen says when there are no mistakes', () => {
    expect(show(ReviewSection, { items: [], loading: true }).find('.loading').exists()).toBe(true)
    expect(show(ReviewSection, { items: [], loading: false }, { empty: '<p class="none">All right</p>' }).find('.none').exists()).toBe(true)
  })
  it('exam-style feedback: right or wrong and Next, never the correct answer', async () => {
    const w = show(TimedFeedback, { feedback: result(false, { correct_answer: '42', explanation: L('Because') }), hint: 'Keep going', finishing: false, last: true, finishLabel: 'Finish' })
    expect(w.text()).not.toMatch(/42|Because/)
    expect(w.text()).toContain('Keep going')
    expect(w.get('button').text()).toBe('Finish')
    await w.get('button').trigger('click')
    expect(w.emitted('next')).toHaveLength(1)
    await w.setProps({ feedback: result(true) })
    expect(w.text()).not.toContain('Keep going')
  })

  const choice = q(0, { kind: 'choice', choices: ['1', '2', '3'] })
  const card = (practice: boolean) => show(QuestionCard, { question: choice, feedback: null, submitting: false, negatives: false, active: true, practice })
  it.each([
    [true, ['wrong', 'right', 'dim']],
    [false, ['wrong', 'dim', 'dim']],
  ])('choices after a wrong answer (practice: %s)', async (practice, states) => {
    const w = card(practice)
    await w.findAll('.choice')[0].trigger('click')
    expect(w.emitted('submit')).toEqual([['1']])
    await w.setProps({ feedback: result(false, { correct_answer: '2' }) })
    expect(w.findAll('.choice').map((c) => ['right', 'wrong', 'dim'].find((s) => c.classes().includes(s)))).toEqual(states)
  })
  it.each([[true, false], [false, true]])('focus (practice: %s) → preventScroll %s', async (practice, preventScroll) => {
    const w = card(practice)
    const spy = vi.spyOn(w.get('.prompt').element as HTMLElement, 'focus')
    ;(w.vm as unknown as { focus: () => void }).focus()
    await flushPromises()
    expect(spy).toHaveBeenCalledWith({ preventScroll })
  })
  it('Check with an empty box is told to the screen (practice shakes the card), nothing is sent', async () => {
    const w = show(QuestionCard, { question: q(0), feedback: null, submitting: false, negatives: false, active: true, practice: true })
    await w.get('form').trigger('submit')
    expect(w.emitted('empty')).toHaveLength(1)
    expect(w.emitted('submit')).toBeUndefined()
    expect(w.find('.hint.warn').exists()).toBe(true)
  })
})
