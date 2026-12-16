/**
 * Cycle 31 item 1 — an answered question never leaves the player stuck (production: a time_clock
 * match question stayed on screen after a 200 and Check then failed with the generic 400):
 * the question index is sent with every answer, a 409 question_mismatch shows the server's current
 * question, a lost reply is recovered from the review, an error while announcing the result never
 * hides the feedback, and a hanging request is cut.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import * as announcer from '@/composables/useAnnouncer'
import { ApiError, api } from '@/api/client'
import { mismatchOf, recoverAnswer, resyncOutcomes } from '@/utils/answerFlow'
import PracticeView from '@/views/PracticeView.vue'
import { mockMatchMedia, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const TIME_MATCH = {
  left: ['12:55 + 10 min', '8:05 + 30 min', '4:55 + 35 min'],
  right: ['1:05', '5:30', '8:35'],
}
const questions = [
  { id: 'q0', index: 0, kind: 'numeric', input: 'integer', prompt: L('Add'), expression: '1 + 1 = ?', choices: null },
  { id: 'q1', index: 1, kind: 'match', input: 'match', prompt: L('Match'), expression: '', choices: null, match: TIME_MATCH },
  { id: 'q2', index: 2, kind: 'numeric', input: 'time', prompt: L('Time'), expression: '8:05 + 30 min', choices: null,
    figure: { type: 'clock', hour: 8, minute: 5 } },
  { id: 'q3', index: 3, kind: 'numeric', input: 'integer', prompt: L('Last'), expression: '2 + 2 = ?', choices: null },
]
const ok = (over: Record<string, unknown> = {}) => ({ correct: true, correct_answer: '2', explanation: null, diagnosis: null, answered: 1, correct_count: 1, ...over })

type Reply = { status?: number; body?: unknown } | 'network' | 'hang'
let answerBodies: Record<string, unknown>[] = []
let calls: string[] = []

function stub(opts: { answer: (n: number, body: Record<string, unknown>) => Reply; review?: unknown }) {
  answerBodies = []
  calls = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init: RequestInit = {}) => {
      const method = (init.method ?? 'GET').toUpperCase()
      const path = url.replace(/^\/api/, '')
      calls.push(`${method} ${path}`)
      const json = (b: unknown, status = 200) => new Response(JSON.stringify(b), { status })
      if (path === '/curriculum')
        return json({ worlds: [{ id: 1, key: 'time', order: 1, title: L('W'), description: L(''), unlocked: true,
          skills: [{ id: 7, key: 'time_clock', order: 1, title: L('S'), description: L(''), unlocked: true, stars: 0, best_score: 0, lesson_seen: true }] }] })
      if (path === '/skills/7/sessions') return json({ session_id: 's1', skill_id: 7, total: 4, questions })
      if (path === '/sessions/s1/answer') {
        const body = JSON.parse(String(init.body))
        answerBodies.push(body)
        const r = opts.answer(answerBodies.length, body)
        if (r === 'network') throw new TypeError('Failed to fetch')
        if (r === 'hang')
          return new Promise<Response>((_res, rej) => init.signal?.addEventListener('abort', () => rej(new DOMException('aborted', 'AbortError'))))
        return json(r.body, r.status)
      }
      if (path === '/sessions/s1/review') return opts.review ? json(opts.review) : json({ error: 'not_found', message: 'x' }, 404)
      if (path === '/sessions/s1/finish')
        return json({ correct_count: 4, total: 4, stars: 3, xp_gained: 10, total_xp: 10, level: 1, level_up: false, streak_days: 1, unlocked_skill_ids: [], new_badges: [], duration_ms: 1, new_record: false })
      return json({ error: 'not_found', message: 'x' }, 404)
    }),
  )
}

async function mountPractice() {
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
  router.push('/practice/7')
  await router.isReady()
  useAuthStore().setUser(user() as never)
  const w = mount(defineComponent({ template: '<RouterView />' }), { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return w
}
type W = Awaited<ReturnType<typeof mountPractice>>

async function typeAnswer(w: W, v: string) {
  await w.get('input#answer').setValue(v)
  await w.get('form.answer-form').trigger('submit')
  await flushPromises()
}
async function pairAll(w: W, pairs: number[][]) {
  for (const [l, r] of pairs) {
    await w.get(`[data-left="${l}"]`).trigger('click')
    await w.get(`[data-right="${r}"]`).trigger('click')
  }
}
const btn = (w: W, label: string) => w.findAll('button').find((b) => b.text() === label)
async function toMatch(w: W) {
  await typeAnswer(w, '2')
  await btn(w, 'Next')!.trigger('click')
  await flushPromises()
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(true)
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  vi.useRealTimers()
  document.body.innerHTML = ''
})

describe('time_clock match question, then the next question (production case)', () => {
  it('shows the feedback after the 200, moves on, and sends the question index each time', async () => {
    stub({ answer: (n) => ({ body: n === 2 ? ok({ correct_answer: '0,2,1', answered: 2 }) : ok() }) })
    const w = await mountPractice()
    await toMatch(w)
    await pairAll(w, [[0, 0], [1, 2], [2, 1]])
    await w.get('[data-testid="ia-check"]').trigger('click')
    await flushPromises()
    // feedback and Next are there; the match cannot be checked again
    expect(w.find('.feedback').exists()).toBe(true)
    expect(w.find('[data-testid="ia-check"]').exists()).toBe(false)
    await btn(w, 'Next')!.trigger('click')
    await flushPromises()
    expect(w.get('#answer-expr').text().replace(/\u00a0/g, ' ')).toContain('8:05 + 30 min')
    expect(w.find('input#answer').exists()).toBe(true)
    await typeAnswer(w, '8:35')
    expect(answerBodies.map((b) => [b.question_id, b.question_index])).toEqual([['q0', 0], ['q1', 1], ['q2', 2]])
    expect(w.find('.feedback').exists()).toBe(true)
    w.unmount()
  })

  it('an error while announcing the result does not hide the feedback or show an error', async () => {
    stub({ answer: () => ({ body: ok({ correct: false, correct_answer: '2' }) }) })
    const spy = vi.spyOn(announcer, 'announce').mockImplementation(() => {
      throw new Error('speech blew up')
    })
    vi.spyOn(console, 'error').mockImplementation(() => undefined)
    const w = await mountPractice()
    await typeAnswer(w, '3')
    expect(spy).toHaveBeenCalled()
    expect(w.find('.feedback').exists()).toBe(true)
    expect(w.find('.alert').exists()).toBe(false)
    expect(btn(w, 'Next')).toBeTruthy()
    w.unmount()
  })
})

describe('question_mismatch (409)', () => {
  it('reloads the state and shows the current question instead of an error', async () => {
    stub({
      answer: () => ({ status: 409, body: { error: 'question_mismatch', message: 'x', current_index: 3 } }),
      review: { questions: [
        { id: 'q0', index: 0, expression: '', your_answer: '2', correct_answer: '2', correct: true, explanation: null },
        { id: 'q1', index: 1, expression: '', your_answer: '0,1,2', correct_answer: '0,1,2', correct: true, explanation: null },
        { id: 'q2', index: 2, expression: '', your_answer: '9:00', correct_answer: '8:35', correct: false, explanation: null },
        { id: 'q3', index: 3, expression: '', your_answer: null, correct_answer: null, correct: null, explanation: null },
      ] },
    })
    const w = await mountPractice()
    await typeAnswer(w, '2')
    expect(calls).toContain('GET /sessions/s1/review')
    expect(w.text()).toContain('Last')
    expect(w.text()).toContain('2 + 2')
    expect(w.find('.alert').exists()).toBe(false)
    expect(w.find('.feedback').exists()).toBe(false)
    expect(w.find('input#answer').exists()).toBe(true)
    w.unmount()
  })

  it('with every question answered it finishes the session', async () => {
    stub({ answer: () => ({ status: 409, body: { error: 'question_mismatch', message: 'x', current_index: null } }) })
    const w = await mountPractice()
    await typeAnswer(w, '2')
    expect(calls).toContain('POST /sessions/s1/finish')
    expect(w.find('.res-stars').exists()).toBe(true)
    w.unmount()
  })
})

describe('a lost reply', () => {
  it('the answer is recovered from the review when Check is pressed again (generic 400 refused)', async () => {
    stub({
      answer: (n) => (n === 1 ? 'network' : { status: 400, body: { error: 'validation_error', message: 'Algunos datos no son válidos' } }),
      review: { questions: [
        { id: 'q0', index: 0, expression: '1 + 1 = ?', your_answer: '2', correct_answer: '2', correct: true, explanation: null },
        { id: 'q1', index: 1, expression: '', your_answer: null, correct_answer: null, correct: null, explanation: null },
      ] },
    })
    const w = await mountPractice()
    await typeAnswer(w, '2')
    // the reply of the first try was lost; the review holds the answer, so the result is shown
    expect(w.find('.feedback').exists()).toBe(true)
    expect(w.find('.alert').exists()).toBe(false)
    w.unmount()
  })

  it('a network error without a usable review keeps the question answerable', async () => {
    stub({ answer: () => 'network' })
    const w = await mountPractice()
    await typeAnswer(w, '2')
    expect(w.find('.feedback').exists()).toBe(false)
    expect(w.find('.alert').exists()).toBe(true)
    expect(w.get('button.check').attributes('disabled')).toBeUndefined()
    w.unmount()
  })

  it('a validation error for an unanswered question is still shown (nothing to recover)', async () => {
    stub({
      answer: () => ({ status: 400, body: { error: 'validation_error', message: 'x' } }),
      review: { questions: [{ id: 'q0', index: 0, expression: '', your_answer: null, correct_answer: null, correct: null, explanation: null }] },
    })
    const w = await mountPractice()
    await typeAnswer(w, '2')
    expect(w.find('.alert').exists()).toBe(true)
    expect(w.find('.feedback').exists()).toBe(false)
    w.unmount()
  })
})

describe('hanging requests', () => {
  it('an answer request that never replies is cut after the timeout and Check works again', async () => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
    stub({ answer: () => 'hang' })
    const w = await mountPractice()
    await w.get('input#answer').setValue('2')
    await w.get('form.answer-form').trigger('submit')
    await flushPromises()
    expect(w.get('button.check').attributes('disabled')).toBeDefined()
    await vi.advanceTimersByTimeAsync(21000)
    await flushPromises()
    expect(w.get('button.check').attributes('disabled')).toBeUndefined()
    expect(w.find('.alert').exists()).toBe(true)
    w.unmount()
  })
})

describe('answerFlow helpers', () => {
  it('mismatchOf reads current_index, null when all answered, undefined for other errors', () => {
    expect(mismatchOf(new ApiError('question_mismatch', 409, 'x', { current_index: 4 }))).toEqual({ current: 4 })
    expect(mismatchOf(new ApiError('question_mismatch', 409, 'x', { current_index: null }))).toEqual({ current: null })
    expect(mismatchOf(new ApiError('validation_error', 400, 'x'))).toBeUndefined()
    expect(mismatchOf(new Error('x'))).toBeUndefined()
  })
  it('recoverAnswer needs an answered question; resyncOutcomes marks earlier ones answered', async () => {
    const q = (id: string, a: string | null, c: boolean | null) => ({ id, your_answer: a, correct_answer: a && '1', correct: c })
    expect(await recoverAnswer(async () => ({ questions: [q('a', '1', true), q('b', null, null)] }), 'a')).toMatchObject({ correct: true, answered: 1, correct_count: 1 })
    expect(await recoverAnswer(async () => ({ questions: [q('a', '1', true), q('b', null, null)] }), 'b')).toBeNull()
    expect(await recoverAnswer(async () => { throw new Error('x') }, 'a')).toBeNull()
    const qs = [{ id: 'a', index: 0 }, { id: 'b', index: 1 }, { id: 'c', index: 2 }]
    expect(resyncOutcomes(qs, 2, [{ id: 'a', correct: false }], [null, null, null])).toEqual({ pos: 2, outcomes: [false, true, null] })
    expect(resyncOutcomes(qs, null, [], [true, false, null])?.outcomes).toEqual([true, false, true])
    expect(resyncOutcomes(qs, 9, [], [])).toBeNull()
  })
  it('api.answer cuts a hanging request and reports a network error', async () => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
    vi.stubGlobal('fetch', vi.fn((_u: string, init: RequestInit) => new Promise((_r, rej) => init.signal?.addEventListener('abort', () => rej(new DOMException('a', 'AbortError'))))))
    const p = api.answer('s1', { question_id: 'q', answer: '1' }).catch((e) => e)
    await vi.advanceTimersByTimeAsync(20001)
    const e = await p
    expect(e).toBeInstanceOf(ApiError)
    expect((e as ApiError).code).toBe('network')
  })
})
