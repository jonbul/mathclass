import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { normalizeLesson, shouldAutoOpenLesson } from '@/stores/lessons'
import { api } from '@/api/client'
import { router as appRouter } from '@/router'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { mistakesOf, wrongStreak, STUCK_AFTER } from '@/utils/review'
import { playTargetSkillId, scrollTargetSkillId } from '@/utils/worlds'
import { effectiveCounts } from '@/utils/suggestions'
import { localizePercent, parseMath, spokenMath } from '@/utils/math'
import LessonContent from '@/components/LessonContent.vue'
import LearnView from '@/views/LearnView.vue'
import LessonView from '@/views/LessonView.vue'
import PracticeView from '@/views/PracticeView.vue'
import ClaudeView from '@/views/ClaudeView.vue'
import type { Lesson, Locale } from '@/api/types'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const L = (s: string) => ({ en: s, es: `${s} (es)`, eu: `${s} (eu)`, ca: `${s} (ca)`, gl: `${s} (gl)` })
const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })

function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/learn', name: 'learn', component: LearnView },
      { path: '/claude', component: ClaudeView },
      { path: '/badges', component: Dummy },
      { path: '/login', name: 'login', component: Dummy },
      {
        path: '/lesson/:skillId(\\d+)',
        name: 'lesson',
        component: LessonView,
        props: (r) => ({ skillId: Number(r.params.skillId) }),
      },
      {
        path: '/practice/:skillId(\\d+)',
        name: 'practice',
        component: PracticeView,
        props: (r) => ({ skillId: Number(r.params.skillId) }),
      },
    ],
  })
}

async function mountAt(path: string, routes: Route[], u: Record<string, unknown> = {}) {
  const calls = routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = makeRouter()
  router.push(path)
  await router.isReady()
  useAuthStore().setUser(user(u) as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, calls, router }
}

const LESSON: Lesson = {
  skill_id: 8,
  title: L('Adding with carrying'),
  intro: L('Add the ones first, then the tens.'),
  steps: [L('Add the ones.'), L('Carry 1 ten if the ones make 10 or more.'), L('Add the tens.')],
  example: {
    prompt: L('Work it out'),
    expression: '47 + 38 = ?',
    steps: [
      { text: L('Ones: 7 + 8 = 15. Write 5, carry 1.'), expression: '7 + 8 = 15' },
      { text: L('Tens: 4 + 3 + 1 = 8.'), expression: null },
      { text: L('Half of it is 1/2.'), expression: '3/4 + 1/4 = 1' },
    ],
    answer: '85',
  },
  tips: [L('Line the digits up.')],
  common_mistakes: [L('Forgetting the carried 1.')],
}

function curriculum(over: Record<string, unknown>[] = []) {
  const skills = [
    { id: 7, key: 'a', order: 1, title: L('Alpha'), description: L(''), unlocked: true, stars: 2, best_score: 9, lesson_seen: true },
    { id: 8, key: 'b', order: 2, title: L('Beta'), description: L(''), unlocked: true, stars: 1, best_score: 6, lesson_seen: true },
    { id: 9, key: 'c', order: 3, title: L('Gamma'), description: L(''), unlocked: false, stars: 0, best_score: 0, lesson_seen: false },
  ].map((s, i) => ({ ...s, ...(over[i] ?? {}) }))
  return { worlds: [{ id: 1, key: 'numbers', order: 1, title: L('W'), description: L(''), unlocked: true, skills }] }
}

const q = (i: number) => ({ id: `q${i}`, index: i, kind: 'numeric', input: 'integer', prompt: L('Solve'), expression: `4${i} + 38 = ?`, choices: null })
const wrong = (over: Record<string, unknown> = {}) => ({
  correct: false,
  correct_answer: '85',
  explanation: L('47 + 38 = 85'),
  answered: 1,
  correct_count: 0,
  diagnosis: { code: 'forgot_carry', message: L('7 + 8 = 15: carry the 1. So it is 85, not 75.') },
  ...over,
})
const FINISH = { correct_count: 0, total: 4, stars: 0, xp_gained: 0, total_xp: 0, level: 1, level_up: false, streak_days: 1, unlocked_skill_ids: [], new_badges: [] }

