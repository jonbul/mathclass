// Cycle 58: a finished world's exam can be repeated to review it.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { applyLocale, i18n } from '@/i18n'
import { api } from '@/api/client'
import type { Curriculum, ExamFinishResult, ExamReview, ExamSession, ExamStatus } from '@/api/types'
import ExamCard from '@/components/ExamCard.vue'
import { useAuthStore } from '@/stores/auth'
import { examCardState } from '@/utils/exam'
import ExamView from '@/views/ExamView.vue'
import { mockMatchMedia, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const status = (over: Partial<ExamStatus> = {}): ExamStatus => ({
  world_id: 1, world_key: 'numbers', has_exam: true, available: false, reason: 'already_unlocked', passed: false, passed_at: null,
  retry_at: null, active_exam: null, total: 12, time_limit_minutes: 30, cooldown_hours: 24, review: 'available', ...over,
})
const session = (id: string): ExamSession => ({
  exam_id: id, world_id: 1, world_key: 'numbers', total: 1, started_at: new Date().toISOString(),
  expires_at: new Date(Date.now() + 1_800_000).toISOString(), review: true,
  questions: [{ id: `${id}-q`, index: 0, skill_id: 1, kind: 'numeric', input: 'integer', prompt: L('Solve'), expression: '1 + 1 = ?', choices: null, figure: null }],
})
const done = (id: string, passed: boolean): ExamFinishResult => ({
  exam_id: id, world_id: 1, world_key: 'numbers', correct_count: passed ? 1 : 0, total: 1, passed, expired: false,
  unlocked_skill_ids: [], retry_at: null, new_badges: [], duration_ms: 1000, review: true,
})
const router = () =>
  createRouter({ history: createMemoryHistory(), routes: [{ path: '/learn', name: 'learn', component: { template: '<i />' } }, { path: '/exam/:worldKey', name: 'exam', component: { template: '<i />' } }, { path: '/practice/:skillId', name: 'practice', component: { template: '<i />' } }] })

let w: VueWrapper | null = null
beforeEach(() => {
  setActivePinia(createPinia())
  applyLocale('en')
  mockMatchMedia(false)
  localStorage.clear()
  vi.stubGlobal('scrollTo', vi.fn())
  useAuthStore().setUser(user() as never)
  const skill = { id: 1, key: 'count_to_20', order: 1, title: L('Count'), description: L(''), unlocked: true, stars: 2, best_score: 80 }
  vi.spyOn(api, 'curriculum').mockResolvedValue({ worlds: [{ id: 1, key: 'numbers', order: 1, title: L('Numbers'), description: L(''), skills: [skill] }] } as unknown as Curriculum)
  vi.spyOn(api, 'examReview').mockResolvedValue({ questions: [] } as unknown as ExamReview)
})
afterEach(() => {
  w?.unmount()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})
async function open(s: ExamStatus) {
  vi.spyOn(api, 'examStatus').mockResolvedValue(s)
  w = mount(ExamView, { props: { worldKey: 'numbers' }, global: { plugins: [i18n, router()] }, attachTo: document.body })
  await flushPromises()
  return w
}

describe('the card on the map', () => {
  it('offers to repeat the exam once the world is finished', () => {
    expect(examCardState(status())).toBe('review')
    expect(examCardState(status({ review: 'in_progress' }))).toBe('in_progress')
    expect(examCardState(status({ reason: 'passed', passed: true }))).toBe('passed')
    expect(examCardState(status({ review: undefined }))).toBe('hidden') // older API
    for (const s of [status(), status({ reason: 'passed', passed: true })]) {
      const c = mount(ExamCard, { props: { exam: s, worldNumber: 1 }, global: { plugins: [i18n, router()] } })
      expect(c.get('[data-testid=exam-repeat]').attributes('href')).toBe('/exam/numbers')
      c.unmount()
    }
  })
})

describe('the review exam', () => {
  it('says it is a review: no perfect score, waiting or stars', async () => {
    const text = (await open(status())).text()
    expect(text).toContain('Review exam')
    expect(text).toContain('no waiting')
    expect(text).not.toContain('perfect score')
    expect(text).not.toContain('24')
  })
  it('a miss can be repeated at once, with new questions; a perfect one celebrates and skips nothing', async () => {
    const start = vi.spyOn(api, 'startExam').mockResolvedValueOnce(session('a')).mockResolvedValueOnce(session('b'))
    vi.spyOn(api, 'examAnswer').mockResolvedValue({ correct: true, answered: 1, correct_count: 1 } as never)
    vi.spyOn(api, 'examFinish').mockResolvedValueOnce(done('a', false)).mockResolvedValueOnce(done('b', true))
    const v = await open(status())
    const play = async () => {
      await v.get('#exam-answer').setValue('2')
      await v.get('#exam-answer').trigger('keydown', { key: 'Enter' })
      if (!v.find('[data-testid=exam-feedback] button').exists()) await v.find('form').trigger('submit')
      await flushPromises()
      await v.get('[data-testid=exam-feedback] button').trigger('click')
      await flushPromises()
    }
    await v.get('[data-testid=exam-start]').trigger('click')
    await flushPromises()
    await play()
    expect(v.find('[data-result=fail]').exists()).toBe(true)
    expect(v.find('[data-testid=retry-countdown]').exists()).toBe(false)
    await v.get('[data-testid=exam-again]').trigger('click')
    await flushPromises()
    expect(v.find('[data-testid=exam-header]').exists()).toBe(true)
    await play()
    expect(v.get('[data-result=pass]').text()).toContain('You remember everything in Numbers!')
    expect(v.text()).not.toContain('skipped')
    expect(start.mock.calls).toEqual([['numbers', true], ['numbers', true]])
  })
  it('a running one goes on where it was; one in another world is pointed to', async () => {
    const e = session('a')
    vi.spyOn(api, 'examReview').mockResolvedValue({ ...e, finished: false, passed: null, expired: false, answered: 0, correct_count: 0 } as unknown as ExamReview)
    const active = { exam_id: 'a', world_key: 'numbers', expires_at: e.expires_at }
    expect((await open(status({ review: 'in_progress', active_exam: active }))).find('[data-testid=exam-header]').exists()).toBe(true)
    w!.unmount()
    const v = await open(status({ review: 'other_exam_in_progress', active_exam: { ...active, world_key: 'times' } }))
    expect(v.find('[data-testid=exam-start]').exists()).toBe(false)
    expect(v.find('a[href="/exam/times"]').exists()).toBe(true)
  })
})
