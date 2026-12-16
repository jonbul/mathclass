/// Cycle 11: world skip exams (map card, exam screen, results, cooldown, exam-unlocked map).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { api, ApiError } from '@/api/client'
import type { ExamStatus } from '@/api/types'
import { countdownParts, examCardState, formatCountdown, forgetExam, loadExam, msUntil, saveExam } from '@/utils/exam'
import { badgeArt } from '@/utils/badges'
import ExamCard from '@/components/ExamCard.vue'
import ExamView from '@/views/ExamView.vue'
import LearnView from '@/views/LearnView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { mockMatchMedia, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const FUTURE = (ms: number) => new Date(Date.now() + ms).toISOString()

function status(over: Partial<ExamStatus> = {}): ExamStatus {
  return {
    world_id: 2,
    world_key: 'addition_subtraction',
    has_exam: true,
    available: true,
    reason: null,
    passed: false,
    passed_at: null,
    retry_at: null,
    active_exam: null,
    total: 12,
    time_limit_minutes: 30,
    cooldown_hours: 24,
    ...over,
  }
}

const skill = (id: number, order: number, unlocked: boolean, stars = 0) => ({
  id,
  key: `s${id}`,
  order,
  title: L(`Skill ${id}`),
  description: L(''),
  unlocked,
  stars,
  best_score: 0,
  lesson_seen: true,
})

function curriculum(opts: { exam2?: Partial<ExamStatus> | null; byExam?: boolean } = {}) {
  const byExam = !!opts.byExam
  return {
    worlds: [
      {
        id: 1, key: 'numbers', order: 1, title: L('Numbers'), description: L(''), unlocked: true, unlocked_by_exam: false,
        exam: status({ world_id: 1, world_key: 'numbers', has_exam: false, available: false, reason: 'first_world' }),
        skills: [skill(1, 1, true, 1), skill(2, 2, false)],
      },
      {
        id: 2, key: 'addition_subtraction', order: 2, title: L('Adding'), description: L(''), unlocked: byExam, unlocked_by_exam: byExam,
        exam: opts.exam2 === null ? null : status(byExam ? { available: false, reason: 'passed', passed: true, passed_at: '2026-12-06T10:00:00Z' } : opts.exam2 ?? {}),
        skills: [skill(6, 1, byExam), skill(7, 2, byExam), skill(8, 3, byExam)],
      },
      {
        id: 3, key: 'multiplication_division', order: 3, title: L('Times'), description: L(''), unlocked: false, unlocked_by_exam: false,
        exam: status({ world_id: 3, world_key: 'multiplication_division', available: byExam, reason: byExam ? null : 'previous_world_locked' }),
        skills: [skill(11, 1, false)],
      },
    ],
  }
}

const question = (i: number) => ({
  id: `q${i}`,
  index: i,
  skill_id: [6, 7, 8][i % 3],
  kind: 'numeric',
  input: 'integer',
  prompt: L('Solve'),
  expression: `${i} + 1 = ?`,
  choices: null,
  figure: null,
})
const examSession = () => ({
  exam_id: 'ex1',
  world_id: 2,
  world_key: 'addition_subtraction',
  total: 12,
  started_at: new Date().toISOString(),
  expires_at: FUTURE(30 * 60_000),
  questions: Array.from({ length: 12 }, (_, i) => question(i)),
})

type Handler = (method: string, path: string, body: unknown) => { status?: number; body?: unknown } | undefined
let calls: { method: string; path: string; body: unknown }[] = []
function stubApi(h: Handler) {
  calls = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init: RequestInit = {}) => {
      const method = (init.method ?? 'GET').toUpperCase()
      const path = url.replace(/^\/api/, '')
      const body = init.body ? JSON.parse(String(init.body)) : undefined
      calls.push({ method, path, body })
      const r = h(method, path, body) ?? { status: 404, body: { error: 'not_found', message: 'no route' } }
      return new Response(JSON.stringify(r.body ?? {}), { status: r.status ?? 200 })
    }),
  )
}

