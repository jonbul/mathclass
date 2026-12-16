import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { nextTopicSkill } from '@/utils/worlds'
import PracticeView from '@/views/PracticeView.vue'
import type { Locale } from '@/api/types'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

/**
 * Cycle 32 (suggestion #14): "Next: <skill>" on the practice results screen.
 */
const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const App = defineComponent({ template: '<RouterView />' })

function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: { template: '<div />' } },
      { path: '/learn', name: 'learn', component: { template: '<div class="learn-stub" />' } },
      { path: '/badges', component: { template: '<div />' } },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: { template: '<div class="lesson-stub" />' } },
      {
        path: '/practice/:skillId(\\d+)',
        name: 'practice',
        component: PracticeView,
        props: (r) => ({ skillId: Number(r.params.skillId) }),
      },
    ],
  })
}

type SkillOver = { unlocked?: boolean; stars?: number; lesson_seen?: boolean }
/** World 1: Alpha (7), Beta (8); world 2: Gamma (20), Delta (21). */
function curriculum(over: Record<number, SkillOver> = {}) {
  const sk = (id: number, order: number, title: string, unlocked: boolean) => ({
    id,
    key: `s${id}`,
    order,
    title: L(title),
    description: L(''),
    unlocked,
    stars: unlocked ? 1 : 0,
    best_score: 0,
    best_time_ms: null,
    lesson_seen: true,
    ...(over[id] ?? {}),
  })
  return {
    worlds: [
      { id: 1, key: 'numbers', order: 1, title: L('W1'), description: L(''), unlocked: true, skills: [sk(7, 1, 'Alpha', true), sk(8, 2, 'Beta', true)] },
      {
        id: 2,
        key: 'addition_subtraction',
        order: 2,
        title: L('W2'),
        description: L(''),
        unlocked: true,
        skills: [sk(20, 1, 'Gamma', false), sk(21, 2, 'Delta', false)],
      },
    ],
  }
}

function sessionRoutes(id: number, sid: string): Route[] {
  return [
    {
      method: 'POST',
      path: `/skills/${id}/sessions`,
      body: { session_id: sid, skill_id: id, total: 1, questions: [{ id: `q${sid}`, index: 0, kind: 'numeric', input: 'integer', prompt: L('Solve'), expression: '1 + 1 = ?', choices: null }] },
    },
    { method: 'POST', path: `/sessions/${sid}/answer`, body: { correct: true, correct_answer: '2', explanation: null, answered: 1, correct_count: 1 } },
  ]
}

function routes(skillId: number, cur: { body: unknown }, finish: Record<string, unknown>): Route[] {
  const curRoute: Route = { path: '/curriculum', get body() { return cur.body } } as Route
  return [
    curRoute,
    { path: '/badges', body: { badges: [] } },
    { path: /^\/sessions\/[^/]+\/review$/, body: { questions: [] } },
    ...sessionRoutes(skillId, 's1'),
    ...sessionRoutes(8, 's2'),
    ...sessionRoutes(20, 's3'),
    {
      method: 'POST',
      path: '/sessions/s1/finish',
      body: { correct_count: 1, total: 1, stars: 2, xp_gained: 10, total_xp: 10, level: 1, level_up: false, streak_days: 1, unlocked_skill_ids: [], new_badges: [], ...finish },
    },
  ]
}

/**
 * Play one-question session on `skillId` to the results. `after` (if given) is the curriculum the
 * server returns once the session has started (i.e. the refresh after the finish).
 */