function practiceRoutes(opts: { cur?: unknown; answers?: unknown[]; review?: Route; total?: number } = {}): Route[] {
  const total = opts.total ?? 4
  let n = 0
  const answers = opts.answers ?? [wrong()]
  return [
    { path: '/curriculum', body: opts.cur ?? curriculum() },
    { path: '/badges', body: { badges: [] } },
    { path: '/skills/8/lesson', body: LESSON },
    { method: 'POST', path: '/skills/8/lesson/seen', body: { skill_id: 8, lesson_seen: true } },
    {
      method: 'POST',
      path: '/skills/8/sessions',
      body: { session_id: 's1', skill_id: 8, total, questions: Array.from({ length: total }, (_, i) => q(i)) },
    },
    {
      method: 'POST',
      path: '/sessions/s1/answer',
      get body() {
        return answers[Math.min(n++, answers.length - 1)]
      },
    } as Route,
    { method: 'POST', path: '/sessions/s1/finish', body: { ...FINISH, total } },
    opts.review ?? { path: '/sessions/s1/review', status: 404, body: { error: 'not_found' } },
  ]
}

async function answer(w: ReturnType<typeof mount>, value: string) {
  await w.find('input#answer').setValue(value)
  await w.find('form.answer-form').trigger('submit')
  await flushPromises()
}
async function next(w: ReturnType<typeof mount>) {
  await w.find('.feedback button.btn-lg').trigger('click')
  await flushPromises()
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '')
  }
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.removeAttribute('open')
  }
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- pure helpers
describe('review helpers', () => {
  it('wrongStreak counts the trailing run of wrong answers', () => {
    expect(wrongStreak([])).toBe(0)
    expect(wrongStreak([true, false, false])).toBe(2)
    expect(wrongStreak([false, false, false])).toBe(3)
    expect(wrongStreak([false, false, false, true])).toBe(0)
    expect(STUCK_AFTER).toBe(3)
  })
  it('mistakesOf keeps only wrong answers (not unanswered), in index order', () => {
    const base = { expression: 'x', your_answer: '1', correct_answer: '2', explanation: null }
    const list = mistakesOf([
      { ...base, id: 'b', index: 2, correct: false },
      { ...base, id: 'c', index: 1, correct: true },
      { ...base, id: 'a', index: 0, correct: false },
      { ...base, id: 'd', index: 3, correct: null, your_answer: null },
    ])
    expect(list.map((x) => x.id)).toEqual(['a', 'b'])
  })
})

describe('lesson helpers', () => {
  it('auto-opens only when lesson_seen is explicitly false and not seen in this page load', () => {
    expect(shouldAutoOpenLesson({ lesson_seen: false }, false)).toBe(true)
    expect(shouldAutoOpenLesson({ lesson_seen: false }, true)).toBe(false)
    expect(shouldAutoOpenLesson({ lesson_seen: true }, false)).toBe(false)
    expect(shouldAutoOpenLesson({}, false)).toBe(false) // older API
    expect(shouldAutoOpenLesson(null, false)).toBe(false)
  })
  it('normalizeLesson fills missing parts', () => {
    const l = normalizeLesson({ title: L('T') } as Partial<Lesson>, 3)
    expect(l.skill_id).toBe(3)
    expect(l.steps).toEqual([])
    expect(l.example).toEqual({ prompt: null, expression: '', figure: null, steps: [], answer: '' })
    expect(l.tips).toEqual([])
    expect(l.common_mistakes).toEqual([])
  })
  it('the app router has /lesson/:skillId (auth)', () => {
    const r = appRouter.resolve('/lesson/5')
    expect(r.name).toBe('lesson')
    expect(r.meta.auth).toBe(true)
  })
})

describe('client: lesson / review endpoints', () => {
  it('calls the documented paths', async () => {
    const calls = routeFetch([
      { path: '/skills/8/lesson', body: LESSON },
      { method: 'POST', path: '/skills/8/lesson/seen', body: { skill_id: 8, lesson_seen: true } },
      { path: '/sessions/s1/review', body: { session_id: 's1', questions: [{ expression: '1', correct: true }] } },
    ])
    expect((await api.lesson(8)).example.answer).toBe('85')
    await api.lessonSeen(8)
    expect((await api.review('s1')).questions).toHaveLength(1)
    expect(calls.map((c) => [c.method, c.path])).toEqual([
      ['GET', '/skills/8/lesson'],
      ['POST', '/skills/8/lesson/seen'],
      ['GET', '/sessions/s1/review'],
    ])
  })
})

