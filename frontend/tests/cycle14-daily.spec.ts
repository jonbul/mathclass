/// Cycle 14: daily challenge (Learn card, nav dot, play screen, result, errors).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { api, ApiError } from '@/api/client'
import type { DailyStatus, Locale } from '@/api/types'
import {
  DAILY_MILESTONES,
  dailyCardState,
  dailyMood,
  dailyPending,
  flameTier,
  nextChallengeAt,
  nextMadridMidnight,
  nextMilestone,
  streakAtRisk,
  xpParts,
} from '@/utils/daily'
import { formatCountdown } from '@/utils/exam'
import { badgeArt } from '@/utils/badges'
import { errorKey } from '@/utils/errors'
import DailyCard from '@/components/DailyCard.vue'
import StreakFlame from '@/components/StreakFlame.vue'
import BadgeIcon from '@/components/BadgeIcon.vue'
import AppHeader from '@/components/AppHeader.vue'
import DailyView from '@/views/DailyView.vue'
import LearnView from '@/views/LearnView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { mockMatchMedia, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const FUTURE = (ms: number) => new Date(Date.now() + ms).toISOString()
const MSGS = { en, es, eu, ca, gl } as unknown as Record<Locale, Record<string, Record<string, string>>>

function status(over: Partial<DailyStatus> = {}): DailyStatus {
  return {
    day: '2026-12-07',
    state: 'new',
    challenge_id: null,
    total: 8,
    time_limit_minutes: 15,
    started_at: null,
    expires_at: null,
    answered: 0,
    correct_count: 0,
    completed: false,
    expired: false,
    xp_gained: null,
    next_challenge_at: FUTURE(5 * 3600_000 + 4 * 60_000 + 3_000),
    streak: { current: 4, best: 9 },
    xp_complete: 30,
    xp_bonus: 20,
    bonus_threshold: 7,
    ...over,
  }
}

const question = (i: number) => ({
  id: `q${i}`,
  index: i,
  skill_id: 1,
  kind: 'numeric',
  input: 'integer',
  prompt: L('Solve'),
  expression: `${i} + 1 = ?`,
  choices: null,
  figure: null,
})
const session = (over: Record<string, unknown> = {}) => ({
  challenge_id: 'dc1',
  day: '2026-12-07',
  total: 8,
  resumed: false,
  started_at: new Date().toISOString(),
  expires_at: FUTURE(15 * 60_000),
  questions: Array.from({ length: 8 }, (_, i) => question(i)),
  ...over,
})
const finishBody = (over: Record<string, unknown> = {}) => ({
  challenge_id: 'dc1',
  day: '2026-12-07',
  correct_count: 7,
  total: 8,
  completed: true,
  expired: false,
  xp_gained: 50,
  total_xp: 1250,
  level: 4,
  level_up: false,
  streak: { current: 5, best: 9 },
  new_badges: [],
  duration_ms: 312000,
  ...over,
})
const reviewQ = (i: number, correct: boolean | null, extra: Record<string, unknown> = {}) => ({
  id: `q${i}`,
  index: i,
  skill_id: 1,
  prompt: L('Solve'),
  expression: `${i} + 1 = ?`,
  figure: null,
  your_answer: correct === null ? null : correct ? String(i + 1) : '99',
  correct_answer: correct === null ? null : String(i + 1),
  correct,
  explanation: null,
  diagnosis: null,
  ...extra,
})
const curriculum = {
  worlds: [
    {
      id: 1, key: 'numbers', order: 1, title: L('Numbers'), description: L(''), unlocked: true, unlocked_by_exam: false, exam: null,
      skills: [{ id: 1, key: 's1', order: 1, title: L('Counting'), description: L(''), unlocked: true, stars: 1, best_score: 0, lesson_seen: true }],
    },
  ],
}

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
      const r = h(method, path, body) ?? (path === '/curriculum' ? { body: curriculum } : path === '/badges' ? { body: { badges: [] } } : undefined) ?? { status: 404, body: { error: 'not_found', message: 'no route' } }
      return new Response(JSON.stringify(r.body ?? {}), { status: r.status ?? 200 })
    }),
  )
}

const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ components: { AppHeader }, template: '<AppHeader /><RouterView />' })
async function mountAt(path: string, u: Record<string, unknown> = {}) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'home', component: Dummy },
      { path: '/learn', name: 'learn', component: LearnView },
      { path: '/daily', name: 'daily', component: DailyView },
      { path: '/login', name: 'login', component: Dummy },
      { path: '/badges', name: 'badges', component: Dummy },
      { path: '/leaderboard', name: 'leaderboard', component: Dummy },
      { path: '/friends', name: 'friends', component: Dummy },
      { path: '/profile', name: 'profile', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: Dummy },
    ],
  })
  router.push(path)
  await router.isReady()
  useAuthStore().setUser(user(u) as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, router }
}

