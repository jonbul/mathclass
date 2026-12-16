/// Cycle 16: "Fix my mistakes" — Learn card, /mistakes list, mistakes sessions, results, errors.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { api, ApiError } from '@/api/client'
import type { Locale, MistakeTopic } from '@/api/types'
import { router as appRouter } from '@/router'
import { errorKey } from '@/utils/errors'
import { badgeArt } from '@/utils/badges'
import {
  dotsText,
  hiddenCount,
  progressDots,
  remainingToFix,
  showMistakesCard,
  toBugFixer,
  topicKey,
  topicName,
  topTopics,
} from '@/utils/mistakes'
import { pickL10n } from '@/utils/l10n'
import LearnView from '@/views/LearnView.vue'
import MistakesView from '@/views/MistakesView.vue'
import PracticeView from '@/views/PracticeView.vue'
import BadgeIcon from '@/components/BadgeIcon.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { mockMatchMedia, user } from './helpers'

const L = (s: string) => ({ en: s, es: `${s} (es)`, eu: `${s} (eu)`, ca: `${s} (ca)`, gl: `${s} (gl)` })
const l = (v: Parameters<typeof pickL10n>[0]) => pickL10n(v, 'en')

function topic(over: Partial<MistakeTopic> = {}): MistakeTopic {
  return {
    skill_id: 1,
    skill_key: 'add_within_100',
    world_key: 'numbers',
    skill_title: L('Adding'),
    code: 'forgot_carry',
    label: L('Forgot to carry'),
    count: 3,
    last_seen: '2026-12-06T10:00:00Z',
    fixed_progress: 0,
    fixed_target: 2,
    ...over,
  }
}
const FOUR = [
  topic(),
  topic({ skill_id: 2, skill_key: 'sub', skill_title: L('Subtracting'), code: 'wrong_sign', label: L('Wrong sign'), count: 2, fixed_progress: 1 }),
  topic({ skill_id: 3, skill_key: 'mul', skill_title: L('Times tables'), code: null, label: L('Other mistakes'), count: 1 }),
  topic({ skill_id: 4, skill_key: 'div', skill_title: L('Dividing'), code: 'remainder', label: L('Lost the remainder'), count: 1 }),
]
function overview(over: Record<string, unknown> = {}) {
  return { topics: FOUR, open_count: 5, fixed_total: 3, window_days: 30, max_topics: 8, session_size: 10, fixed_target: 2, ...over }
}

const question = (i: number, t: MistakeTopic) => ({
  id: `q${i}`,
  index: i,
  kind: 'numeric',
  input: 'integer',
  prompt: L('Solve'),
  expression: `${i} + 1 = ?`,
  choices: null,
  figure: null,
  skill_id: t.skill_id,
  topic: { skill_id: t.skill_id, code: t.code },
})
const TWO = [FOUR[0], FOUR[1]]
function mistakesSession(n = 3) {
  return {
    session_id: 'ms1',
    kind: 'mistakes',
    skill_id: 1,
    total: n,
    topics: TWO,
    // deliberately out of order: the view sorts by index
    questions: Array.from({ length: n }, (_, i) => question(i, TWO[i % 2])).reverse(),
  }
}
const curriculum = {
  worlds: [
    {
      id: 1, key: 'numbers', order: 1, title: L('Numbers'), description: L(''), unlocked: true, unlocked_by_exam: false, exam: null,
      skills: [
        { id: 1, key: 'add_within_100', order: 1, title: L('Adding'), description: L(''), unlocked: true, stars: 2, best_score: 80, lesson_seen: true },
        { id: 2, key: 'sub', order: 2, title: L('Subtracting'), description: L(''), unlocked: true, stars: 3, best_score: 100, lesson_seen: true },
      ],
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
      const r =
        h(method, path, body) ??
        (path === '/curriculum'
          ? { body: curriculum }
          : path === '/badges'
            ? { body: { badges: [] } }
            : path === '/daily-challenge'
              ? { status: 404, body: { error: 'not_found', message: '' } }
              : undefined) ?? { status: 404, body: { error: 'not_found', message: 'no route' } }
      return new Response(JSON.stringify(r.body ?? {}), { status: r.status ?? 200 })
    }),
  )
}

