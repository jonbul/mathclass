/// <reference types="node" />
/// Cycle 12: cycle-11 QA leftovers on the exam screen (each test fails without its fix).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { readFileSync } from 'node:fs'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import type { ExamStatus } from '@/api/types'
import ExamView from '@/views/ExamView.vue'
import { mockMatchMedia, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const FUTURE = (ms: number) => new Date(Date.now() + ms).toISOString()

function status(over: Partial<ExamStatus> = {}): ExamStatus {
  return {
    world_id: 2, world_key: 'addition_subtraction', has_exam: true, available: true, reason: null, passed: false,
    passed_at: null, retry_at: null, active_exam: null, total: 12, time_limit_minutes: 30, cooldown_hours: 24, ...over,
  }
}
const skill = (id: number, unlocked: boolean) => ({
  id, key: `s${id}`, order: id, title: L(`Skill ${id}`), description: L(''), unlocked, stars: unlocked ? 1 : 0, best_score: 0, lesson_seen: true,
})
const curriculum = () => ({
  worlds: [
    { id: 1, key: 'numbers', order: 1, title: L('Numbers'), description: L(''), unlocked: true, exam: status({ world_id: 1, world_key: 'numbers', has_exam: false, available: false, reason: 'first_world' }), skills: [skill(1, true)] },
    { id: 2, key: 'addition_subtraction', order: 2, title: L('Adding'), description: L(''), unlocked: false, exam: status(), skills: [skill(6, false)] },
    { id: 3, key: 'multiplication_division', order: 3, title: L('Times'), description: L(''), unlocked: false, exam: status({ world_id: 3, world_key: 'multiplication_division' }), skills: [skill(11, false)] },
  ],
})
const question = (i: number) => ({
  id: `q${i}`, index: i, skill_id: 6, kind: i === 0 ? 'choice' : 'numeric', input: 'integer', prompt: L('Solve'),
  expression: `${i} + 1 = ?`, choices: i === 0 ? ['1', '2', '3'] : null, figure: null,
})
const session = () => ({
  exam_id: 'ex1', world_id: 2, world_key: 'addition_subtraction', total: 12, started_at: new Date().toISOString(),
  expires_at: FUTURE(30 * 60_000), questions: Array.from({ length: 12 }, (_, i) => question(i)),
})

type Reply = { status?: number; body?: unknown } | undefined
let calls: { method: string; path: string }[] = []
function stubApi(h: (m: string, p: string) => Reply) {
  calls = []
  vi.stubGlobal('fetch', vi.fn(async (url: string, init: RequestInit = {}) => {
    const method = (init.method ?? 'GET').toUpperCase()
    const path = url.replace(/^\/api/, '')
    calls.push({ method, path })
    const r = h(method, path) ?? { status: 404, body: { error: 'not_found', message: 'no route' } }
    return new Response(JSON.stringify(r.body ?? {}), { status: r.status ?? 200 })
  }))
}
function examApi(o: { start?: Reply; statusFor?: Record<string, Partial<ExamStatus>>; review?: unknown } = {}) {
  stubApi((m, p) => {
    if (m === 'GET' && p === '/curriculum') return { body: curriculum() }
    const st = p.match(/^\/worlds\/(\w+)\/exam$/)
    if (m === 'GET' && st) return { body: status({ world_key: st[1], ...(o.statusFor?.[st[1]] ?? {}) }) }
    if (m === 'POST' && p.endsWith('/exam/start')) return o.start ?? { body: session() }
    if (m === 'POST' && p === '/exams/ex1/answer') return { body: { correct: false, correct_answer: '1', explanation: null, diagnosis: null } }
    if (m === 'POST' && p === '/exams/ex1/finish') {
      return { body: { exam_id: 'ex1', world_id: 2, world_key: 'addition_subtraction', correct_count: 0, total: 12, passed: false, expired: true, unlocked_skill_ids: [], retry_at: FUTURE(3600_000), new_badges: [], duration_ms: 1000 } }
    }
    if (m === 'GET' && p === '/exams/ex1/review') return { body: o.review }
    return undefined
  })
}

const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })
async function mountAt(path: string) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/badges', name: 'badges', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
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