let wrapper: VueWrapper | null = null
beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  localStorage.clear()
})
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.useRealTimers()
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- pure helpers
describe('daily helpers', () => {
  it('next Madrid midnight: winter (UTC+1) and summer (UTC+2)', () => {
    expect(nextMadridMidnight(new Date('2026-12-07T10:00:00Z')).toISOString()).toBe('2026-12-07T23:00:00.000Z')
    expect(nextMadridMidnight(new Date('2026-07-15T10:00:00Z')).toISOString()).toBe('2026-07-15T22:00:00.000Z')
  })
  it('next Madrid midnight: just before and just after midnight, and across the year end', () => {
    // 23:59:30 Madrid on Dec 7 → 30 s later
    expect(nextMadridMidnight(new Date('2026-12-07T22:59:30Z')).toISOString()).toBe('2026-12-07T23:00:00.000Z')
    // 00:00:30 Madrid on Dec 8 (= 23:00:30Z Dec 7) → the next one is a day later
    expect(nextMadridMidnight(new Date('2026-12-07T23:00:30Z')).toISOString()).toBe('2026-12-08T23:00:00.000Z')
    expect(nextMadridMidnight(new Date('2026-12-31T20:00:00Z')).toISOString()).toBe('2026-12-31T23:00:00.000Z')
  })
  it('next Madrid midnight: DST days (23 h in March, 25 h in October)', () => {
    // Sunday 29 March 2026: clocks go forward; the day after midnight is in summer time
    expect(nextMadridMidnight(new Date('2026-03-29T12:00:00Z')).toISOString()).toBe('2026-03-29T22:00:00.000Z')
    // Sunday 25 October 2026: clocks go back
    expect(nextMadridMidnight(new Date('2026-10-25T12:00:00Z')).toISOString()).toBe('2026-10-25T23:00:00.000Z')
  })
  it("uses the server's next_challenge_at, else computes it", () => {
    const now = new Date('2026-12-07T10:00:00Z')
    expect(nextChallengeAt({ next_challenge_at: '2026-12-08T00:00:00+01:00' }, now).toISOString()).toBe('2026-12-07T23:00:00.000Z')
    expect(nextChallengeAt({ next_challenge_at: '' }, now).toISOString()).toBe('2026-12-07T23:00:00.000Z')
    expect(nextChallengeAt(null, now).toISOString()).toBe('2026-12-07T23:00:00.000Z')
    expect(nextChallengeAt({ next_challenge_at: 'nonsense' }, now).toISOString()).toBe('2026-12-07T23:00:00.000Z')
  })
  it('card state: new / in progress / expired / done', () => {
    expect(dailyCardState(null)).toBeNull()
    expect(dailyCardState(status())).toBe('new')
    expect(dailyCardState(status({ state: 'in_progress', expires_at: FUTURE(60_000) }))).toBe('in_progress')
    expect(dailyCardState(status({ state: 'in_progress', expires_at: FUTURE(-1000) }))).toBe('expired')
    expect(dailyCardState(status({ state: 'done' }))).toBe('done')
  })
  it('flame tiers grow with the streak', () => {
    expect([0, 1, 2, 3, 6, 7, 29, 30, 365, -1, NaN].map(flameTier)).toEqual(['out', 'spark', 'spark', 'flame', 'flame', 'blaze', 'blaze', 'inferno', 'inferno', 'out', 'out'])
  })
  it('milestones follow the daily badges (3, 7, 30)', () => {
    expect(DAILY_MILESTONES).toEqual([3, 7, 30])
    expect([0, 2, 3, 6, 7, 29, 30].map(nextMilestone)).toEqual([3, 3, 7, 7, 30, 30, null])
  })
  it('XP split, mood and streak at risk', () => {
    expect(xpParts(50)).toEqual({ base: 30, bonus: 20 })
    expect(xpParts(30)).toEqual({ base: 30, bonus: 0 })
    expect(xpParts(0)).toEqual({ base: 0, bonus: 0 })
    expect(xpParts(null)).toEqual({ base: 0, bonus: 0 })
    expect(dailyMood({ correct_count: 8, total: 8, completed: true })).toBe('perfect')
    expect(dailyMood({ correct_count: 7, total: 8, completed: true })).toBe('bonus')
    expect(dailyMood({ correct_count: 3, total: 8, completed: true })).toBe('done')
    expect(dailyMood({ correct_count: 0, total: 8, completed: false })).toBe('empty')
    expect(streakAtRisk(status())).toBe(true)
    expect(streakAtRisk(status({ streak: { current: 0, best: 3 } }))).toBe(false)
    expect(streakAtRisk(status({ state: 'done' }))).toBe(false)
  })
  it('nav dot only when the user says pending', () => {
    expect(dailyPending({ daily_challenge_pending: true })).toBe(true)
    expect(dailyPending({ daily_challenge_pending: false })).toBe(false)
    expect(dailyPending({})).toBe(false)
    expect(dailyPending(null)).toBe(false)
  })
})