// ---------------------------------------------------------------- QA round 1 (math notation)
describe('localizePercent never re-localizes "% N" (QA #2)', () => {
  const NB = '\u00a0'
  it('keeps Basque text that is already in "% N" form', () => {
    expect(localizePercent('% 30 % 10 bider 3 da', 'eu')).toBe('% 30 % 10 bider 3 da')
    expect(localizePercent(`%${NB}30 %${NB}10 bider 3 da`, 'eu')).toBe(`%${NB}30 %${NB}10 bider 3 da`)
    expect(localizePercent('% 25 + 10%', 'eu')).toBe(`% 25 + %${NB}10`)
    expect(localizePercent('% −5 %', 'eu')).toBe('% −5 %')
  })
  it('still converts plain "N%" in every locale', () => {
    expect(localizePercent('30% of 10', 'en')).toBe('30% of 10')
    expect(localizePercent('30 % of 10', 'en')).toBe('30% of 10')
    expect(localizePercent('el 30% de 10', 'es')).toBe(`el 30${NB}% de 10`)
    expect(localizePercent('el 2,5% de 10', 'ca')).toBe(`el 2,5${NB}% de 10`)
    expect(localizePercent('o 30% de 10', 'gl')).toBe(`o 30${NB}% de 10`)
    expect(localizePercent('10%ren 30', 'eu')).toBe(`%${NB}10ren 30`)
    expect(localizePercent('5-10%', 'es')).toBe(`5-10${NB}%`)
  })
  it.each<Locale>(['eu', 'es', 'ca', 'gl', 'en'])('is idempotent on mixed strings (%s)', (loc) => {
    for (const s of ['% 30 % 10 bider 3 da', '30% of 10 = 3', '12,5 % + 7.5% = 20 %', `%${NB}40 eta 40${NB}%`, '−20% → 80 €']) {
      const once = localizePercent(s, loc)
      expect(localizePercent(once, loc)).toBe(once)
    }
  })
})

describe('parseMath: single-letter power bases (QA #3)', () => {
  const t = (k: string, p: Record<string, string>) => i18n.global.t(k, p)
  it('renders n^1, n^0, x^2 as powers', () => {
    expect(parseMath('n^1 = n, and n^0 = 1')).toEqual([
      { type: 'pow', base: 'n', exp: '1' },
      { type: 'text', text: ' = n, and ' },
      { type: 'pow', base: 'n', exp: '0' },
      { type: 'text', text: ' = 1' },
    ])
    expect(parseMath('x^2')).toEqual([{ type: 'pow', base: 'x', exp: '2' }])
    expect(spokenMath('n^0 = 1', t)).toBe('n to the power of 0 = 1')
  })
  it('does not grab the last letter of a word, and numbers still work', () => {
    expect(parseMath('abc^2')).toEqual([{ type: 'text', text: 'abc^2' }])
    expect(parseMath('2^3')).toEqual([{ type: 'pow', base: '2', exp: '3' }])
  })
  it('MathText shows a superscript with an aria-label, no raw caret', () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    const lesson = { ...LESSON, tips: [L('n^1 = n, and n^0 = 1')] }
    const w = mount(LessonContent, { props: { lesson }, global: { plugins: [pinia, i18n] } })
    const tip = w.find('.lc-tips li')
    expect(tip.text()).not.toContain('^')
    expect(tip.findAll('.m-pow')).toHaveLength(2)
    expect(tip.find('.m-pow').attributes('aria-label')).toBe('n to the power of 1')
    w.unmount()
  })
})

// ---------------------------------------------------------------- Cycle-6 leftovers
describe('Play marker / auto-scroll target (cycle-6 leftover)', () => {
  const sk = (id: number, unlocked: boolean, stars: number) => ({ id, unlocked, stars })
  it('first unlocked skill with 0 stars wins', () => {
    expect(playTargetSkillId([{ skills: [sk(1, true, 1), sk(2, true, 0), sk(3, false, 0)] }])).toBe(2)
  })
  it('without one, the first unlocked skill with <2 stars whose next skill is locked', () => {
    expect(playTargetSkillId([{ skills: [sk(1, true, 3), sk(2, true, 1), sk(3, false, 0)] }])).toBe(2)
    // across worlds: last skill of world 1 blocks the first of world 2
    expect(playTargetSkillId([{ skills: [sk(1, true, 1), sk(2, true, 1)] }, { skills: [sk(3, false, 0)] }])).toBe(2)
    expect(scrollTargetSkillId([{ skills: [sk(1, true, 3), sk(2, true, 1), sk(3, false, 0)] }])).toBe(2)
  })
  it('no marker when nothing blocks; scroll falls back to the last unlocked skill', () => {
    const worlds = [{ skills: [sk(1, true, 3), sk(2, true, 2), sk(3, true, 1)] }]
    expect(playTargetSkillId(worlds)).toBeNull()
    expect(scrollTargetSkillId(worlds)).toBe(3)
  })
  it('the map tags the blocking skill', async () => {
    const { wrapper } = await mountAt('/learn', [{ path: '/curriculum', body: curriculum() }])
    expect(wrapper.find('.node.next').attributes('data-skill-id')).toBe('8')
    expect(wrapper.find('.node[data-skill-id="8"] .next-tag').exists()).toBe(true)
    wrapper.unmount()
  })
})