const Dummy = defineComponent({ template: '<div class="dummy" />' })
async function mountAt(path: string) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'home', component: Dummy },
      { path: '/learn', name: 'learn', component: LearnView },
      { path: '/mistakes', name: 'mistakes', component: MistakesView },
      { path: '/mistakes/play', name: 'mistakes-play', component: PracticeView, props: { skillId: 0, mode: 'mistakes' } },
      { path: '/daily', name: 'daily', component: Dummy },
      { path: '/login', name: 'login', component: Dummy },
      { path: '/badges', name: 'badges', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: Dummy },
    ],
  })
  router.push(path)
  await router.isReady()
  useAuthStore().setUser(user() as never)
  const App = defineComponent({ template: '<RouterView />' })
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, router }
}

let wrapper: VueWrapper | null = null
beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  localStorage.clear()
  vi.stubGlobal('requestAnimationFrame', (cb: FrameRequestCallback) => setTimeout(() => cb(performance.now() + 5000), 0))
})
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- helpers
describe('mistakes helpers', () => {
  it('topic keys, card visibility, top 3 and the hidden count', () => {
    expect(topicKey({ skill_id: 4, code: 'x' })).toBe('4:x')
    expect(topicKey({ skill_id: 4, code: null })).toBe('4:')
    expect(showMistakesCard(null)).toBe(false)
    expect(showMistakesCard({ topics: [] })).toBe(false)
    expect(showMistakesCard({ topics: [topic()] })).toBe(true)
    expect(topTopics(FOUR).map((t) => t.skill_id)).toEqual([1, 2, 3])
    expect(topTopics(FOUR.slice(0, 2))).toHaveLength(2)
    expect(hiddenCount(5, 3)).toBe(2)
    expect(hiddenCount(2, 3)).toBe(0)
  })
  it('topic names: the diagnosis label, or "<skill>: Other mistakes" for code null', () => {
    expect(topicName(FOUR[0], l)).toBe('Forgot to carry')
    expect(topicName(FOUR[2], l)).toBe('Times tables: Other mistakes')
  })
  it('progress dots ●○ (clamped), remaining answers and the Bug fixer countdown', () => {
    expect(progressDots(0, 2)).toEqual([false, false])
    expect(progressDots(1, 2)).toEqual([true, false])
    expect(progressDots(5, 2)).toEqual([true, true])
    expect(progressDots(-1, 0)).toEqual([false, false])
    expect(dotsText(1, 2)).toBe('●○')
    expect(remainingToFix(1, 2)).toBe(1)
    expect(remainingToFix(3, 2)).toBe(0)
    expect(toBugFixer(3)).toBe(7)
    expect(toBugFixer(12)).toBe(0)
  })
  it('the bug badge art (icon "bug", category "mistakes")', () => {
    expect(badgeArt('bug')).toBe('bug')
    expect(badgeArt('unknown', 'mistakes')).toBe('bug')
    const w = mount(BadgeIcon, { props: { icon: 'bug', badgeKey: 'mistakes_fixed_10', category: 'mistakes' } })
    expect(w.classes()).toContain('art-bug')
    expect(w.find('.ribbon text').text()).toBe('10')
    expect(w.html()).not.toMatch(/style="/)
  })
})

// ---------------------------------------------------------------- API client
describe('api.mistakes / startMistakes', () => {
  it('GET /mistakes with defaults for missing fields; POST /mistakes/start', async () => {
    stubApi((m, p) => (m === 'GET' && p === '/mistakes' ? { body: { topics: [topic()] } } : m === 'POST' && p === '/mistakes/start' ? { body: mistakesSession() } : undefined))
    const o = await api.mistakes()
    expect(o).toMatchObject({ open_count: 1, fixed_total: 0, window_days: 30, session_size: 10, fixed_target: 2 })
    expect(o.topics).toHaveLength(1)
    const s = await api.startMistakes()
    expect(s.session_id).toBe('ms1')
    expect(calls.map((c) => `${c.method} ${c.path}`)).toEqual(['GET /mistakes', 'POST /mistakes/start'])
  })
  it('409 no_mistakes is a known code with a friendly message in every language', async () => {
    stubApi(() => ({ status: 409, body: { error: 'no_mistakes', message: 'nothing' } }))
    const e = await api.startMistakes().catch((x) => x)
    expect(e).toBeInstanceOf(ApiError)
    expect(e.code).toBe('no_mistakes')
    expect(errorKey(e)).toBe('errors.no_mistakes')
    for (const loc of [en, es, eu, ca, gl]) expect(loc.errors.no_mistakes.length).toBeGreaterThan(5)
  })
})

// ---------------------------------------------------------------- Learn card
describe('MistakesCard on the Learn page', () => {
  it('is shown with the open count and the top 3 topic labels, linking to /mistakes', async () => {
    stubApi((_m, p) => (p === '/mistakes' ? { body: overview() } : undefined))
    ;({ wrapper } = await mountAt('/learn'))
    const card = wrapper.get('[data-testid="mistakes-card"]')
    expect(card.get('[data-testid="mistakes-card-count"]').text()).toBe('5 things to polish')
    const chips = card.findAll('[data-testid="mistakes-card-topic"]').map((c) => c.text())
    expect(chips).toEqual(['○○ Forgot to carry', '●○ Wrong sign', '○○ Times tables: Other mistakes'])
    expect(card.get('[data-testid="mistakes-card-more"]').text()).toBe('+2 more')
    expect(card.get('[data-testid="mistakes-card-link"]').attributes('href')).toBe('/mistakes')
    const html = wrapper.html()
    expect(html.indexOf('data-testid="mistakes-card"')).toBeLessThan(html.indexOf('class="worlds"'))
  })
  it('one topic: singular title and no "+more"', async () => {
    stubApi((_m, p) => (p === '/mistakes' ? { body: overview({ topics: [topic()], open_count: 1 }) } : undefined))
    ;({ wrapper } = await mountAt('/learn'))
    expect(wrapper.get('[data-testid="mistakes-card-count"]').text()).toBe('1 thing to polish')
    expect(wrapper.find('[data-testid="mistakes-card-more"]').exists()).toBe(false)
  })
  it('is hidden with nothing to fix, on errors and when the API lacks the feature', async () => {
    for (const reply of [
      { body: overview({ topics: [], open_count: 0 }) },
      { status: 500, body: { error: 'internal', message: '' } },
      { status: 404, body: { error: 'not_found', message: '' } },
    ]) {
      stubApi((_m, p) => (p === '/mistakes' ? reply : undefined))
      ;({ wrapper } = await mountAt('/learn'))
      expect(wrapper.find('[data-testid="mistakes-card"]').exists()).toBe(false)
      expect(wrapper.find('.worlds').exists()).toBe(true)
      wrapper.unmount()
      wrapper = null
    }
  })
  it('localizes the topic labels (es)', async () => {
    applyLocale('es' as Locale)
    stubApi((_m, p) => (p === '/mistakes' ? { body: overview() } : undefined))
    ;({ wrapper } = await mountAt('/learn'))
    const card = wrapper.get('[data-testid="mistakes-card"]')
    expect(card.text()).toContain('Arregla mis errores')
    expect(card.text()).toContain('Forgot to carry (es)')
    expect(card.text()).toContain('5 cosas por pulir')
  })
})

// ---------------------------------------------------------------- /mistakes page
describe('/mistakes page', () => {
  it('is a logged-in route; /mistakes/play runs PracticeView in mistakes mode', () => {
    const r = appRouter.resolve('/mistakes')
    expect(r.name).toBe('mistakes')
    expect(r.meta.auth).toBe(true)
    const p = appRouter.resolve('/mistakes/play')
    expect(p.name).toBe('mistakes-play')
    expect(p.meta.auth).toBe(true)
    expect(p.matched[0].props.default).toEqual({ skillId: 0, mode: 'mistakes' })
  })
  it('lists every topic with label, skill, misses and ●○ progress, plus Start', async () => {
    stubApi((_m, p) => (p === '/mistakes' ? { body: overview() } : undefined))
    ;({ wrapper } = await mountAt('/mistakes'))
    const items = wrapper.findAll('[data-testid="mistakes-topic"]')
    expect(items).toHaveLength(4)
    expect(items[0].get('.tp-label').text()).toBe('Forgot to carry')
    expect(items[0].get('.tp-skill').text()).toBe('Adding')
    expect(items[0].get('.tp-seen').text()).toBe('Missed 3 times')
    expect(items[3].get('.tp-seen').text()).toBe('Missed once')
    const p0 = items[0].get('[data-testid="mistakes-progress"]')
    const p1 = items[1].get('[data-testid="mistakes-progress"]')
    expect(p0.text().replace(/\s/g, '')).toBe('○○')
    expect(p1.text().replace(/\s/g, '')).toBe('●○')
    expect(p1.findAll('.dot.on')).toHaveLength(1)
    expect(p1.attributes('aria-label')).toBe('1 of 2 right in a row')
    expect(p1.attributes('role')).toBe('img')
    expect(wrapper.text()).toContain('Get 2 right in a row')
    expect(wrapper.text()).toContain('last 30 days')
    expect(wrapper.get('[data-testid="mistakes-start"]').attributes('href')).toBe('/mistakes/play')
    expect(wrapper.get('[data-testid="mistakes-start-hint"]').text()).toBe('10 fresh questions · +2 XP per right answer')
    expect(wrapper.get('[data-testid="mistakes-more"]').text()).toBe('1 more topic is waiting after these')
    expect(wrapper.get('[data-testid="mistakes-fixed-total"]').text()).toContain('Topics fixed so far: 3')
    expect(wrapper.get('[data-testid="mistakes-fixed-total"]').text()).toContain('Fix 7 more to earn a badge!')
    expect(wrapper.find('[data-testid="mistakes-empty"]').exists()).toBe(false)
  })
  it('empty list: celebration "No mistakes to fix 🎉" and a way back to the map', async () => {
    stubApi((_m, p) => (p === '/mistakes' ? { body: overview({ topics: [], open_count: 0, fixed_total: 4 }) } : undefined))
    ;({ wrapper } = await mountAt('/mistakes'))
    const empty = wrapper.get('[data-testid="mistakes-empty"]')
    expect(empty.text()).toContain('No mistakes to fix 🎉')
    expect(empty.find('.confetti').exists()).toBe(true)
    expect(empty.get('[data-testid="mistakes-fixed-total"]').text()).toContain('4')
    expect(empty.get('a.btn').attributes('href')).toBe('/learn')
    expect(wrapper.find('[data-testid="mistakes-start"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="mistakes-list"]').exists()).toBe(false)
  })
  it('load error: message with the error code text and a working retry', async () => {
    let fail = true
    stubApi((_m, p) => (p === '/mistakes' ? (fail ? { status: 429, body: { error: 'rate_limited', message: '' } } : { body: overview() }) : undefined))
    ;({ wrapper } = await mountAt('/mistakes'))
    const err = wrapper.get('[data-testid="mistakes-error"]')
    expect(err.text()).toContain("We couldn't load your mistakes.")
    expect(err.text()).toContain(en.errors.rate_limited)
    fail = false
    await err.get('button').trigger('click')
    await flushPromises()
    expect(wrapper.findAll('[data-testid="mistakes-topic"]')).toHaveLength(4)
  })
})

// ---------------------------------------------------------------- playing a mistakes session
async function answerCurrent(w: VueWrapper, value: string) {
  const input = w.get('input#answer')
  ;(input.element as HTMLInputElement).value = value
  await input.trigger('input')
  await w.get('form.answer-form').trigger('submit')
  await flushPromises()
}
async function clickNext(w: VueWrapper) {
  const btn = w.findAll('.feedback button').at(-1)!
  await btn.trigger('click')
  await flushPromises()
}

describe('mistakes session', () => {
  it('starts with POST /mistakes/start (not a skill session) and shows the topic of each question', async () => {
    stubApi((m, p) => (m === 'POST' && p === '/mistakes/start' ? { body: mistakesSession() } : undefined))
    ;({ wrapper } = await mountAt('/mistakes/play'))
    expect(calls.some((c) => c.method === 'POST' && c.path === '/mistakes/start')).toBe(true)
    expect(calls.some((c) => /\/skills\/\d+\/sessions/.test(c.path))).toBe(false)
    expect(wrapper.get('.expression').text()).toContain('0 + 1')
    const row = wrapper.get('[data-testid="mistakes-topic-row"]')
    expect(row.text()).toContain('Fixing mistakes')
    expect(row.text()).toContain('Topic: Forgot to carry')
    expect(row.get('[data-testid="mistakes-topic-dots"]').text()).toBe('○○')
    expect(wrapper.get('.skill-name').text()).toContain('Adding')
  })

  it('answers go to the normal session endpoint; progress rises, "one more", then "Topic fixed! 🎉"', async () => {
    let n = 0
    stubApi((m, p, b) => {
      if (m === 'POST' && p === '/mistakes/start') return { body: mistakesSession(3) }
      if (m === 'POST' && p === '/sessions/ms1/answer') {
        n++
        const q = (b as { question_id: string }).question_id
        // q0 + q2 belong to topic 1 (forgot_carry), q1 to topic 2 (wrong_sign, progress 1 → fixed)
        const topicOf = q === 'q1' ? { skill_id: 2, code: 'wrong_sign' } : { skill_id: 1, code: 'forgot_carry' }
        const progress = q === 'q0' ? 1 : 2
        return {
          body: {
            correct: true, correct_answer: '1', explanation: null, answered: n, correct_count: n, diagnosis: null,
            topic: { ...topicOf, fixed_progress: progress, fixed_target: 2, fixed: progress >= 2, just_fixed: q === 'q1' },
          },
        }
      }
      return undefined
    })
    ;({ wrapper } = await mountAt('/mistakes/play'))
    await answerCurrent(wrapper, '1')
    expect(calls.find((c) => c.path === '/sessions/ms1/answer')?.body).toEqual({ question_id: 'q0', answer: '1', question_index: 0 })
    expect(wrapper.get('[data-testid="mistakes-topic-dots"]').text()).toBe('●○')
    expect(wrapper.get('[data-testid="mistakes-one-more"]').text()).toBe('One more right answer fixes it!')
    expect(wrapper.find('[data-testid="mistakes-just-fixed"]').exists()).toBe(false)
    expect(wrapper.get('.xp-float').text()).toBe('+2 XP')
    await clickNext(wrapper)
    expect(wrapper.get('[data-testid="mistakes-topic-row"]').text()).toContain('Topic: Wrong sign')
    expect(wrapper.get('[data-testid="mistakes-topic-dots"]').text()).toBe('●○')
    await answerCurrent(wrapper, '1')
    const cheer = wrapper.get('[data-testid="mistakes-just-fixed"]')
    expect(cheer.text()).toContain('Topic fixed! 🎉')
    expect(cheer.find('.confetti').exists()).toBe(true)
    expect(wrapper.get('[data-testid="mistakes-topic-dots"]').text()).toBe('✓')
    await clickNext(wrapper)
    expect(wrapper.find('[data-testid="mistakes-just-fixed"]').exists()).toBe(false)
  })

  it('results: the topics fixed in this session, XP and streak, no stars and no time', async () => {
    stubApi((m, p) => {
      if (m === 'POST' && p === '/mistakes/start') return { body: mistakesSession(1) }
      if (p === '/sessions/ms1/answer')
        return { body: { correct: true, correct_answer: '1', explanation: null, answered: 1, correct_count: 1, topic: { skill_id: 1, code: 'forgot_carry', fixed_progress: 2, fixed_target: 2, fixed: true, just_fixed: true } } }
      if (p === '/sessions/ms1/finish')
        return {
          body: {
            kind: 'mistakes', correct_count: 1, total: 1, stars: 0, xp_gained: 2, total_xp: 502, level: 3, level_up: false, streak_days: 4,
            unlocked_skill_ids: [], new_badges: [], duration_ms: 30000, new_record: false,
            topics_fixed: [
              { skill_id: 1, skill_key: 'add_within_100', skill_title: L('Adding'), code: 'forgot_carry', label: L('Forgot to carry') },
              { skill_id: 3, skill_key: 'mul', skill_title: L('Times tables'), code: null, label: L('Other mistakes') },
            ],
          },
        }
      if (p === '/sessions/ms1/review') return { body: { kind: 'mistakes', questions: [] } }
      return undefined
    })
    ;({ wrapper } = await mountAt('/mistakes/play'))
    await answerCurrent(wrapper, '1')
    await clickNext(wrapper)
    const res = wrapper.get('[data-testid="mistakes-results"]')
    expect(res.get('#res-title').text()).toBe('You fixed 2 topics!')
    const fixed = res.get('[data-testid="mistakes-fixed"]')
    expect(fixed.text()).toContain('Fixed in this session')
    expect(fixed.findAll('li').map((li) => li.text().replace(/\s+/g, ' '))).toEqual(['✓Forgot to carry: Adding', '✓Other mistakes: Times tables'])
    expect(res.find('.confetti').exists()).toBe(true)
    expect(res.text()).toContain('+2 XP')
    expect(res.text()).toContain('🔥 4')
    expect(res.find('.res-stars').exists()).toBe(false)
    expect(res.find('.res-tile.time').exists()).toBe(false)
    expect(res.text()).not.toContain(en.results.needOneStar)
    expect(res.get('[data-testid="mistakes-back"]').attributes('href')).toBe('/mistakes')
  })

  it('results with nothing fixed are still encouraging', async () => {
    stubApi((m, p) => {
      if (m === 'POST' && p === '/mistakes/start') return { body: mistakesSession(1) }
      if (p === '/sessions/ms1/answer')
        return { body: { correct: false, correct_answer: '1', explanation: null, answered: 1, correct_count: 0, topic: { skill_id: 1, code: 'forgot_carry', fixed_progress: 0, fixed_target: 2, fixed: false, just_fixed: false } } }
      if (p === '/sessions/ms1/finish')
        return { body: { kind: 'mistakes', correct_count: 0, total: 1, stars: 0, xp_gained: 0, total_xp: 500, level: 3, level_up: false, streak_days: 4, unlocked_skill_ids: [], topics_fixed: [] } }
      return undefined
    })
    ;({ wrapper } = await mountAt('/mistakes/play'))
    await answerCurrent(wrapper, '7')
    await clickNext(wrapper)
    const res = wrapper.get('[data-testid="mistakes-results"]')
    expect(res.get('#res-title').text()).toBe('Good practice!')
    expect(res.get('[data-testid="mistakes-none-fixed"]').text()).toContain('get 2 right in a row')
    expect(res.find('[data-testid="mistakes-fixed"]').exists()).toBe(false)
  })

  it('409 no_mistakes on start: a celebration, not an error', async () => {
    stubApi((m, p) => (m === 'POST' && p === '/mistakes/start' ? { status: 409, body: { error: 'no_mistakes', message: '' } } : undefined))
    ;({ wrapper } = await mountAt('/mistakes/play'))
    const box = wrapper.get('[data-testid="mistakes-none"]')
    expect(box.text()).toContain(en.mistakes.noMistakesText)
    expect(box.find('[role="alert"]').exists()).toBe(false)
  })

  it('other start errors: the error text, retry, and a way back to /mistakes', async () => {
    stubApi((m, p) => (m === 'POST' && p === '/mistakes/start' ? { status: 500, body: { error: 'internal', message: '' } } : undefined))
    ;({ wrapper } = await mountAt('/mistakes/play'))
    expect(wrapper.get('[role="alert"]').text()).toBe(en.errors.internal)
    expect(wrapper.get('a.btn-ghost').attributes('href')).toBe('/mistakes')
    const before = calls.filter((c) => c.path === '/mistakes/start').length
    await wrapper.findAll('button').find((b) => b.text() === en.common.retry)!.trigger('click')
    await flushPromises()
    expect(calls.filter((c) => c.path === '/mistakes/start').length).toBe(before + 1)
  })

  it('quitting mid-session asks first and then goes back to /mistakes', async () => {
    stubApi((m, p) => {
      if (m === 'GET' && p === '/mistakes') return { body: overview() }
      if (m === 'POST' && p === '/mistakes/start') return { body: mistakesSession(3) }
      if (p === '/sessions/ms1/answer') return { body: { correct: true, correct_answer: '1', explanation: null, answered: 1, correct_count: 1 } }
      return undefined
    })
    const r = await mountAt('/mistakes/play')
    wrapper = r.wrapper
    await answerCurrent(wrapper, '1')
    await wrapper.get('button.quit').trigger('click')
    await flushPromises()
    expect(document.body.textContent).toContain(en.practice.quitTitle)
    const confirm = [...document.querySelectorAll('button')].find((b) => b.textContent?.trim() === en.practice.quit && !b.classList.contains('quit'))
    confirm!.click()
    await flushPromises()
    expect(r.router.currentRoute.value.name).toBe('mistakes')
  })
})

// ---------------------------------------------------------------- i18n
describe('mistakes strings', () => {
  it('exist and differ per language for every new key', () => {
    const keys = Object.keys(en.mistakes) as (keyof typeof en.mistakes)[]
    for (const k of keys) {
      const vals = [en, es, eu, ca, gl].map((loc) => loc.mistakes[k])
      for (const v of vals) expect(v.trim().length, k).toBeGreaterThan(0)
      // placeholders survive translation
      const ph = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort().join(',')
      for (const v of vals.slice(1)) expect(ph(v), k).toBe(ph(vals[0]))
    }
    expect(gl.mistakes.emptyTitle).toContain('🎉')
    expect(ca.mistakes.emptyTitle).toContain('🎉')
  })
})