let mounted: VueWrapper | null = null
beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  localStorage.clear()
})
afterEach(() => {
  mounted?.unmount()
  mounted = null
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('exam screen starts at the top (mobile)', () => {
  it('scrolls to the top when the questions start and on every next question; focus never scrolls', async () => {
    const scroll = vi.fn()
    vi.stubGlobal('scrollTo', scroll)
    const focus = vi.spyOn(HTMLElement.prototype, 'focus')
    examApi()
    const { wrapper } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    expect(scroll).toHaveBeenCalledWith(expect.objectContaining({ top: 0 }))
    // the first question is a choice: its prompt gets focus without scrolling
    const promptFocus = focus.mock.contexts.findIndex((el) => (el as HTMLElement).classList?.contains('prompt'))
    expect(promptFocus).toBeGreaterThanOrEqual(0)
    expect(focus.mock.calls[promptFocus][0]).toEqual({ preventScroll: true })
    scroll.mockClear()
    await wrapper.findAll('.choice')[0].trigger('click')
    await flushPromises()
    await wrapper.find('.feedback button').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="exam-header"]').text()).toContain('2/12')
    expect(scroll).toHaveBeenCalledWith(expect.objectContaining({ top: 0 }))
  })
})

describe('exam review: "No answer" is readable on the pink box', () => {
  const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
  it('uses the red ink of the box (AA in both themes), not the muted grey', async () => {
    const qs = session().questions.map((q, i) => ({
      id: q.id, index: i, prompt: q.prompt, expression: q.expression, figure: null,
      your_answer: null, correct_answer: String(i + 1), correct: i === 0 ? false : null, explanation: null, diagnosis: null,
    }))
    examApi({ review: { exam_id: 'ex1', finished: true, total: 12, questions: qs } })
    const { wrapper } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    for (let i = 0; i < 12; i++) {
      if (i === 0) await wrapper.findAll('.choice')[0].trigger('click')
      else {
        await wrapper.find('#exam-answer').setValue('5')
        await wrapper.find('form.answer-form').trigger('submit')
      }
      await flushPromises()
      await wrapper.find('.feedback button').trigger('click')
      await flushPromises()
    }
    const none = wrapper.findAll('.ri-yours dd > span')
    expect(none.length).toBeGreaterThan(0)
    for (const s of none) {
      expect(s.text()).toBe('No answer')
      expect(s.classes()).not.toContain('muted')
      expect(s.classes()).toContain('no-answer')
    }
    const src = read('../src/components/play/ReviewItems.vue')
    expect(src).not.toMatch(/class="muted">\{\{ t\('review\.noAnswer'\) \}\}/)
    const rule = src.match(/\.ri-yours \.no-answer \{([^}]*)\}/)
    expect(rule?.[1]).toMatch(/color:\s*var\(--c-red-ink\)/)
    // the red ink on the pink box passes AA in both themes
    const css = read('../src/styles/main.css')
    const tok = (sel: string, name: string) => {
      const start = css.indexOf(`${sel} {`)
      const body = css.slice(start, css.indexOf('}', start))
      return body.match(new RegExp(`--${name}:\\s*(#[0-9a-f]{6})`, 'i'))![1]
    }
    const lum = (hex: string) => {
      const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((x) => (x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4))
      return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    }
    const ratio = (a: string, b: string) => {
      const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p)
      return (x + 0.05) / (y + 0.05)
    }
    for (const sel of [':root', ":root[data-theme='dark']"]) {
      expect(ratio(tok(sel, 'c-red-ink'), tok(sel, 'c-red-soft'))).toBeGreaterThanOrEqual(4.5)
    }
  })
})

describe('/exam/<world 1> (cycle 31: World 1 has an exam too)', () => {
  it('offers the exam of World 1 like any other world', async () => {
    examApi({ statusFor: { numbers: { world_id: 1, has_exam: true, available: true, reason: null } } })
    const { wrapper } = await mountAt('/exam/numbers')
    mounted = wrapper
    expect(wrapper.find('[data-testid="exam-start"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('skip this world and start the next one')
    expect(wrapper.text()).not.toContain('World 1 is where everyone starts')
  })
  it('a refused status says the exam opens once the world is reached', async () => {
    stubApi((_m, p) => (p === '/curriculum' ? { body: curriculum() } : { status: 403, body: { error: 'forbidden', message: 'x' } }))
    const { wrapper } = await mountAt('/exam/numbers')
    mounted = wrapper
    expect(wrapper.text()).toContain('The exam opens once you reach this world.')
  })
})

describe('exam start conflict (exam_in_progress)', () => {
  it('shows the remaining time of the exam running in another world and a way to it', async () => {
    const expires = FUTURE(10 * 60_000)
    examApi({
      start: { status: 409, body: { error: 'exam_in_progress', message: 'running', exam_id: 'ex9', world_key: 'multiplication_division' } },
      statusFor: { addition_subtraction: {} },
    })
    const { wrapper, router } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    // after the refusal the status says another exam is running
    stubApi((m, p) => {
      if (p === '/curriculum') return { body: curriculum() }
      if (m === 'GET' && p === '/worlds/addition_subtraction/exam') {
        return { body: status({ available: false, reason: 'other_exam_in_progress', active_exam: { exam_id: 'ex9', world_key: 'multiplication_division', expires_at: expires } }) }
      }
      if (m === 'POST') return { status: 409, body: { error: 'exam_in_progress', message: 'running', exam_id: 'ex9', world_key: 'multiplication_division' } }
      return undefined
    })
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.params.worldKey).toBe('addition_subtraction')
    expect(wrapper.text()).toContain('Finish the exam you already started first.')
    expect(wrapper.find('[data-testid="running-left"]').text()).toMatch(/Time left:\s*(10:00|09:5\d)/)
    expect(wrapper.find('a[href="/exam/multiplication_division"]').exists()).toBe(true)
  })
  it('uses expires_at from the error when the status cannot be read', async () => {
    const expires = FUTURE(5 * 60_000)
    let n = 0
    stubApi((m, p) => {
      if (p === '/curriculum') return { body: curriculum() }
      if (m === 'GET' && p === '/worlds/addition_subtraction/exam') return n++ === 0 ? { body: status() } : { status: 500, body: { error: 'internal' } }
      if (m === 'POST') return { status: 409, body: { error: 'exam_in_progress', message: 'running', exam_id: 'ex9', world_key: 'multiplication_division', expires_at: expires } }
      return undefined
    })
    const { wrapper } = await mountAt('/exam/addition_subtraction')
    mounted = wrapper
    await wrapper.find('[data-testid="exam-start"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="running-left"]').text()).toMatch(/(05:00|04:5\d)/)
  })
})