// ---------------------------------------------------------------- streak flame
describe('StreakFlame', () => {
  it('shows the tier and the number of days, with a spoken label', () => {
    for (const [n, tier] of [[0, 'out'], [1, 'spark'], [4, 'flame'], [9, 'blaze'], [30, 'inferno']] as const) {
      const w = mount(StreakFlame, { props: { streak: n }, global: { plugins: [i18n] } })
      const el = w.get('[data-testid="streak-flame"]')
      expect(el.attributes('data-tier')).toBe(tier)
      expect(el.attributes('role')).toBe('img')
      expect(el.attributes('aria-label')).toBe(n === 1 ? 'Daily streak: 1 day' : `Daily streak: ${n} days`)
      expect(w.find('.fl-num').text()).toBe(String(n))
      expect(w.html()).not.toMatch(/style="/)
      w.unmount()
    }
  })
})

// ---------------------------------------------------------------- Learn card
describe('DailyCard on the Learn page', () => {
  it('sits at the top of the Learn page, before the worlds', async () => {
    stubApi((_m, p) => (p === '/daily-challenge' ? { body: status() } : undefined))
    ;({ wrapper } = await mountAt('/learn'))
    const html = wrapper.html()
    expect(wrapper.find('[data-testid="daily-card"]').exists()).toBe(true)
    expect(html.indexOf('data-testid="daily-card"')).toBeLessThan(html.indexOf('class="worlds"'))
  })

  it('new: title, rules chips, streak at risk, play button and the countdown to Madrid midnight', async () => {
    vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'] })
    vi.setSystemTime(new Date('2026-12-07T17:55:57Z')) // 18:55:57 in Madrid
    stubApi((_m, p) => (p === '/daily-challenge' ? { body: status({ next_challenge_at: '2026-12-08T00:00:00+01:00' }) } : undefined))
    ;({ wrapper } = await mountAt('/learn'))
    const card = wrapper.get('[data-testid="daily-card"]')
    expect(card.attributes('data-state')).toBe('new')
    expect(card.text()).toContain("Today's challenge is ready!")
    expect(card.text()).toContain('8 questions')
    expect(card.text()).toContain('15 min')
    expect(card.text()).toContain('+30 XP (+20 with 7/8)')
    expect(card.get('[data-testid="daily-risk"]').text()).toContain('4-day streak')
    expect(card.get('[data-testid="daily-play"]').attributes('href')).toBe('/daily')
    expect(card.get('[data-testid="streak-flame"]').attributes('data-tier')).toBe('flame')
    expect(card.get('[data-testid="daily-countdown"]').text()).toBe('5:04:03')
    vi.advanceTimersByTime(3000)
    await flushPromises()
    expect(card.get('[data-testid="daily-countdown"]').text()).toBe('5:04:00')
  })

  it('in progress: answered so far, time left and Continue', async () => {
    stubApi((_m, p) =>
      p === '/daily-challenge'
        ? { body: status({ state: 'in_progress', challenge_id: 'dc1', answered: 3, correct_count: 2, started_at: FUTURE(-60_000), expires_at: FUTURE(9 * 60_000 + 30_000) }) }
        : undefined,
    )
    ;({ wrapper } = await mountAt('/learn'))
    const card = wrapper.get('[data-testid="daily-card"]')
    expect(card.attributes('data-state')).toBe('in_progress')
    expect(card.text()).toContain('Your challenge is running')
    expect(card.text()).toContain('3 of 8 answered')
    expect(card.get('[data-testid="daily-time-left"]').text()).toMatch(/^09:(2\d|30)$/)
    expect(card.get('[data-testid="daily-resume"]').attributes('href')).toBe('/daily')
    expect(card.find('[data-testid="daily-countdown"]').exists()).toBe(false)
  })

  it('done: score, XP, lit flame, milestone and the countdown to the next challenge', async () => {
    stubApi((_m, p) =>
      p === '/daily-challenge'
        ? { body: status({ state: 'done', challenge_id: 'dc1', answered: 8, correct_count: 7, completed: true, xp_gained: 50, streak: { current: 5, best: 9 } }) }
        : undefined,
    )
    ;({ wrapper } = await mountAt('/learn'))
    const card = wrapper.get('[data-testid="daily-card"]')
    expect(card.attributes('data-state')).toBe('done')
    expect(card.text()).toContain('Done for today!')
    expect(card.get('[data-testid="daily-score"]').text()).toBe('7 / 8 correct')
    expect(card.text()).toContain('+50 XP')
    expect(card.text()).toContain('2 more days to a 7-day streak!')
    expect(card.get('[data-testid="streak-flame"]').classes()).toContain('lit')
    expect(card.get('[data-testid="daily-countdown"]').text()).toMatch(/^5:0[34]:\d\d$/)
    expect(card.find('[data-testid="daily-play"]').exists()).toBe(false)
  })

  it('done without answers: not completed, no XP', async () => {
    stubApi((_m, p) => (p === '/daily-challenge' ? { body: status({ state: 'done', challenge_id: 'dc1', completed: false, expired: true, xp_gained: 0, streak: { current: 0, best: 9 } }) } : undefined))
    ;({ wrapper } = await mountAt('/learn'))
    const card = wrapper.get('[data-testid="daily-card"]')
    expect(card.text()).toContain("Today's challenge is over")
    expect(card.text()).not.toContain('XP')
    expect(card.text()).toContain('Best: 9 days')
    expect(card.get('[data-testid="streak-flame"]').attributes('data-tier')).toBe('out')
  })

  it('reloads when the running challenge runs out, and when the new day begins', async () => {
    vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'] })
    vi.setSystemTime(new Date('2026-12-07T22:59:58Z'))
    let n = 0
    stubApi((_m, p) => {
      if (p !== '/daily-challenge') return undefined
      n++
      return { body: n === 1 ? status({ state: 'done', completed: true, xp_gained: 30, next_challenge_at: '2026-12-08T00:00:00+01:00' }) : status({ day: '2026-12-08', next_challenge_at: '2026-12-09T00:00:00+01:00' }) }
    })
    ;({ wrapper } = await mountAt('/learn'))
    expect(wrapper.get('[data-testid="daily-card"]').attributes('data-state')).toBe('done')
    vi.advanceTimersByTime(3000)
    await flushPromises()
    expect(n).toBe(2)
    expect(wrapper.get('[data-testid="daily-card"]').attributes('data-state')).toBe('new')
  })

  it('hides itself on an API without the daily challenge; offers a retry on other errors', async () => {
    stubApi(() => undefined)
    ;({ wrapper } = await mountAt('/learn'))
    expect(wrapper.find('[data-testid="daily-card"]').exists()).toBe(false)
    wrapper.unmount()
    stubApi((_m, p) => (p === '/daily-challenge' ? { status: 500, body: { error: 'internal', message: 'x' } } : undefined))
    ;({ wrapper } = await mountAt('/learn'))
    const card = wrapper.get('[data-testid="daily-card"]')
    expect(card.attributes('data-state')).toBe('error')
    expect(card.get('[role="alert"]').text()).toContain("Couldn't load today's challenge.")
  })

  it('keeps the nav dot in step with the card', async () => {
    stubApi((_m, p) => (p === '/daily-challenge' ? { body: status({ state: 'done', completed: true, xp_gained: 30 }) } : undefined))
    ;({ wrapper } = await mountAt('/learn', { daily_challenge_pending: true }))
    expect(useAuthStore().user?.daily_challenge_pending).toBe(false)
    expect(wrapper.find('[data-testid="daily-dot"]').exists()).toBe(false)
  })

  it('mounts standalone with the right layout classes (no inline styles)', async () => {
    stubApi((_m, p) => (p === '/daily-challenge' ? { body: status() } : undefined))
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/', component: Dummy }, { path: '/daily', name: 'daily', component: Dummy }] })
    wrapper = mount(DailyCard, { global: { plugins: [pinia, router, i18n] } })
    await flushPromises()
    expect(wrapper.classes()).toContain('daily-new')
    expect(wrapper.html()).not.toMatch(/style="/)
  })
})

// ---------------------------------------------------------------- nav dot
describe('nav dot', () => {
  for (const [pending, shown] of [[true, true], [false, false], [undefined, false]] as const) {
    it(`daily_challenge_pending=${pending} → dot ${shown ? 'shown' : 'hidden'} on the Learn tab`, async () => {
      stubApi(() => undefined)
      ;({ wrapper } = await mountAt('/profile', pending === undefined ? {} : { daily_challenge_pending: pending }))
      const dot = wrapper.find('[data-testid="daily-dot"]')
      expect(dot.exists()).toBe(shown)
      if (shown) {
        expect(dot.element.closest('[data-nav]')?.getAttribute('data-nav')).toBe('learn')
        expect(dot.text()).toBe("Today's daily challenge is waiting")
      }
    })
  }
  it('the Learn tab stays highlighted on the daily challenge screen', async () => {
    stubApi((_m, p) => (p === '/daily-challenge' ? { body: status() } : undefined))
    ;({ wrapper } = await mountAt('/daily'))
    expect(wrapper.get('[data-nav="learn"]').classes()).toContain('router-link-active')
  })
})

// ---------------------------------------------------------------- play screen
function playApi(opts: { finish?: Record<string, unknown>; answer?: (b: { question_id: string; answer: string }) => { status?: number; body?: unknown }; review?: unknown; status?: Partial<DailyStatus>; start?: { status?: number; body?: unknown } } = {}) {
  stubApi((m, p, b) => {
    if (p === '/daily-challenge' && m === 'GET') return { body: status(opts.status) }
    if (p === '/daily-challenge/start') return opts.start ?? { body: session() }
    if (p === '/daily-challenge/dc1/answer') {
      const body = b as { question_id: string; answer: string }
      if (opts.answer) return opts.answer(body)
      const i = Number(body.question_id.slice(1))
      const correct = body.answer === String(i + 1)
      return { body: { correct, correct_answer: String(i + 1), explanation: null, diagnosis: null, answered: 1, correct_count: correct ? 1 : 0 } }
    }
    if (p === '/daily-challenge/dc1/finish') return { body: finishBody(opts.finish) }
    if (p === '/daily-challenge/dc1/review') return { body: opts.review ?? { challenge_id: 'dc1', finished: true, questions: [] } }
    return undefined
  })
}

async function answer(w: VueWrapper, value: string) {
  const input = w.get('input#daily-answer')
  await input.setValue(value)
  await w.get('form').trigger('submit')
  await flushPromises()
}

describe('DailyView: play screen', () => {
  it('rules first, then exam-style questions: "Daily challenge 1/8", the clock, no lesson / Why? / hint', async () => {
    playApi()
    ;({ wrapper } = await mountAt('/daily'))
    expect(wrapper.text()).toContain("Today's challenge")
    expect(wrapper.text()).toContain('Finish it for +30 XP, and +20 XP more with 7 or more right out of 8. Once a day.')
    await wrapper.get('[data-testid="daily-start"]').trigger('click')
    await flushPromises()
    const header = wrapper.get('[data-testid="daily-header"]')
    expect(header.text()).toContain('Daily challenge')
    expect(header.text()).toContain('1/8')
    expect(wrapper.find('[role="timer"]').text()).toMatch(/1[45]:\d\d/)
    expect(wrapper.find('a[href^="/lesson"]').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('Why?')
    expect(wrapper.find('.why-box').exists()).toBe(false)
    expect(wrapper.find('.lesson-link, [data-testid="lesson-dialog"], [data-testid="why"]').exists()).toBe(false)
    expect(wrapper.text()).toContain('Counting')
  })

  it('a wrong answer shows only right/wrong (no Why?), then moves on', async () => {
    playApi({
      answer: () => ({ body: { correct: false, correct_answer: '1', explanation: L('because'), diagnosis: { code: 'x', message: L('You added wrong') }, answered: 1, correct_count: 0 } }),
    })
    ;({ wrapper } = await mountAt('/daily'))
    await wrapper.get('[data-testid="daily-start"]').trigger('click')
    await flushPromises()
    await answer(wrapper, '99')
    const fb = wrapper.get('[data-testid="daily-feedback"]')
    expect(fb.text()).toContain('Not this one')
    expect(wrapper.text()).not.toContain('Why?')
    expect(wrapper.text()).not.toContain('You added wrong')
    expect(wrapper.text()).not.toContain('because')
    await fb.get('button').trigger('click')
    await flushPromises()
    expect(wrapper.get('[data-testid="daily-header"]').text()).toContain('2/8')
  })

  it('resumes a running challenge where it was left (same questions, answered ones skipped)', async () => {
    playApi({
      status: { state: 'in_progress', challenge_id: 'dc1', answered: 3, expires_at: FUTURE(600_000) },
      start: { body: session({ resumed: true }) },
      review: { challenge_id: 'dc1', finished: false, questions: [reviewQ(0, true), reviewQ(1, false), reviewQ(2, true), ...[3, 4, 5, 6, 7].map((i) => reviewQ(i, null))] },
    })
    ;({ wrapper } = await mountAt('/daily'))
    expect(wrapper.find('[data-testid="daily-start"]').exists()).toBe(false)
    expect(wrapper.get('[data-testid="daily-header"]').text()).toContain('4/8')
    expect(wrapper.findAll('.dot.ok')).toHaveLength(2)
    expect(wrapper.findAll('.dot.bad')).toHaveLength(1)
  })
})

// ---------------------------------------------------------------- result
describe('DailyView: result', () => {
  async function playAll(w: VueWrapper, rightCount: number) {
    await w.get('[data-testid="daily-start"]').trigger('click')
    await flushPromises()
    for (let i = 0; i < 8; i++) {
      await answer(w, i < rightCount ? String(i + 1) : '99')
      await w.get('[data-testid="daily-feedback"] button').trigger('click')
      await flushPromises()
    }
  }

  it('7/8: celebration, +50 XP split into 30 + 20 bonus, streak and milestone, review with diagnoses', async () => {
    playApi({
      review: {
        challenge_id: 'dc1',
        finished: true,
        questions: [...[0, 1, 2, 3, 4, 5, 6].map((i) => reviewQ(i, true)), reviewQ(7, false, { diagnosis: { code: 'carry', message: L('You forgot to carry') }, explanation: L('7 + 1 = 8') })],
      },
    })
    ;({ wrapper } = await mountAt('/daily', { xp: 1200, level: 4, daily_challenge_pending: true }))
    await playAll(wrapper, 7)
    expect(calls.some((c) => c.path === '/daily-challenge/dc1/finish' && c.method === 'POST')).toBe(true)
    const res = wrapper.get('[data-testid="daily-result"]')
    expect(res.attributes('data-mood')).toBe('bonus')
    expect(res.text()).toContain('Brilliant!')
    expect(res.get('[data-testid="daily-res-score"]').text()).toBe('7 / 8 correct')
    const xp = res.get('[data-testid="daily-xp"]')
    expect(xp.text()).toContain('+50 XP')
    expect(xp.text()).toContain('+30 XP for finishing')
    expect(xp.text()).toContain('+20 XP bonus for 7/8 or more')
    const streak = res.get('[data-testid="daily-streak"]')
    expect(streak.text()).toContain('5-day streak!')
    expect(streak.text()).toContain('Best: 9 days')
    expect(streak.text()).toContain('2 more days to a 7-day streak!')
    expect(res.find('.confetti').exists()).toBe(true)
    expect(res.get('[data-testid="streak-flame"]').classes()).toContain('pop')
    // review: the mistake with its diagnosis and explanation
    expect(res.findAll('.review-item')).toHaveLength(1)
    expect(res.get('.why-box').text()).toContain('You forgot to carry')
    expect(res.text()).toContain('Time: ')
    expect(res.get('[data-testid="daily-next-result"]').text()).toContain('Next challenge in')
    // the user's XP and the nav dot follow
    const auth = useAuthStore()
    expect(auth.user?.xp).toBe(1250)
    expect(auth.user?.daily_challenge_pending).toBe(false)
    expect(wrapper.find('[data-testid="daily-dot"]').exists()).toBe(false)
  })

  it('8/8 is a perfect day; level up and new daily badges are shown', async () => {
    playApi({
      finish: {
        correct_count: 8,
        level_up: true,
        level: 5,
        new_badges: [{ key: 'daily_3', icon: 'calendar', title: L('On a roll'), description: L(''), category: 'daily', earned_at: '2026-12-07T10:00:00Z', progress: null }],
      },
    })
    ;({ wrapper } = await mountAt('/daily'))
    await playAll(wrapper, 8)
    const res = wrapper.get('[data-testid="daily-result"]')
    expect(res.attributes('data-mood')).toBe('perfect')
    expect(res.text()).toContain('Perfect day!')
    expect(res.text()).toContain('Level up! Level 5')
    expect(res.text()).toContain('On a roll')
    expect(res.find('.new-badges .art-calendar').exists()).toBe(true)
    expect(res.text()).toContain('No mistakes at all. Brilliant!')
  })

  it('under 7: +30 XP and how to get the bonus next time', async () => {
    playApi({ finish: { correct_count: 4, xp_gained: 30 } })
    ;({ wrapper } = await mountAt('/daily'))
    await playAll(wrapper, 4)
    const res = wrapper.get('[data-testid="daily-result"]')
    expect(res.attributes('data-mood')).toBe('done')
    expect(res.text()).toContain('Challenge complete!')
    const xp = res.get('[data-testid="daily-xp"]')
    expect(xp.text()).toContain('+30 XP')
    expect(xp.text()).toContain('Get 7/8 next time for +20 XP more')
  })

  it('coming back after finishing shows today\'s result (no confetti) and the review', async () => {
    playApi({
      status: { state: 'done', challenge_id: 'dc1', answered: 8, correct_count: 6, completed: true, xp_gained: 30, streak: { current: 2, best: 2 } },
      review: { challenge_id: 'dc1', finished: true, questions: [reviewQ(0, false, { diagnosis: { code: 'x', message: L('Look again') } })] },
    })
    ;({ wrapper } = await mountAt('/daily'))
    expect(calls.some((c) => c.path === '/daily-challenge/start')).toBe(false)
    const res = wrapper.get('[data-testid="daily-result"]')
    expect(res.get('[data-testid="daily-res-score"]').text()).toBe('6 / 8 correct')
    expect(res.find('.confetti').exists()).toBe(false)
    expect(res.get('[data-testid="daily-streak"]').text()).toContain('2-day streak!')
    expect(res.text()).toContain('1 more day to a 3-day streak!')
    expect(res.get('.why-box').text()).toContain('Look again')
  })

  it('a challenge finished with no answers: no XP, kind words', async () => {
    playApi({ status: { state: 'done', challenge_id: 'dc1', completed: false, expired: true, xp_gained: 0, streak: { current: 0, best: 4 } } })
    ;({ wrapper } = await mountAt('/daily'))
    const res = wrapper.get('[data-testid="daily-result"]')
    expect(res.attributes('data-mood')).toBe('empty')
    expect(res.find('[data-testid="daily-xp"]').exists()).toBe(false)
    expect(res.text()).toContain('No answers, no XP this time.')
    expect(res.text()).toContain('Time ran out.')
  })
})

// ---------------------------------------------------------------- errors
describe('daily challenge errors', () => {
  it('the client knows daily_done and daily_expired', async () => {
    stubApi((_m, p) => (p === '/daily-challenge/start' ? { status: 409, body: { error: 'daily_done', message: 'done' } } : p === '/daily-challenge/x/answer' ? { status: 409, body: { error: 'daily_expired', message: 'late' } } : undefined))
    await expect(api.startDaily()).rejects.toMatchObject({ code: 'daily_done', status: 409 })
    await expect(api.dailyAnswer('x', { question_id: 'q', answer: '1' })).rejects.toMatchObject({ code: 'daily_expired' })
    expect(errorKey(new ApiError('daily_done', 409))).toBe('errors.daily_done')
  })

  it('every locale translates them, and every daily string', () => {
    for (const loc of ['en', 'es', 'eu', 'ca', 'gl'] as Locale[]) {
      expect(MSGS[loc].errors.daily_done, loc).toBeTruthy()
      expect(MSGS[loc].errors.daily_expired, loc).toBeTruthy()
      expect(MSGS[loc].nav.dailyPending, loc).toBeTruthy()
      expect(Object.keys(MSGS[loc].daily).sort(), loc).toEqual(Object.keys(MSGS.en.daily).sort())
      for (const [k, v] of Object.entries(MSGS[loc].daily)) expect(String(v).trim(), `${loc}.daily.${k}`).not.toBe('')
    }
    // the play screen header in Spanish
    applyLocale('es')
    expect(i18n.global.t('daily.header', { n: 3, total: 8 })).toBe('Reto diario — pregunta 3 de 8')
    applyLocale('en')
  })

  it('daily_done on start: shows today\'s result instead', async () => {
    let n = 0
    stubApi((_m, p) => {
      if (p === '/daily-challenge') return { body: n++ === 0 ? status() : status({ state: 'done', challenge_id: 'dc1', completed: true, correct_count: 5, xp_gained: 30 }) }
      if (p === '/daily-challenge/start') return { status: 409, body: { error: 'daily_done', message: 'done' } }
      if (p === '/daily-challenge/dc1/review') return { body: { questions: [] } }
      return undefined
    })
    ;({ wrapper } = await mountAt('/daily'))
    await wrapper.get('[data-testid="daily-start"]').trigger('click')
    await flushPromises()
    expect(wrapper.get('[data-testid="daily-res-score"]').text()).toBe('5 / 8 correct')
  })

  it('daily_expired on an answer finishes the challenge', async () => {
    playApi({ answer: () => ({ status: 409, body: { error: 'daily_expired', message: 'late' } }), finish: { expired: true, correct_count: 0, completed: false, xp_gained: 0, streak: { current: 0, best: 9 } } })
    ;({ wrapper } = await mountAt('/daily'))
    await wrapper.get('[data-testid="daily-start"]').trigger('click')
    await flushPromises()
    await answer(wrapper, '1')
    expect(calls.some((c) => c.path === '/daily-challenge/dc1/finish')).toBe(true)
    expect(wrapper.get('[data-testid="daily-result"]').text()).toContain('Time ran out.')
  })

  it('the clock running out finishes the challenge', async () => {
    vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'] })
    vi.setSystemTime(new Date('2026-12-07T10:00:00Z'))
    playApi({ start: { body: session({ expires_at: new Date(Date.parse('2026-12-07T10:00:05Z')).toISOString() }) }, finish: { expired: true } })
    ;({ wrapper } = await mountAt('/daily'))
    await wrapper.get('[data-testid="daily-start"]').trigger('click')
    await flushPromises()
    vi.advanceTimersByTime(6000)
    await flushPromises()
    expect(calls.some((c) => c.path === '/daily-challenge/dc1/finish')).toBe(true)
  })

  it('a failed status load shows the error with a retry', async () => {
    stubApi((_m, p) => (p === '/daily-challenge' ? { status: 429, body: { error: 'rate_limited', message: 'x' } } : undefined))
    ;({ wrapper } = await mountAt('/daily'))
    expect(wrapper.get('[data-testid="daily-error"]').text()).toBe(en.errors.rate_limited)
  })

  it('a refused answer keeps the question and shows the error', async () => {
    playApi({ answer: () => ({ status: 500, body: { error: 'internal', message: 'x' } }) })
    ;({ wrapper } = await mountAt('/daily'))
    await wrapper.get('[data-testid="daily-start"]').trigger('click')
    await flushPromises()
    await answer(wrapper, '1')
    expect(wrapper.find('[data-testid="daily-feedback"]').exists()).toBe(false)
    expect(wrapper.text()).toContain(en.errors.internal)
  })
})

// ---------------------------------------------------------------- badges
describe('daily badges', () => {
  it('draws the calendar icon (by icon and by category)', () => {
    expect(badgeArt('calendar')).toBe('calendar')
    expect(badgeArt('unknown', 'daily')).toBe('calendar')
    const w = mount(BadgeIcon, { props: { icon: 'calendar', badgeKey: 'daily_7' } })
    expect(w.classes()).toContain('art-calendar')
    expect(w.find('.ribbon text').text()).toBe('7')
  })
  it('the countdown format matches the exam one', () => {
    expect(formatCountdown(5 * 3600_000 + 4 * 60_000 + 3000)).toBe('5:04:03')
  })
})

// ---------------------------------------------------------------- cycle 31: answer robustness
describe('DailyView: question index and question_mismatch (cycle 31)', () => {
  it('sends the question index; a 409 question_mismatch shows the server\'s current question, no error', async () => {
    const bodies: unknown[] = []
    playApi({
      answer: (b) => {
        bodies.push(b)
        return { status: 409, body: { error: 'question_mismatch', message: 'x', current_index: 2 } }
      },
      review: { challenge_id: 'dc1', finished: false, questions: [reviewQ(0, true), reviewQ(1, false), reviewQ(2, null)] },
    })
    ;({ wrapper } = await mountAt('/daily'))
    await wrapper.get('[data-testid="daily-start"]').trigger('click')
    await flushPromises()
    await answer(wrapper, '1')
    expect((bodies[0] as { question_index: number }).question_index).toBe(0)
    expect(wrapper.get('[data-testid="daily-header"]').text()).toContain('3/8')
    expect(wrapper.find('.alert').exists()).toBe(false)
    expect(wrapper.find('[data-testid="daily-feedback"]').exists()).toBe(false)
    expect(wrapper.findAll('.dot.bad')).toHaveLength(1)
  })

  it('a lost reply: the second try is refused as already answered, the result comes from the review', async () => {
    let n = 0
    playApi({
      answer: () => (++n === 1 ? { status: 400, body: { error: 'validation_error', message: 'already answered' } } : { status: 400, body: {} }),
      review: { challenge_id: 'dc1', finished: false, questions: [reviewQ(0, true), reviewQ(1, null)] },
    })
    ;({ wrapper } = await mountAt('/daily'))
    await wrapper.get('[data-testid="daily-start"]').trigger('click')
    await flushPromises()
    await answer(wrapper, '1')
    expect(wrapper.find('[data-testid="daily-feedback"]').exists()).toBe(true)
    expect(wrapper.find('.alert').exists()).toBe(false)
  })
})