const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })
async function mountAt(path: string) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', name: 'learn', component: LearnView },
      { path: '/login', name: 'login', component: Dummy },
      { path: '/badges', name: 'badges', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: Dummy },
      { path: '/exam/:worldKey', name: 'exam', component: ExamView, props: (r) => ({ worldKey: String(r.params.worldKey) }) },
    ],
  })
  router.push(path)
  await router.isReady()
  useAuthStore().setUser(user() as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, router }
}

async function answer(w: VueWrapper, value: string) {
  await w.find('#exam-answer').setValue(value)
  await w.find('form.answer-form').trigger('submit')
  await flushPromises()
}
async function next(w: VueWrapper) {
  await w.find('.feedback button').trigger('click')
  await flushPromises()
}

beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  localStorage.clear()
})
let mounted: VueWrapper | null = null
afterEach(() => {
  mounted?.unmount()
  mounted = null
  vi.unstubAllGlobals()
  vi.useRealTimers()
})

// ---------------------------------------------------------------- pure helpers
describe('exam helpers', () => {
  it('card state from the exam status', () => {
    expect(examCardState(null)).toBe('hidden')
    expect(examCardState(undefined)).toBe('hidden')
    expect(examCardState(status({ has_exam: false, available: false, reason: 'first_world' }))).toBe('hidden')
    expect(examCardState(status({ available: false, reason: 'already_unlocked' }))).toBe('hidden')
    expect(examCardState(status())).toBe('available')
    expect(examCardState(status({ available: false, reason: 'passed', passed: true }))).toBe('passed')
    expect(examCardState(status({ available: false, reason: 'cooldown', retry_at: FUTURE(1000) }))).toBe('cooldown')
    expect(examCardState(status({ available: false, reason: 'cooldown', retry_at: null }))).toBe('not_available')
    expect(examCardState(status({ available: false, reason: 'previous_world_locked' }))).toBe('not_available')
    expect(examCardState(status({ available: false, reason: 'in_progress' }))).toBe('in_progress')
    expect(examCardState(status({ available: false, reason: 'other_exam_in_progress' }))).toBe('other_in_progress')
    expect(examCardState(status({ available: false, reason: 'some_future_reason' }))).toBe('not_available')
  })

  it('countdowns', () => {
    expect(msUntil(null, 0)).toBe(0)
    expect(msUntil('garbage', 0)).toBe(0)
    expect(msUntil('1970-01-01T00:00:10Z', 4000)).toBe(6000)
    expect(msUntil('1970-01-01T00:00:10Z', 20000)).toBe(0)
    expect(formatCountdown((23 * 3600 + 4 * 60 + 5) * 1000)).toBe('23:04:05')
    expect(formatCountdown(65_000)).toBe('01:05')
    expect(formatCountdown(400)).toBe('00:01') // rounds up: never 0 before the end
    expect(formatCountdown(0)).toBe('00:00')
    expect(countdownParts(3_725_000)).toEqual({ h: 1, m: 2, s: 5 })
  })

  it('keeps a started exam on this device until it ends', () => {
    const e = examSession() as never
    saveExam(e)
    expect(loadExam('ex1')?.questions).toHaveLength(12)
    expect(loadExam('other')).toBeNull()
    forgetExam('ex1')
    expect(loadExam('ex1')).toBeNull()
  })

  it('the API error keeps extra fields (retry_at of exam_cooldown)', async () => {
    stubApi(() => ({ status: 429, body: { error: 'exam_cooldown', message: 'later', retry_at: '2026-12-07T10:15:00Z' } }))
    const err = await api.startExam('addition_subtraction').catch((e) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect(err.code).toBe('exam_cooldown')
    expect(err.status).toBe(429)
    expect(err.field('retry_at')).toBe('2026-12-07T10:15:00Z')
    expect(err.field('message')).toBeNull()
    expect(calls[0]).toMatchObject({ method: 'POST', path: '/worlds/addition_subtraction/exam/start' })
  })

  it('the exam badge has its own artwork', () => {
    expect(badgeArt('shortcut', 'exams')).toBe('shortcut')
    expect(badgeArt('unknown', 'exams')).toBe('shortcut')
  })

  it('every exam text exists in all five languages', () => {
    for (const loc of [es, eu, ca, gl]) expect(Object.keys(loc.exam).sort()).toEqual(Object.keys(en.exam).sort())
    for (const code of ['exam_not_needed', 'exam_in_progress', 'exam_expired', 'exam_cooldown'])
      for (const loc of [en, es, eu, ca, gl]) expect(loc.errors).toHaveProperty(code)
  })
})

// ---------------------------------------------------------------- map card
describe('exam card on the map', () => {
  const mountCard = (exam: ExamStatus, extra: Record<string, unknown> = {}) => {
    const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/exam/:worldKey', name: 'exam', component: Dummy }, { path: '/', component: Dummy }] })
    const w = mount(ExamCard, { props: { exam, worldNumber: 3, ...extra }, global: { plugins: [router, i18n] } })
    mounted = w
    return w
  }

  it('available: short rules and a link to the rules screen', () => {
    const w = mountCard(status({ world_key: 'multiplication_division' }))
    expect(w.attributes('data-exam-state')).toBe('available')
    expect(w.text()).toContain('Skip this world with an exam')
    expect(w.text()).toContain('12 questions')
    expect(w.text()).toContain('12/12 to pass')
    expect(w.text()).toContain('30 min')
    expect(w.find('a').attributes('href')).toBe('/exam/multiplication_division')
  })

  it('cooldown: a live countdown that reloads when it ends', async () => {
    vi.useFakeTimers()
    const w = mountCard(status({ available: false, reason: 'cooldown', retry_at: FUTURE(65_000) }))
    expect(w.attributes('data-exam-state')).toBe('cooldown')
    expect(w.find('.countdown').text()).toBe('01:05')
    expect(w.text()).toContain('0 h 1 min')
    expect(w.find('a').exists()).toBe(false)
    await vi.advanceTimersByTimeAsync(2000)
    expect(w.find('.countdown').text()).toBe('01:03')
    await vi.advanceTimersByTimeAsync(64_000)
    expect(w.emitted('expired')).toHaveLength(1)
  })

  it('passed', () => {
    const w = mountCard(status({ available: false, reason: 'passed', passed: true }))
    expect(w.attributes('data-exam-state')).toBe('passed')
    expect(w.text()).toContain('Exam passed ✓')
    expect(w.find('a').exists()).toBe(false)
  })

  it('not available yet (previous world not reached)', () => {
    const w = mountCard(status({ available: false, reason: 'previous_world_locked' }))
    expect(w.attributes('data-exam-state')).toBe('not_available')
    expect(w.text()).toContain('The exam opens once you reach this world.')
    expect(w.find('a').exists()).toBe(false)
  })

  it('running exam: resume link; another world\'s exam: go to it', () => {
    const active = { exam_id: 'e', world_key: 'addition_subtraction', expires_at: FUTURE(600_000) }
    const w = mountCard(status({ available: false, reason: 'in_progress', active_exam: active }))
    expect(w.text()).toContain('Continue the exam')
    mounted!.unmount()
    const o = mountCard(status({ world_key: 'fractions', available: false, reason: 'other_exam_in_progress', active_exam: active }), { otherWorldNumber: 2 })
    expect(o.text()).toContain('Finish your exam in World 2 first.')
    expect(o.find('a').attributes('href')).toBe('/exam/addition_subtraction')
  })

  it('no card for world 1 or a world already unlocked by stars', () => {
    expect(mountCard(status({ has_exam: false, available: false, reason: 'first_world' })).find('.exam-card').exists()).toBe(false)
    mounted!.unmount()
    expect(mountCard(status({ available: false, reason: 'already_unlocked' })).find('.exam-card').exists()).toBe(false)
  })
})

// ---------------------------------------------------------------- map with exam-unlocked worlds
describe('map after an exam', () => {
  it('shows exam-unlocked skills as open (0 stars), the "Skipped by exam" pill and the cards', async () => {
    stubApi((m, p) => (m === 'GET' && p === '/curriculum' ? { body: curriculum({ byExam: true }) } : undefined))
    const { wrapper } = await mountAt('/learn')
    mounted = wrapper
    for (const id of [6, 7, 8]) {
      const node = wrapper.find(`.node[data-skill-id="${id}"]`)
      expect(node.element.tagName).toBe('A')
      expect(node.attributes('href')).toBe(`/practice/${id}`)
      expect(node.attributes('aria-label')).toContain('0 of 3 stars')
    }
    expect(wrapper.find('.node[data-skill-id="11"]').element.tagName).toBe('BUTTON')
    const worlds = wrapper.findAll('section.world')
    expect(worlds[1].find('[data-testid="exam-unlocked"]').text()).toContain('Skipped by exam')
    expect(worlds[0].find('.exam-card').exists()).toBe(false)
    expect(worlds[1].find('.exam-card').attributes('data-exam-state')).toBe('passed')
    expect(worlds[2].find('.exam-card').attributes('data-exam-state')).toBe('available')
  })

  it('a locked world shows its exam card; older APIs without `exam` show none', async () => {
    stubApi((m, p) => (m === 'GET' && p === '/curriculum' ? { body: curriculum() } : undefined))
    const { wrapper } = await mountAt('/learn')
    mounted = wrapper
    const worlds = wrapper.findAll('section.world')
    expect(worlds[1].classes()).toContain('locked')
    expect(worlds[1].find('.exam-card').attributes('data-exam-state')).toBe('available')
    expect(worlds[2].find('.exam-card').attributes('data-exam-state')).toBe('not_available')
    wrapper.unmount()
    stubApi((m, p) => (m === 'GET' && p === '/curriculum' ? { body: curriculum({ exam2: null }) } : undefined))
    const second = await mountAt('/learn')
    mounted = second.wrapper
    expect(second.wrapper.findAll('section.world')[1].find('.exam-card').exists()).toBe(false)
  })
})

// ---------------------------------------------------------------- exam screen
function examApi(opts: { wrongAt?: number[]; startError?: { status: number; body: unknown }; finishBody?: unknown; statusOver?: Partial<ExamStatus>; reviewBody?: unknown } = {}) {
  let unlocked = false
  stubApi((m, p, b) => {
    if (m === 'GET' && p === '/curriculum') return { body: curriculum({ byExam: unlocked }) }
    if (m === 'GET' && p === '/worlds/addition_subtraction/exam') return { body: status(opts.statusOver) }
    if (m === 'POST' && p === '/worlds/addition_subtraction/exam/start') return opts.startError ?? { body: examSession() }
    if (m === 'POST' && p === '/exams/ex1/answer') {
      const i = Number(String((b as { question_id: string }).question_id).slice(1))
      const ok = !opts.wrongAt?.includes(i)
      return { body: { correct: ok, correct_answer: String(i + 1), explanation: null, diagnosis: null, answered: i + 1, correct_count: i + 1 } }
    }
    if (m === 'POST' && p === '/exams/ex1/finish') {
      const passed = !opts.wrongAt?.length
      unlocked = passed
      return {
        body: opts.finishBody ?? {
          exam_id: 'ex1', world_id: 2, world_key: 'addition_subtraction',
          correct_count: 12 - (opts.wrongAt?.length ?? 0), total: 12, passed, expired: false,
          unlocked_skill_ids: passed ? [6, 7, 8] : [], retry_at: passed ? null : FUTURE(24 * 3600_000),
          new_badges: [], duration_ms: 312000,
        },
      }
    }
    if (m === 'GET' && p === '/exams/ex1/review') {
      return {
        body: opts.reviewBody ?? {
          exam_id: 'ex1', world_id: 2, world_key: 'addition_subtraction', finished: true, passed: !opts.wrongAt?.length, expired: false,
          total: 12, answered: 12, correct_count: 12 - (opts.wrongAt?.length ?? 0), started_at: '', expires_at: '',
          questions: examSession().questions.map((q, i) => ({
            id: q.id, index: i, skill_id: q.skill_id, prompt: q.prompt, expression: q.expression, figure: null,
            your_answer: opts.wrongAt?.includes(i) ? '99' : String(i + 1), correct_answer: String(i + 1),
            correct: !opts.wrongAt?.includes(i),
            explanation: L('Add the ones first'),
            diagnosis: opts.wrongAt?.includes(i) ? { code: 'off', message: L('You added one too many.') } : null,
          })),
        },
      }
    }
    return undefined
  })
}

describe('exam screen', () => {
  it('explains the rules first and only starts on request', async () => {
    examApi()
    const { wrapper } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    expect(wrapper.find('h1').text()).toContain('Exam: Adding')
    const rules = wrapper.findAll('.rules li').map((l) => l.text())
    expect(rules).toHaveLength(6)
    expect(rules.join(' ')).toContain('12 out of 12')
    expect(rules.join(' ')).toContain('30 minutes')
    expect(rules.join(' ')).toContain('24 hours')
    expect(calls.some((c) => c.path.endsWith('/exam/start'))).toBe(false)
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    expect(calls.filter((c) => c.path.endsWith('/exam/start'))).toHaveLength(1)
    expect(wrapper.find('[data-testid="exam-header"]').text()).toContain('Exam')
    expect(wrapper.find('[data-testid="exam-header"]').text()).toContain('1/12')
    expect(wrapper.findAll('.dot')).toHaveLength(12)
  })

  it('hides the lesson, hints, "Why?", the correct answer and XP during the exam', async () => {
    examApi({ wrongAt: [0] })
    const { wrapper } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    const noHelp = () => {
      expect(wrapper.find('.lesson-btn').exists()).toBe(false)
      expect(wrapper.find('a[href^="/lesson"]').exists()).toBe(false)
      expect(wrapper.find('.why-box').exists()).toBe(false)
      expect(wrapper.find('.stuck').exists()).toBe(false)
      expect(wrapper.find('.xp-float').exists()).toBe(false)
      expect(wrapper.text()).not.toMatch(/XP/)
      expect(wrapper.text()).not.toContain('Why?')
    }
    noHelp()
    await answer(wrapper, '99')
    expect(wrapper.find('[data-testid="exam-feedback"]').text()).toContain('Not this one')
    expect(wrapper.text()).not.toContain('The correct answer is')
    noHelp()
    await next(wrapper)
    expect(wrapper.find('[data-testid="exam-header"]').text()).toContain('2/12')
    await answer(wrapper, '2')
    expect(wrapper.find('[data-testid="exam-feedback"]').text()).toContain('Right!')
    noHelp()
    expect(wrapper.find('.dot.bad').exists()).toBe(true)
    expect(wrapper.find('.dot.ok').exists()).toBe(true)
  })

  it('12/12: celebration, "World 2 skipped!", the new skills and a way to the world', async () => {
    examApi()
    const { wrapper, router } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    for (let i = 0; i < 12; i++) {
      await answer(wrapper, String(i + 1))
      if (i === 11) expect(wrapper.find('.feedback button').text()).toBe('Finish the exam')
      await next(wrapper)
    }
    const res = wrapper.find('[data-result]')
    expect(res.attributes('data-result')).toBe('pass')
    expect(res.find('.confetti').exists()).toBe(true)
    expect(res.find('h1').text()).toBe('World 2 skipped!')
    expect(res.text()).toContain('12 out of 12. Perfect!')
    expect(res.findAll('.unlocked li').map((l) => l.text())).toEqual(['Skill 6', 'Skill 7', 'Skill 8'])
    expect(res.text()).not.toMatch(/XP|stars? earned/)
    expect(res.find('.review').exists()).toBe(false)
    expect(localStorage.getItem('mathclass.exam.ex1')).toBeNull()
    await res.find('[data-testid="go-to-world"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe('/learn?world=multiplication_division')
    expect(res.find('[data-testid="go-to-world"]').text()).toBe('Go to World 3')
  })

  it('a fail: score, kind words, the review with diagnoses, the cooldown and practice instead', async () => {
    examApi({ wrongAt: [3] })
    const { wrapper } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    for (let i = 0; i < 12; i++) {
      await answer(wrapper, i === 3 ? '99' : String(i + 1))
      await next(wrapper)
    }
    const res = wrapper.find('[data-result]')
    expect(res.attributes('data-result')).toBe('fail')
    expect(res.find('.confetti').exists()).toBe(false)
    expect(res.find('h1').text()).toBe('So close!')
    expect(res.text()).toContain('11 / 12 correct')
    expect(res.text()).toContain('you need all 12 right')
    const items = res.findAll('.review-item')
    expect(items).toHaveLength(1)
    expect(items[0].find('.why-box').text()).toContain('You added one too many.')
    expect(items[0].text()).toContain('99')
    expect(res.find('[data-testid="retry-countdown"]').text()).toMatch(/^2[34]:\d\d:\d\d$/)
    // practise the first unlocked skill under 2 stars instead
    expect(res.find('a[href="/practice/1"]').text()).toContain('Practise: Skill 1')
  })

  it('exam_cooldown when starting: a countdown to retry_at instead of the exam', async () => {
    const retry = FUTURE(2 * 3600_000 + 30_000)
    examApi({ startError: { status: 429, body: { error: 'exam_cooldown', message: 'later', retry_at: retry } } })
    const { wrapper } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('#cd-title').text()).toBe('Take a breather')
    expect(wrapper.find('[data-testid="cooldown"]').text()).toMatch(/^2:00:(2\d|30)$/)
    expect(wrapper.find('.qcard').exists()).toBe(false)
    expect(wrapper.text()).toContain('practising is the best training')
  })

  it('a world in cooldown opens straight on the countdown', async () => {
    examApi({ statusOver: { available: false, reason: 'cooldown', retry_at: FUTURE(3600_000) } })
    const { wrapper } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    expect(wrapper.find('[data-testid="cooldown"]').text()).toMatch(/^(1:00:00|59:5\d)$/)
    expect(wrapper.find('[data-testid="exam-start"]').exists()).toBe(false)
  })

  it('resumes a running exam where it was left (exam_in_progress)', async () => {
    saveExam(examSession() as never)
    const running = {
      exam_id: 'ex1', world_id: 2, world_key: 'addition_subtraction', finished: false, passed: null, expired: false,
      total: 12, answered: 2, correct_count: 2, started_at: '', expires_at: FUTURE(600_000),
      questions: examSession().questions.map((q, i) => ({
        id: q.id, index: i, prompt: q.prompt, expression: q.expression, figure: null,
        your_answer: i < 2 ? String(i + 1) : null, correct_answer: i < 2 ? String(i + 1) : null, correct: i < 2 ? true : null,
        explanation: null, diagnosis: null,
      })),
    }
    examApi({ startError: { status: 409, body: { error: 'exam_in_progress', message: 'running', exam_id: 'ex1', world_key: 'addition_subtraction' } }, reviewBody: running })
    const { wrapper } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="exam-header"]').text()).toContain('3/12')
    expect(wrapper.findAll('.dot.ok')).toHaveLength(2)
  })

  it('leaving mid-exam asks first and says the clock keeps running', async () => {
    examApi()
    const { wrapper, router } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    await wrapper.find('.quit').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('exam')
    expect(wrapper.find('dialog').text()).toContain('The clock keeps running')
  })
})