describe('admin suggestion counts (cycle-6 leftover)', () => {
  it('effectiveCounts prefers the server counts and sums "all"', () => {
    expect(effectiveCounts({ pending: 700, accepted: 3, rejected: 1 }, [{ status: 'pending' }])).toEqual({
      pending: 700,
      accepted: 3,
      rejected: 1,
      applied: 0, // cycle 19: missing from these (older) counts → counted from the list
      all: 704,
    })
    expect(effectiveCounts(null, [{ status: 'pending' }, { status: 'accepted' }])).toEqual({ pending: 1, accepted: 1, rejected: 0, applied: 0, all: 2 })
    expect(effectiveCounts({ pending: 'x' }, [{ status: 'pending' }]).pending).toBe(1)
  })
  it('ClaudeView chips use the server counts, not the capped list', async () => {
    const s = (id: number) => ({ id, text: 'An idea that is long', status: 'pending', reason: null, created_at: '2026-12-01T00:00:00Z', reviewed_at: null, username: 'u', locale: 'eu' })
    const { wrapper } = await mountAt(
      '/claude',
      [
        {
          path: '/claude/status',
          body: { status: { state: 'idle', cycle: 7, current_task: null, agents: {}, updated_at: '' }, history: [], plans: [], control: { stop_requested: false, updated_at: '', updated_by: '' } },
        },
        { path: '/admin/suggestions?status=all', body: { counts: { pending: 612, accepted: 40, rejected: 9 }, suggestions: [s(1), s(2)] } },
      ],
      { is_admin: true },
    )
    const counts = Object.fromEntries(wrapper.findAll('.sugg-filter').map((b) => [b.attributes('data-filter'), b.find('.pill').text()]))
    expect(counts).toEqual({ pending: '612', accepted: '40', rejected: '9', applied: '0', all: '661' })
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- lesson content
describe('LessonContent: worked example revealed step by step', () => {
  function mountContent(level: 1 | 2 = 1) {
    const pinia = createPinia()
    setActivePinia(pinia)
    return mount(LessonContent, { props: { lesson: LESSON, level }, global: { plugins: [pinia, i18n] }, attachTo: document.body })
  }

  it('renders intro, numbered method, tips and mistakes with headings', () => {
    const w = mountContent()
    expect(w.find('h1').text()).toBe('Adding with carrying')
    expect(w.findAll('h2').map((h) => h.text())).toEqual(["How to do it", "Let's do one together", 'Tips', 'Watch out!'].map((x) => expect.stringContaining(x)) as never)
    expect(w.find('.lc-intro').text()).toBe('Add the ones first, then the tens.')
    expect(w.findAll('.lc-method-list li')).toHaveLength(3)
    expect(w.find('.lc-ex-prompt').text()).toBe('Work it out')
    expect(w.find('.lc-tips li').text()).toBe('Line the digits up.')
    expect(w.find('.lc-mistakes li').text()).toBe('Forgetting the carried 1.')
    expect(w.html()).not.toMatch(/style=/)
    w.unmount()
  })

  it('uses h2/h3 inside the overlay', () => {
    const w = mountContent(2)
    expect(w.find('h1').exists()).toBe(false)
    expect(w.find('h2').text()).toBe('Adding with carrying')
    expect(w.findAll('h3')).toHaveLength(4)
    w.unmount()
  })

  it('"Next step" reveals one step at a time, then the answer; "Watch it again" resets', async () => {
    const w = mountContent()
    const btn = () => w.find('button.lc-next')
    expect(w.findAll('.lc-ex-step')).toHaveLength(0)
    expect(btn().text()).toBe('Show the first step')
    expect(w.find('.lc-ex-steps').attributes('aria-live')).toBe('polite')

    await btn().trigger('click')
    expect(w.findAll('.lc-ex-step')).toHaveLength(1)
    expect(w.find('.lc-ex-step .lc-ex-text').text()).toBe('Ones: 7 + 8 = 15. Write 5, carry 1.')
    expect(w.find('.lc-ex-step .lc-ex-math').text()).toBe('7 + 8 = 15')
    expect(w.findAll('.lc-dot.on')).toHaveLength(1)
    expect(btn().text()).toBe('Next step')
    expect(w.find('.lc-ex-answer').exists()).toBe(false)

    await btn().trigger('click')
    expect(w.findAll('.lc-ex-step')[1]!.find('.lc-ex-math').exists()).toBe(false) // expression null
    expect(w.find('.lc-show-all').exists()).toBe(false) // only one step left

    await btn().trigger('click')
    expect(w.findAll('.lc-ex-step')).toHaveLength(3)
    // MathText renders fractions stacked in revealed steps (text 1/2 + expression 3/4, 1/4)
    expect(w.findAll('.lc-ex-step')[2]!.findAll('.m-frac')).toHaveLength(3)
    expect(w.findAll('.lc-ex-step')[2]!.findAll('.lc-ex-math .m-frac')).toHaveLength(2)
    expect(w.find('.lc-ex-answer').text()).toContain('Answer: 85')
    expect(btn().text()).toBe('Watch it again')

    await btn().trigger('click')
    expect(w.findAll('.lc-ex-step')).toHaveLength(0)
    expect(w.find('.lc-ex-answer').exists()).toBe(false)
    w.unmount()
  })

  it('"Show all steps" reveals everything and keeps focus on the main button', async () => {
    const w = mountContent()
    await w.find('.lc-show-all').trigger('click')
    await flushPromises()
    expect(w.findAll('.lc-ex-step')).toHaveLength(3)
    expect(w.find('.lc-show-all').exists()).toBe(false)
    expect(document.activeElement).toBe(w.find('button.lc-next').element)
    w.unmount()
  })

  it.each<Locale>(['es', 'eu', 'ca', 'gl'])('shows the lesson text in the UI language (%s)', (loc) => {
    applyLocale(loc)
    const w = mountContent()
    expect(w.find('.lc-intro').text()).toBe(`Add the ones first, then the tens. (${loc})`)
    expect(w.find('button.lc-next').text()).toBe(i18n.global.t('lesson.showFirst'))
    w.unmount()
  })
})

// ---------------------------------------------------------------- lesson page
describe('LessonView (/lesson/:skillId)', () => {
  const routes = (lesson: Route = { path: '/skills/8/lesson', body: LESSON }): Route[] => [
    { path: '/curriculum', body: curriculum([{}, { lesson_seen: false }]) },
    lesson,
    { method: 'POST', path: '/skills/8/lesson/seen', body: { skill_id: 8, lesson_seen: true } },
  ]

  it('shows the lesson, marks it seen, focuses the title and offers "Practise now"', async () => {
    const { wrapper, calls } = await mountAt('/lesson/8', routes())
    expect(wrapper.find('h1').text()).toBe('Adding with carrying')
    expect(document.activeElement).toBe(wrapper.find('h1').element)
    expect(calls.some((c) => c.method === 'POST' && c.path === '/skills/8/lesson/seen')).toBe(true)
    const practise = wrapper.find('a.practise-now')
    expect(practise.attributes('href')).toBe('/practice/8')
    expect(wrapper.find('.auto-banner').exists()).toBe(false)
    // the Practise button is also the first thing after the title, not only at the bottom
    const top = wrapper.find('a.practise-top')
    expect(top.attributes('href')).toBe('/practice/8')
    expect(top.text()).toContain('Practise now')
    const html = wrapper.html()
    expect(html.indexOf('practise-top')).toBeLessThan(html.indexOf('lc-intro'))
    expect(html.indexOf('practise-top')).toBeLessThan(html.indexOf('practise-now'))
    wrapper.unmount()
  })

  it('shows a friendly banner when opened automatically', async () => {
    const { wrapper } = await mountAt('/lesson/8?auto=1', routes())
    expect(wrapper.find('.auto-banner').text()).toContain('New skill!')
    wrapper.unmount()
  })

  it('locked skill (403): lock message, no practise link', async () => {
    const { wrapper } = await mountAt('/lesson/8', routes({ path: '/skills/8/lesson', status: 403, body: { error: 'forbidden' } }))
    expect(wrapper.find('[role="alert"]').text()).toBe('This skill is still locked.')
    expect(wrapper.find('a[href="/practice/8"]').exists()).toBe(false)
    wrapper.unmount()
  })

  it('unknown skill (404): "not found", only "Back to map", lesson not marked seen', async () => {
    const { wrapper, calls } = await mountAt('/lesson/9999', [
      { path: '/curriculum', body: curriculum() },
      { path: '/skills/9999/lesson', status: 404, body: { error: 'not_found' } },
    ])
    expect(wrapper.find('[role="alert"]').text()).toBe("We couldn't find this lesson. Pick a skill on the map.")
    expect(wrapper.find('a[href="/practice/9999"]').exists()).toBe(false)
    expect(wrapper.find('a[href="/learn"]').exists()).toBe(true)
    expect(wrapper.findAll('.row .btn')).toHaveLength(1)
    expect(calls.some((c) => c.path.endsWith('/lesson/seen'))).toBe(false)
    wrapper.unmount()
  })

  it.each<Locale>(['es', 'eu', 'ca', 'gl'])('"lesson not found" is translated (%s)', async (loc) => {
    applyLocale(loc)
    const { wrapper } = await mountAt('/lesson/9999', [
      { path: '/curriculum', body: curriculum() },
      { path: '/skills/9999/lesson', status: 404, body: { error: 'not_found' } },
    ])
    const text = wrapper.find('[role="alert"]').text()
    expect(text).toBe(i18n.global.t('lesson.notFound'))
    expect(text).not.toBe(en.lesson.notFound)
    wrapper.unmount()
  })

  it('a server/network error never blocks practising (marked seen, practise + retry offered)', async () => {
    const { wrapper, calls } = await mountAt('/lesson/8', routes({ path: '/skills/8/lesson', status: 500, body: { error: 'internal' } }))
    expect(wrapper.find('a[href="/practice/8"]').exists()).toBe(true)
    expect(wrapper.find('.row button').text()).toBe('Try again')
    expect(calls.some((c) => c.method === 'POST' && c.path === '/skills/8/lesson/seen')).toBe(true)
    wrapper.unmount()
  })

  it('every unlocked map node opens the lesson first (no separate lesson icon, none on locked nodes)', async () => {
    const { wrapper } = await mountAt('/learn', [{ path: '/curriculum', body: curriculum() }])
    const nodes = wrapper.findAll('a.node')
    expect(nodes.map((a) => a.attributes('href'))).toEqual(['/lesson/7', '/lesson/8'])
    expect(wrapper.findAll('a[href^="/practice/"]')).toHaveLength(0)
    expect(wrapper.find('.lesson-link').exists()).toBe(false)
    expect(nodes[0]!.attributes('aria-label')).not.toMatch(/play/i)
    expect(nodes[1]!.attributes('aria-label')).toMatch(/^2\. Lesson: Beta/)
    wrapper.unmount()
  })

  it('tapping a node opens the lesson, whose Practise button starts practice', async () => {
    const { wrapper, router } = await mountAt('/learn', [
      { path: '/curriculum', body: curriculum() },
      { path: '/skills/7/lesson', body: LESSON },
      { method: 'POST', path: '/skills/7/lesson/seen', body: { skill_id: 7, lesson_seen: true } },
    ])
    await wrapper.find('a.node[data-skill-id="7"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe('/lesson/7')
    await wrapper.find('a.practise-now').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('practice')
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- practice
describe('PracticeView: lesson before the first practice', () => {
  it('lesson_seen false → opens the lesson first (no session started); Practise now starts it', async () => {
    const { wrapper, calls, router } = await mountAt('/practice/8', practiceRoutes({ cur: curriculum([{}, { lesson_seen: false }]) }))
    expect(router.currentRoute.value.name).toBe('lesson')
    expect(router.currentRoute.value.query.auto).toBe('1')
    expect(calls.some((c) => c.path === '/skills/8/sessions')).toBe(false)
    expect(wrapper.find('.auto-banner').exists()).toBe(true)
    await wrapper.find('a.practise-now').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('practice')
    expect(calls.filter((c) => c.method === 'POST' && c.path === '/skills/8/sessions')).toHaveLength(1)
    expect(wrapper.find('.qcard').exists()).toBe(true)
    wrapper.unmount()
  })

  it('lesson already seen (or older API without the flag) → practice starts directly', async () => {
    for (const over of [{ lesson_seen: true }, { lesson_seen: undefined }]) {
      const { wrapper, router } = await mountAt('/practice/8', practiceRoutes({ cur: curriculum([{}, over]) }))
      expect(router.currentRoute.value.name).toBe('practice')
      expect(wrapper.find('.qcard').exists()).toBe(true)
      wrapper.unmount()
    }
  })
})

describe('PracticeView: lesson overlay keeps the session', () => {
  it('opens as a modal dialog, focus inside, closes back to the same question', async () => {
    const { wrapper, calls, router } = await mountAt('/practice/8', practiceRoutes())
    await answer(wrapper, '75')
    await next(wrapper)
    expect(wrapper.find('.skill-name').text()).toContain('Question 2 of 4')
    const btn = wrapper.find('button.lesson-btn')
    expect(btn.text()).toBe('Lesson')
    expect(btn.attributes('aria-haspopup')).toBe('dialog')
    ;(btn.element as HTMLButtonElement).focus()
    await btn.trigger('click')
    await flushPromises()

    const dlg = wrapper.find('dialog.lesson-dialog')
    expect(dlg.attributes('open')).toBeDefined()
    expect(dlg.attributes('aria-labelledby')).toBe('lesson-dlg-title')
    expect(dlg.find('h2#lesson-dlg-title').text()).toBe('Adding with carrying')
    expect(dlg.element.contains(document.activeElement)).toBe(true)
    expect(router.currentRoute.value.name).toBe('practice')

    // keyboard shortcuts of the practice screen are off while the lesson is open
    window.dispatchEvent(new KeyboardEvent('keydown', { key: '5' }))
    expect((wrapper.find('input#answer').element as HTMLInputElement).value).toBe('')

    await dlg.find('button.ld-back').trigger('click')
    await flushPromises()
    expect(dlg.attributes('open')).toBeUndefined()
    expect(document.activeElement).toBe(wrapper.find('button.lesson-btn').element)
    expect(wrapper.find('.skill-name').text()).toContain('Question 2 of 4')
    expect(calls.filter((c) => c.path === '/skills/8/sessions')).toHaveLength(1)
    expect(calls.filter((c) => c.path === '/skills/8/lesson')).toHaveLength(1)

    // second open uses the cached lesson; Esc (cancel) closes
    await wrapper.find('button.lesson-btn').trigger('click')
    await flushPromises()
    expect(dlg.attributes('open')).toBeDefined()
    await dlg.trigger('cancel')
    await flushPromises()
    expect(dlg.attributes('open')).toBeUndefined()
    expect(calls.filter((c) => c.path === '/skills/8/lesson')).toHaveLength(1)
    wrapper.unmount()
  })
})

describe('PracticeView: diagnosis and the 3-wrong suggestion', () => {
  it('shows the "Why?" box above the explanation for a diagnosed wrong answer', async () => {
    const { wrapper } = await mountAt('/practice/8', practiceRoutes())
    await answer(wrapper, '75')
    const fb = wrapper.find('.feedback')
    const why = fb.find('.why-box')
    expect(why.find('.why-title').text()).toContain('Why?')
    expect(why.find('.why-text').text()).toBe('7 + 8 = 15: carry the 1. So it is 85, not 75.')
    const html = fb.html()
    expect(html.indexOf('why-box')).toBeLessThan(html.indexOf('47 + 38 = 85'))
    wrapper.unmount()
  })

  it('no box without a diagnosis (null or absent)', async () => {
    const { wrapper } = await mountAt('/practice/8', practiceRoutes({ answers: [wrong({ diagnosis: null })] }))
    await answer(wrapper, '75')
    expect(wrapper.find('.why-box').exists()).toBe(false)
    expect(wrapper.find('.feedback').text()).toContain('47 + 38 = 85')
    wrapper.unmount()
  })

  it('suggests the lesson after 3 wrong answers in a row, not before', async () => {
    const { wrapper } = await mountAt('/practice/8', practiceRoutes())
    await answer(wrapper, '1')
    expect(wrapper.find('.stuck').exists()).toBe(false)
    await next(wrapper)
    await answer(wrapper, '1')
    expect(wrapper.find('.stuck').exists()).toBe(false)
    await next(wrapper)
    await answer(wrapper, '1')
    const stuck = wrapper.find('.stuck')
    expect(stuck.text()).toContain(i18n.global.t('practice.stuck'))
    await stuck.find('button').trigger('click')
    await flushPromises()
    expect(wrapper.find('dialog.lesson-dialog').attributes('open')).toBeDefined()
    wrapper.unmount()
  })

  it('a correct answer breaks the streak', async () => {
    const right = { correct: true, correct_answer: '85', explanation: null, answered: 1, correct_count: 1, diagnosis: null }
    const { wrapper } = await mountAt('/practice/8', practiceRoutes({ answers: [wrong(), wrong(), right, wrong()] }))
    for (let i = 0; i < 4; i++) {
      await answer(wrapper, '1')
      if (i < 3) await next(wrapper)
    }
    expect(wrapper.find('.stuck').exists()).toBe(false)
    wrapper.unmount()
  })
})

describe('PracticeView: results "Review your mistakes"', () => {
  it('lists each wrong question from GET /review with answers, diagnosis and explanation', async () => {
    const review: Route = {
      path: '/sessions/s1/review',
      body: {
        session_id: 's1',
        questions: [
          { id: 'q0', index: 0, prompt: L('Solve'), expression: '47 + 38 = ?', your_answer: '75', correct_answer: '85', correct: false, explanation: L('Carry the ten.'), diagnosis: { code: 'forgot_carry', message: L('You forgot to carry.') } },
          { id: 'q1', index: 1, prompt: L('Solve'), expression: '3/4 + 1/4 = ?', your_answer: '4/8', correct_answer: '1', correct: false, explanation: null, diagnosis: null },
        ],
      },
    }
    const { wrapper, calls } = await mountAt('/practice/8', practiceRoutes({ total: 1, review }))
    await answer(wrapper, '75')
    await next(wrapper)
    expect(calls.some((c) => c.path === '/sessions/s1/review')).toBe(true)
    const sec = wrapper.find('section.review')
    expect(sec.find('h2').text()).toBe('Review your mistakes')
    const items = sec.findAll('.review-item')
    expect(items).toHaveLength(2)
    expect(items[0]!.find('.ri-expr').text()).toBe('47 + 38 = ?')
    expect(items[0]!.find('.ri-yours dd').text()).toBe('75')
    expect(items[0]!.find('.ri-correct dd').text()).toBe('85')
    expect(items[0]!.find('.why-text').text()).toBe('You forgot to carry.')
    expect(items[0]!.find('.ri-expl').text()).toBe('Carry the ten.')
    expect(items[1]!.findAll('.ri-expr .m-frac')).toHaveLength(2)
    expect(items[1]!.find('.why-box').exists()).toBe(false)
    expect(sec.find('a.review-lesson').attributes('href')).toBe('/lesson/8')
    expect(sec.html()).not.toMatch(/style=/)
    wrapper.unmount()
  })

  it('falls back to what was answered in this session when /review fails', async () => {
    const { wrapper } = await mountAt('/practice/8', practiceRoutes({ total: 1 }))
    await answer(wrapper, '75')
    await next(wrapper)
    const items = wrapper.findAll('.review-item')
    expect(items).toHaveLength(1)
    expect(items[0]!.find('.ri-yours dd').text()).toBe('75')
    expect(items[0]!.find('.why-text').text()).toBe('7 + 8 = 15: carry the 1. So it is 85, not 75.')
    wrapper.unmount()
  })

  it('perfect run → friendly empty state, still a lesson button', async () => {
    const right = { correct: true, correct_answer: '85', explanation: null, answered: 1, correct_count: 1, diagnosis: null }
    const { wrapper } = await mountAt('/practice/8', practiceRoutes({ total: 1, answers: [right] }))
    await answer(wrapper, '85')
    await next(wrapper)
    expect(wrapper.find('.review-item').exists()).toBe(false)
    expect(wrapper.find('.review-empty').text()).toContain(i18n.global.t('review.empty'))
    expect(wrapper.find('a.review-lesson').exists()).toBe(true)
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- i18n
describe('cycle-7 strings', () => {
  it('are translated (not English copies) in es, eu, ca, gl', () => {
    for (const loc of [es, eu, ca, gl]) {
      for (const ns of ['lesson', 'review'] as const) {
        const own = loc[ns] as Record<string, string>
        const base = en[ns] as Record<string, string>
        for (const k of Object.keys(base)) expect(own[k], `${ns}.${k}`).not.toBe(base[k])
      }
      expect(loc.practice.why).not.toBe(en.practice.why)
      expect(loc.practice.stuck).not.toBe(en.practice.stuck)
    }
  })
  it('keep placeholders', () => {
    for (const loc of [en, es, eu, ca, gl]) {
      expect(loc.lesson.answer).toContain('{answer}')
      expect(loc.lesson.openFor).toContain('{skill}')
      expect(loc.lesson.stepOf).toMatch(/\{n\}.*\{total\}/)
    }
  })
})