async function play(skillId: number, before: ReturnType<typeof curriculum>, finish: Record<string, unknown> = {}, after?: ReturnType<typeof curriculum>) {
  const cur = { body: before as unknown }
  const calls = routeFetch(routes(skillId, cur, finish))
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = makeRouter()
  router.push(`/practice/${skillId}`)
  await router.isReady()
  useAuthStore().setUser(user() as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  if (after) cur.body = after
  await wrapper.find('input#answer').setValue('2')
  await wrapper.find('form.answer-form').trigger('submit')
  await flushPromises()
  await wrapper.find('.feedback button').trigger('click')
  await flushPromises()
  expect(wrapper.find('.results').exists()).toBe(true)
  return { wrapper, router, calls }
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

describe('nextTopicSkill', () => {
  const worlds = [
    { skills: [{ id: 1, unlocked: true }, { id: 2, unlocked: false }] },
    { skills: [] },
    { skills: [{ id: 3, unlocked: true }] },
  ]
  it('next skill of the same world, then the first of the next (non-empty) world', () => {
    expect(nextTopicSkill(worlds, 1)).toBeNull() // 2 is locked
    expect(nextTopicSkill(worlds, 1, [2])?.id).toBe(2) // just unlocked by this finish
    expect(nextTopicSkill(worlds, 2)?.id).toBe(3)
  })
  it('null for the very last skill or an unknown one', () => {
    expect(nextTopicSkill(worlds, 3)).toBeNull()
    expect(nextTopicSkill(worlds, 99)).toBeNull()
  })
})

describe('PracticeView results: "Next: <skill>" (cycle 32)', () => {
  it('next skill of the same world, first of the three buttons', async () => {
    const { wrapper } = await play(7, curriculum())
    const next = wrapper.find('[data-testid="next-topic"]')
    expect(next.exists()).toBe(true)
    expect(next.text()).toBe('Next: Beta')
    expect(next.attributes('href')).toBe('/practice/8')
    expect(next.classes()).toContain('btn-green')
    const buttons = wrapper.findAll('.res-actions .btn')
    expect(buttons.map((b) => b.text())).toEqual(['Next: Beta', 'Play again', 'Back to map'])
    // the results heading keeps the initial focus
    expect(document.activeElement?.id).toBe('res-title')
    wrapper.unmount()
  })

  it('last skill of a world → first skill of the next world (e.g. opened by a skip exam)', async () => {
    const { wrapper } = await play(8, curriculum({ 20: { unlocked: true } }))
    const next = wrapper.find('[data-testid="next-topic"]')
    expect(next.text()).toBe('Next: Gamma')
    expect(next.attributes('href')).toBe('/practice/20')
    wrapper.unmount()
  })

  it('next skill still locked → no button, the 2-star hint stays', async () => {
    const { wrapper } = await play(8, curriculum(), { stars: 1 })
    expect(wrapper.find('[data-testid="next-topic"]').exists()).toBe(false)
    expect(wrapper.find('.unlock-hint').exists()).toBe(true)
    expect(wrapper.findAll('.res-actions .btn').map((b) => b.text())).toEqual(['Play again', 'Back to map'])
    wrapper.unmount()
  })

  it('very last skill of the last world → no button', async () => {
    const all = curriculum({ 20: { unlocked: true }, 21: { unlocked: true } })
    const { wrapper } = await play(21, all, { stars: 3 })
    expect(wrapper.find('[data-testid="next-topic"]').exists()).toBe(false)
    expect(wrapper.findAll('.res-actions .btn')).toHaveLength(2)
    wrapper.unmount()
  })

  it('unlocked by this very session → shown right away (curriculum refreshed after the finish)', async () => {
    const { wrapper, calls } = await play(8, curriculum(), { stars: 2, unlocked_skill_ids: [20] }, curriculum({ 20: { unlocked: true } }))
    expect(wrapper.find('[data-testid="next-topic"]').text()).toBe('Next: Gamma')
    const finishAt = calls.findIndex((c) => c.path === '/sessions/s1/finish')
    expect(calls.slice(finishAt).some((c) => c.method === 'GET' && c.path === '/curriculum')).toBe(true)
    wrapper.unmount()
  })

  it('unlocked in the refreshed curriculum without being in unlocked_skill_ids → shown', async () => {
    const { wrapper } = await play(8, curriculum(), { stars: 1 }, curriculum({ 20: { unlocked: true } }))
    expect(wrapper.find('[data-testid="next-topic"]').text()).toBe('Next: Gamma')
    expect(wrapper.find('.unlock-hint').exists()).toBe(false)
    wrapper.unmount()
  })

  it('lesson never seen → Next opens the lesson first (same as the map)', async () => {
    const after = curriculum({ 20: { unlocked: true, lesson_seen: false } })
    const { wrapper, router } = await play(8, curriculum(), { unlocked_skill_ids: [20] }, after)
    await wrapper.find('[data-testid="next-topic"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('lesson')
    expect(router.currentRoute.value.params.skillId).toBe('20')
    wrapper.unmount()
  })

  it('lesson already seen → Next starts the next practice session', async () => {
    const { wrapper, router, calls } = await play(7, curriculum())
    await wrapper.find('[data-testid="next-topic"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe('/practice/8')
    expect(calls.some((c) => c.method === 'POST' && c.path === '/skills/8/sessions')).toBe(true)
    expect(wrapper.find('input#answer').exists()).toBe(true)
    wrapper.unmount()
  })

  it.each<[Locale, string]>([
    ['en', 'Next: Beta'],
    ['es', 'Siguiente: Beta'],
    ['eu', 'Hurrengoa: Beta'],
    ['ca', 'Següent: Beta'],
    ['gl', 'Seguinte: Beta'],
  ])('label in %s', async (loc, text) => {
    applyLocale(loc)
    const { wrapper } = await play(7, curriculum())
    expect(wrapper.find('[data-testid="next-topic"]').text()).toBe(text)
    expect(i18n.global.t('results.nextTopic', { skill: 'X' })).not.toContain("'")
    wrapper.unmount()
  })
})