describe('cooldown screen suggests practice anywhere', () => {
  it('links the first open skill under 2 stars even when this and the previous world are locked', async () => {
    stubApi((m, p) => {
      if (m === 'GET' && p === '/curriculum') return { body: curriculum() }
      if (m === 'GET' && p === '/worlds/multiplication_division/exam') return { body: status({ world_id: 3, world_key: 'multiplication_division', available: false, reason: 'cooldown', retry_at: FUTURE(3600_000) }) }
      return undefined
    })
    const { wrapper } = await mountAt('/exam/multiplication_division')
    mounted = wrapper
    expect(wrapper.find('[data-testid="cooldown"]').exists()).toBe(true)
    expect(wrapper.find('a[href="/practice/1"]').text()).toContain('Practise: Skill 1')
  })
})

describe('exam screen answer robustness (cycle 31)', () => {
  it('sends the question index and shows the current question after a 409 question_mismatch', async () => {
    examApi()
    const bodies: unknown[] = []
    const inner = (globalThis.fetch as unknown as (u: string, i?: RequestInit) => Promise<Response>)
    vi.stubGlobal('fetch', vi.fn(async (u: string, init: RequestInit = {}) => {
      if (u.endsWith('/exams/ex1/answer')) {
        bodies.push(JSON.parse(String(init.body)))
        return new Response(JSON.stringify({ error: 'question_mismatch', message: 'x', current_index: 4 }), { status: 409 })
      }
      return inner(u, init)
    }))
    const { wrapper } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    await answer(wrapper, '1')
    expect((bodies[0] as { question_index: number }).question_index).toBe(0)
    expect(wrapper.find('[data-testid="exam-header"]').text()).toContain('5/12')
    expect(wrapper.find('.alert').exists()).toBe(false)
  })
})
