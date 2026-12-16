/// <reference types="node" />
/**
 * Cycle 34 (player suggestion #15): the Learn page's planet overview. Two views, "Planets | Map",
 * remembered on the account (`learn_view`, automatic = planets once ≥3 worlds are reached); one
 * themed planet per world with stars, a progress ring and its state; and `/learn/world/<key>`,
 * that world's map alone, with a way back and to the previous / next world.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
import { defineComponent } from 'vue'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { reducedMotion } from '@/utils/motion'
import { dismissedUpdates } from '@/utils/contentUpdates'
import { dismissedNotices } from '@/utils/suggestions'
import {
  AUTO_PLANETS_MIN_WORLDS,
  effectiveLearnView,
  isReached,
  planetInfo,
  swipeDirection,
  worldNeighbours,
  worldScrollTarget,
  worldsReached,
} from '@/utils/planets'
import { router as appRouter } from '@/router'
import LearnView from '@/views/LearnView.vue'
import PlanetArt from '@/components/PlanetArt.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { MAP_SCENES } from '@/utils/worlds'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

beforeEach(() => {
  localStorage.clear()
  dismissedUpdates.clear()
  dismissedNotices.clear()
  applyLocale('en')
  mockMatchMedia(false)
  reducedMotion.value = false
  Element.prototype.scrollIntoView = vi.fn()
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- fixtures
const skill = (id: number, over: Record<string, unknown> = {}) => ({
  id, key: `s${id}`, order: id, title: { en: `Skill ${id}` }, description: { en: '' }, unlocked: false, stars: 0, best_score: 0, best_time_ms: null, ...over,
})
const exam = (over: Record<string, unknown> = {}) => ({
  world_id: 0, world_key: '', has_exam: true, available: false, reason: 'previous_world_locked', passed: false, passed_at: null, retry_at: null, active_exam: null, total: 12, time_limit_minutes: 30, cooldown_hours: 24, ...over,
})
type W = ReturnType<typeof world>
function world(id: number, key: string, title: string, skills: ReturnType<typeof skill>[], over: Record<string, unknown> = {}) {
  const w = { id, key, order: id, title: { en: title }, description: { en: '' }, unlocked: skills.some((s) => s.unlocked), unlocked_by_exam: false, is_new: false, exam: null as ReturnType<typeof exam> | null, skills, ...over }
  if (w.exam) w.exam = { ...w.exam, world_id: id, world_key: key }
  return w
}
/**
 * Five worlds: 1 completed (3/3 stars ×2), 2 skipped by exam (0 stars), 3 current (the Play skill),
 * 4 locked with world 3's exam available, 5 locked and new.
 */
function curriculum(): { worlds: W[] } {
  return {
    worlds: [
      world(1, 'numbers', 'Numbers', [skill(10, { unlocked: true, stars: 3 }), skill(11, { unlocked: true, stars: 3 })], { exam: exam({ reason: 'already_unlocked' }) }),
      world(2, 'addition_subtraction', 'Adding', [skill(20, { unlocked: true, stars: 2 }), skill(21, { unlocked: true, stars: 2 }), skill(22, { unlocked: true, stars: 1 })], { unlocked_by_exam: true, exam: exam({ reason: 'passed', passed: true }) }),
      world(3, 'multiplication_division', 'Times', [skill(30, { unlocked: true, stars: 2 }), skill(31, { unlocked: true }), skill(32)], { exam: exam({ available: true, reason: null }) }),
      world(4, 'fractions_decimals', 'Fractions', [skill(40), skill(41)]),
      world(5, 'percent_ratio', 'Percent', [skill(50, { is_new: true }), skill(51)], { is_new: true }),
    ],
  }
}
/** A new player: only world 1 reached. */
function beginner(): { worlds: W[] } {
  const c = curriculum()
  c.worlds[0].skills = [skill(10, { unlocked: true }), skill(11)]
  c.worlds[0].exam = exam({ world_id: 1, world_key: 'numbers', available: true, reason: null })
  c.worlds[1].skills = c.worlds[1].skills.map((s) => ({ ...s, unlocked: false, stars: 0 }))
  c.worlds[1].unlocked = false
  c.worlds[1].unlocked_by_exam = false
  c.worlds[2].skills = c.worlds[2].skills.map((s) => ({ ...s, unlocked: false, stars: 0 }))
  c.worlds[2].unlocked = false
  return c
}

// ---------------------------------------------------------------- pure rules
describe('default view rules', () => {
  const reached = (n: number) => Array.from({ length: 5 }, (_, i) => ({ key: `w${i}`, unlocked: i < n, skills: [{ id: i, unlocked: i < n, stars: 0 }] }))
  it('automatic: the map until 3 worlds are reached, then the planets', () => {
    expect(AUTO_PLANETS_MIN_WORLDS).toBe(3)
    expect(effectiveLearnView(null, reached(1))).toBe('map')
    expect(effectiveLearnView(null, reached(2))).toBe('map')
    expect(effectiveLearnView(null, reached(3))).toBe('planets')
    expect(effectiveLearnView(undefined, reached(5))).toBe('planets')
  })
  it('the account choice wins both ways; anything else counts as automatic', () => {
    expect(effectiveLearnView('map', reached(5))).toBe('map')
    expect(effectiveLearnView('planets', reached(1))).toBe('planets')
    expect(effectiveLearnView('Map', reached(1))).toBe('map')
    expect(effectiveLearnView('', reached(4))).toBe('planets')
  })
  it('a world is reached when it is open or any of its skills is (grandfathered skills too)', () => {
    expect(isReached({ key: 'a', unlocked: false, skills: [{ id: 1, unlocked: true, stars: 0 }] })).toBe(true)
    expect(isReached({ key: 'a', unlocked: true, skills: [] })).toBe(true)
    expect(isReached({ key: 'a', unlocked: false, skills: [{ id: 1, unlocked: false, stars: 0 }] })).toBe(false)
    expect(worldsReached(curriculum().worlds)).toBe(3)
    expect(worldsReached(beginner().worlds)).toBe(1)
  })
})

describe('planet states', () => {
  const c = curriculum()
  const play = 31 // first unlocked skill without stars
  it('completed, skipped, current, locked, new', () => {
    const [w1, w2, w3, w4, w5] = c.worlds.map((w) => planetInfo(w, play))
    expect(w1).toMatchObject({ state: 'completed', skipped: false, isNew: false, stars: 6, maxStars: 6, percent: 100 })
    expect(w2).toMatchObject({ state: 'open', skipped: true, stars: 5, maxStars: 9, percent: 56 })
    expect(w3).toMatchObject({ state: 'current', stars: 2, maxStars: 9, percent: 22 })
    expect(w4).toMatchObject({ state: 'locked', isNew: false, percent: 0 })
    expect(w5).toMatchObject({ state: 'locked', isNew: true })
  })
  it('completed by stars (every skill ≥2) or by the server (exam reason already_unlocked)', () => {
    const w = world(9, 'x', 'X', [skill(1, { unlocked: true, stars: 2 }), skill(2, { unlocked: true, stars: 2 })])
    expect(planetInfo(w, null).state).toBe('completed')
    w.skills[1].stars = 1
    expect(planetInfo(w, null).state).toBe('open')
    w.exam = exam({ reason: 'already_unlocked' })
    expect(planetInfo(w, null).state).toBe('completed')
  })
  it('a new skill alone makes the planet new', () => {
    const w = world(9, 'x', 'X', [skill(1, { unlocked: true, is_new: true })])
    expect(planetInfo(w, null).isNew).toBe(true)
  })
})

describe('world route helpers', () => {
  it('scroll target: the Play skill in this world, else its next playable skill; null when locked', () => {
    const [w1, w2, w3, w4] = curriculum().worlds
    expect(worldScrollTarget(w3, 31)).toBe(31)
    expect(worldScrollTarget(w2, 31)).toBe(20) // stars 2 < 3: replay to master
    expect(worldScrollTarget(w1, 31)).toBe(11) // all mastered: the last unlocked
    expect(worldScrollTarget(w4, 31)).toBeNull()
    expect(worldScrollTarget({ skills: [skill(1, { unlocked: true, stars: 3 }), skill(2, { unlocked: true })] }, 99)).toBe(2)
  })
  it('previous / next worlds', () => {
    const ws = curriculum().worlds
    expect(worldNeighbours(ws, 'numbers')).toMatchObject({ prev: null, next: { key: 'addition_subtraction' }, index: 0 })
    expect(worldNeighbours(ws, 'percent_ratio')).toMatchObject({ prev: { key: 'fractions_decimals' }, next: null, index: 4 })
    expect(worldNeighbours(ws, 'nope')).toEqual({ prev: null, next: null, index: -1 })
  })
  it('swipes: long and mostly horizontal only', () => {
    expect(swipeDirection(-120, 10)).toBe(1)
    expect(swipeDirection(120, -10)).toBe(-1)
    expect(swipeDirection(40, 0)).toBe(0)
    expect(swipeDirection(-100, 80)).toBe(0)
  })
  it('the app router has /learn/world/<key>, logged in only', () => {
    const r = appRouter.resolve('/learn/world/percent_ratio')
    expect(r.name).toBe('learn-world')
    expect(r.meta.auth).toBe(true)
    expect(appRouter.resolve('/learn/world/Bad-Key!').name).not.toBe('learn-world')
  })
})

// ---------------------------------------------------------------- the account choice
describe('switch persistence (PATCH /me learn_view)', () => {
  it('applies at once and saves on the account', async () => {
    setActivePinia(createPinia())
    const calls = routeFetch([{ method: 'PATCH', path: '/me', body: { user: user({ learn_view: 'map' }) } }])
    const auth = useAuthStore()
    auth.setUser(user({ learn_view: null }) as never)
    const p = auth.setLearnView('map')
    expect(auth.user?.learn_view).toBe('map')
    await p
    expect(calls).toEqual([{ method: 'PATCH', path: '/me', body: { learn_view: 'map' } }])
    expect(auth.user?.learn_view).toBe('map')
  })
  it('keeps the choice for this visit when saving fails or an older API drops the field', async () => {
    setActivePinia(createPinia())
    routeFetch([{ method: 'PATCH', path: '/me', status: 500, body: { error: 'internal' } }])
    const auth = useAuthStore()
    auth.setUser(user() as never)
    await auth.setLearnView('planets')
    expect(auth.user?.learn_view).toBe('planets')
    routeFetch([{ method: 'PATCH', path: '/me', body: { user: user() } }])
    await auth.setLearnView('map')
    expect(auth.user?.learn_view).toBe('map')
  })
  it('back to automatic sends an explicit null (omitting the field would leave it unchanged)', async () => {
    setActivePinia(createPinia())
    const calls = routeFetch([{ method: 'PATCH', path: '/me', body: { user: user({ learn_view: null }) } }])
    const auth = useAuthStore()
    auth.setUser(user({ learn_view: 'map' }) as never)
    await auth.setLearnView(null)
    expect(calls).toEqual([{ method: 'PATCH', path: '/me', body: { learn_view: null } }])
    expect(auth.user?.learn_view).toBeNull()
  })
  it('no call when nothing changes', async () => {
    setActivePinia(createPinia())
    const calls = routeFetch([])
    const auth = useAuthStore()
    auth.setUser(user({ learn_view: 'map' }) as never)
    await auth.setLearnView('map')
    expect(calls).toEqual([])
  })
})

// ---------------------------------------------------------------- /learn integration
const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView v-slot="{ Component, route }"><component :is="Component" :key="route.path" /></RouterView>' })
function makeRouter(): Router {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', name: 'learn', component: LearnView },
      { path: '/learn/world/:worldKey', name: 'learn-world', component: LearnView, props: (r) => ({ worldKey: String(r.params.worldKey) }) },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      { path: '/exam/:worldKey', name: 'exam', component: Dummy },
      { path: '/mistakes', name: 'mistakes', component: Dummy },
      { path: '/daily', name: 'daily', component: Dummy },
      { path: '/suggestions', name: 'suggestions', component: Dummy },
    ],
  })
}
async function mountAt(path: string, o: { pref?: string | null; cur?: { worlds: W[] }; extra?: Route[] } = {}) {
  const calls = routeFetch([
    { path: '/curriculum', body: o.cur ?? curriculum() },
    { method: 'PATCH', path: '/me', body: { user: user({ learn_view: 'map' }) } },
    { method: 'POST', path: '/content-updates/opened', body: { marked: 1 } },
    { method: 'POST', path: '/content-updates/seen', body: { marked: 1 } },
    ...(o.extra ?? []),
  ])
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = makeRouter()
  router.push(path)
  await router.isReady()
  useAuthStore().setUser(user({ learn_view: o.pref ?? null }) as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, calls, router }
}
const planetsOf = (w: VueWrapper) => w.findAll('[data-testid="planet"]')

describe('/learn: which view', () => {
  it('3 worlds reached and no choice: the planet overview, no map nodes', async () => {
    const { wrapper } = await mountAt('/learn')
    expect(wrapper.find('[data-testid="planets"]').exists()).toBe(true)
    expect(planetsOf(wrapper)).toHaveLength(5)
    expect(wrapper.find('.node').exists()).toBe(false)
    expect(wrapper.find('section.world').exists()).toBe(false)
    expect(wrapper.get('[data-testid="view-planets"]').attributes('aria-pressed')).toBe('true')
    expect(wrapper.get('[data-testid="view-map"]').attributes('aria-pressed')).toBe('false')
    wrapper.unmount()
  })
  it('a new player keeps the full map', async () => {
    const { wrapper } = await mountAt('/learn', { cur: beginner() })
    expect(wrapper.find('[data-testid="planets"]').exists()).toBe(false)
    expect(wrapper.findAll('section.world')).toHaveLength(5)
    expect(wrapper.find('.node').exists()).toBe(true)
    expect(wrapper.get('[data-testid="view-map"]').attributes('aria-pressed')).toBe('true')
    wrapper.unmount()
  })
  it('the saved choice wins: map for an advanced player, planets for a beginner', async () => {
    const a = await mountAt('/learn', { pref: 'map' })
    expect(a.wrapper.findAll('section.world')).toHaveLength(5)
    expect(a.wrapper.find('[data-testid="planets"]').exists()).toBe(false)
    a.wrapper.unmount()
    const b = await mountAt('/learn', { pref: 'planets', cur: beginner() })
    expect(planetsOf(b.wrapper)).toHaveLength(5)
    b.wrapper.unmount()
  })
  it('"Map" switches at once and is saved on the account; "Planets" switches back', async () => {
    const { wrapper, calls } = await mountAt('/learn')
    await wrapper.get('[data-testid="view-map"]').trigger('click')
    await flushPromises()
    expect(calls.filter((c) => c.method === 'PATCH')).toEqual([{ method: 'PATCH', path: '/me', body: { learn_view: 'map' } }])
    expect(wrapper.findAll('section.world')).toHaveLength(5)
    expect(wrapper.find('[data-testid="planets"]').exists()).toBe(false)
    expect(wrapper.get('[data-testid="view-map"]').attributes('aria-pressed')).toBe('true')
    const later = routeFetch([{ method: 'PATCH', path: '/me', body: { user: user({ learn_view: 'planets' }) } }])
    await wrapper.get('[data-testid="view-planets"]').trigger('click')
    await flushPromises()
    expect(later.filter((c) => c.method === 'PATCH').map((c) => c.body)).toEqual([{ learn_view: 'planets' }])
    expect(planetsOf(wrapper)).toHaveLength(5)
    wrapper.unmount()
  })
  it('the switch is a labelled group of two toggle buttons', async () => {
    const { wrapper } = await mountAt('/learn')
    const g = wrapper.get('[data-testid="view-switch"]')
    expect(g.attributes('role')).toBe('group')
    expect(g.attributes('aria-label')).toBe('How to show your worlds')
    expect(g.findAll('button').map((b) => b.text())).toEqual(['Planets', 'Map'])
    wrapper.unmount()
  })
})

describe('/learn: the planets', () => {
  it('one link per world, in order, to its own map; locked planets too (never a dead tap)', async () => {
    const { wrapper } = await mountAt('/learn')
    const links = planetsOf(wrapper)
    expect(links.map((l) => l.attributes('href'))).toEqual([
      '/learn/world/numbers',
      '/learn/world/addition_subtraction',
      '/learn/world/multiplication_division',
      '/learn/world/fractions_decimals',
      '/learn/world/percent_ratio',
    ])
    expect(wrapper.get('.planet-grid').element.tagName).toBe('OL')
    wrapper.unmount()
  })
  it('states: completed medal, skipped badge, current glow + Continue, locked lock + hint, New', async () => {
    const { wrapper } = await mountAt('/learn')
    const items = wrapper.findAll('li.planet')
    expect(items.map((i) => i.attributes('data-state'))).toEqual(['completed', 'open', 'current', 'locked', 'locked'])
    expect(items[0].find('[data-testid="planet-medal"]').exists()).toBe(true)
    expect(items[1].get('[data-testid="planet-skipped"]').text()).toContain('Skipped by exam')
    expect(items[2].get('[data-testid="planet-continue"]').text()).toBe('Continue')
    expect(items[2].find('.pa-current').exists()).toBe(true)
    expect(items[3].find('[data-testid="planet-lock"]').exists()).toBe(true)
    expect(items[3].find('.pa-locked').exists()).toBe(true)
    // world 3's exam can be taken now: the hint says so
    expect(items[3].text()).toContain('Finish world 3 or skip it with its exam')
    expect(items[4].text()).toContain('Finish world 4 to get here')
    expect(items[4].find('[data-testid="planet-new"]').text()).toBe('New')
    expect(items.filter((i) => i.find('[data-testid="planet-new"]').exists())).toHaveLength(1)
    // themed by the world's map colours
    expect(items[0].classes()).toContain('theme-violet')
    expect(items[2].classes()).toContain('theme-orange')
    expect(items[2].text()).toContain('2/9')
    wrapper.unmount()
  })
  it('screen readers: "World 3, Times, 2 of 9 stars, current world" and the rest in words', async () => {
    const { wrapper } = await mountAt('/learn')
    const labels = planetsOf(wrapper).map((l) => l.attributes('aria-label'))
    expect(labels[0]).toBe('World 1, Numbers, 6 of 6 stars, completed')
    expect(labels[1]).toBe('World 2, Adding, 5 of 9 stars, Skipped by exam')
    expect(labels[2]).toBe('World 3, Times, 2 of 9 stars, current world. Continue')
    expect(labels[3]).toBe('World 4, Fractions, 0 of 6 stars, locked. Finish world 3 or skip it with its exam')
    expect(labels[4]).toBe('World 5, Percent, 0 of 6 stars, locked, New. Finish world 4 to get here')
    // the planet drawing and the progress ring are decorative
    for (const svg of wrapper.findAll('.planet-art')) expect(svg.attributes('aria-hidden')).toBe('true')
    wrapper.unmount()
  })
  it('the progress ring follows stars / max', async () => {
    const { wrapper } = await mountAt('/learn')
    const items = wrapper.findAll('li.planet')
    expect(items[0].get('[data-testid="planet-progress"]').attributes('stroke-dasharray')).toBe('100 100')
    expect(items[2].get('[data-testid="planet-progress"]').attributes('stroke-dasharray')).toBe('22 100')
    expect(items[3].find('[data-testid="planet-progress"]').exists()).toBe(false)
    wrapper.unmount()
  })
  it('reduced motion: no orbiting moon on the current planet', async () => {
    const a = await mountAt('/learn')
    expect(a.wrapper.findAll('[data-testid="planet-orbit"]')).toHaveLength(1)
    a.wrapper.unmount()
    reducedMotion.value = true
    const b = await mountAt('/learn')
    expect(b.wrapper.find('[data-testid="planet-orbit"]').exists()).toBe(false)
    expect(b.wrapper.find('[data-testid="planet-continue"]').exists()).toBe(true)
    b.wrapper.unmount()
  })
  it('every map scene has its own planet art', () => {
    const shapes = new Set<string>()
    for (const scene of MAP_SCENES) {
      const w = mount(PlanetArt, { props: { scene, state: 'open', percent: 50 } })
      shapes.add(w.get('.pa-motif').html())
      w.unmount()
    }
    expect(shapes.size).toBe(MAP_SCENES.length)
  })
  it('the assigned strip and the notices stay above the grid', async () => {
    const { wrapper } = await mountAt('/learn', {
      extra: [
        { path: '/classes/assignments', body: { assignments: [{ id: 1, class_id: 1, class_name: '6B', kind: 'skill', skill_id: 31, skill_key: 's31', world_key: 'multiplication_division', title: { en: 'Skill 31' }, due_date: null, status: 'open', created_at: '2026-12-01T00:00:00Z' }] } },
        { path: '/content-updates/unseen', body: [{ id: 'u1', kind: 'world', world_key: 'percent_ratio', skill_keys: [], title: { en: 'New: World 5' }, body: { en: 'Percent' }, date: '2026-12-10' }] },
        { path: '/suggestions/unseen', body: [] },
      ],
    })
    await flushPromises()
    const html = wrapper.html()
    const grid = html.indexOf('data-testid="planets"')
    expect(grid).toBeGreaterThan(0)
    expect(html.indexOf('data-testid="content-update-notice"')).toBeGreaterThan(-1)
    expect(html.indexOf('data-testid="content-update-notice"')).toBeLessThan(grid)
    const strip = html.indexOf('data-testid="assigned-strip"')
    expect(strip).toBeGreaterThan(-1)
    expect(strip).toBeLessThan(grid)
    wrapper.unmount()
  })
  it('"Take me there" from the overview opens the world map at the new skill', async () => {
    const { wrapper, router, calls } = await mountAt('/learn', {
      extra: [
        { path: '/content-updates/unseen', body: [{ id: 'u2', kind: 'skills', world_key: 'percent_ratio', skill_keys: ['s50'], title: { en: 'New skills' }, body: { en: '' }, date: '2026-12-10' }] },
        { path: '/suggestions/unseen', body: [] },
      ],
    })
    await flushPromises()
    await wrapper.get('[data-testid="content-update-go"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe('/learn/world/percent_ratio?skill=50')
    await flushPromises()
    expect(wrapper.findAll('section.world')).toHaveLength(1)
    expect((document.activeElement as HTMLElement).dataset.skillId).toBe('50')
    expect(calls.some((c) => c.path === '/content-updates/opened')).toBe(true)
    wrapper.unmount()
  })
  it('after an exam pass (/learn?world=<key>) the overview opens that world', async () => {
    const { wrapper, router } = await mountAt('/learn?world=fractions_decimals')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/learn/world/fractions_decimals')
    wrapper.unmount()
  })
})

describe('/learn/world/<key>: one world', () => {
  it('only that world, its full map, with a back link to the overview', async () => {
    const { wrapper } = await mountAt('/learn/world/multiplication_division')
    const sections = wrapper.findAll('section.world')
    expect(sections).toHaveLength(1)
    expect(sections[0].find('h2').text()).toBe('Times')
    expect(sections[0].findAll('.node')).toHaveLength(3)
    expect(wrapper.find('[data-testid="planets"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="view-switch"]').exists()).toBe(false)
    expect(wrapper.get('h1').text()).toBe('World 3 of 5')
    const back = wrapper.get('[data-testid="world-back"]')
    expect(back.attributes('href')).toBe('/learn')
    expect(back.text()).toContain('All worlds')
    wrapper.unmount()
  })
  it('scrolls to the next playable skill of that world', async () => {
    const spy = vi.fn()
    Element.prototype.scrollIntoView = spy
    const { wrapper } = await mountAt('/learn/world/multiplication_division')
    expect(spy).toHaveBeenCalled()
    expect((spy.mock.contexts[0] as HTMLElement).dataset.skillId).toBe('31')
    wrapper.unmount()
  })
  it('previous / next world links with their names; none past either end', async () => {
    const { wrapper, router } = await mountAt('/learn/world/addition_subtraction')
    const prev = wrapper.get('[data-testid="world-prev"]')
    const next = wrapper.get('[data-testid="world-next"]')
    expect(prev.attributes('href')).toBe('/learn/world/numbers')
    expect(prev.attributes('aria-label')).toBe('Previous world: World 1, Numbers')
    expect(prev.text()).toContain('World 1')
    expect(next.attributes('href')).toBe('/learn/world/multiplication_division')
    expect(next.attributes('aria-label')).toBe('Next world: World 3, Times')
    await next.trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/learn/world/multiplication_division')
    expect(wrapper.get('section.world h2').text()).toBe('Times')
    wrapper.unmount()
    const first = await mountAt('/learn/world/numbers')
    expect(first.wrapper.find('[data-testid="world-prev"]').exists()).toBe(false)
    first.wrapper.unmount()
    const last = await mountAt('/learn/world/percent_ratio')
    expect(last.wrapper.find('[data-testid="world-next"]').exists()).toBe(false)
    last.wrapper.unmount()
  })
  it('swipe left / right goes to the next / previous world', async () => {
    const { wrapper, router } = await mountAt('/learn/world/addition_subtraction')
    const area = wrapper.get('.worlds')
    await area.trigger('touchstart', { touches: [{ clientX: 300, clientY: 200 }] })
    await area.trigger('touchend', { changedTouches: [{ clientX: 120, clientY: 210 }] })
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/learn/world/multiplication_division')
    const again = wrapper.get('.worlds')
    await again.trigger('touchstart', { touches: [{ clientX: 100, clientY: 200 }] })
    await again.trigger('touchend', { changedTouches: [{ clientX: 300, clientY: 190 }] })
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/learn/world/addition_subtraction')
    // a vertical scroll is not a swipe
    const v = wrapper.get('.worlds')
    await v.trigger('touchstart', { touches: [{ clientX: 100, clientY: 400 }] })
    await v.trigger('touchend', { changedTouches: [{ clientX: 200, clientY: 100 }] })
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/learn/world/addition_subtraction')
    wrapper.unmount()
  })
  it('a locked world opens in its locked state (locked nodes, its lock hint)', async () => {
    const { wrapper } = await mountAt('/learn/world/fractions_decimals')
    const s = wrapper.get('section.world')
    expect(s.classes()).toContain('locked')
    expect(s.findAll('button.node-locked')).toHaveLength(2)
    expect(s.text()).toContain('Locked')
    wrapper.unmount()
  })
  it('opening a new world clears its New badge on the server', async () => {
    const { wrapper, calls } = await mountAt('/learn/world/percent_ratio')
    expect(calls.filter((c) => c.path === '/content-updates/opened')).toEqual([{ method: 'POST', path: '/content-updates/opened', body: { world_keys: ['percent_ratio'] } }])
    expect(wrapper.find('[data-testid="new-world"]').exists()).toBe(false)
    wrapper.unmount()
  })
  it('an unknown world: a message and the way back', async () => {
    const { wrapper } = await mountAt('/learn/world/atlantis')
    expect(wrapper.get('[data-testid="world-not-found"]').text()).toBe('This world does not exist.')
    expect(wrapper.find('section.world').exists()).toBe(false)
    expect(wrapper.get('[data-testid="world-back"]').attributes('href')).toBe('/learn')
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- texts and styles
describe('5 languages', () => {
  const ALL = { en, es, eu, ca, gl }
  it('every planets text in every language; Catalan uses ’', () => {
    const keys = Object.keys(en.planets).sort()
    for (const [name, loc] of Object.entries(ALL)) {
      expect(Object.keys(loc.planets).sort(), name).toEqual(keys)
      for (const v of Object.values(loc.planets)) expect(String(v).trim(), name).not.toBe('')
    }
    expect(JSON.stringify(ca.planets)).not.toMatch(/\w'\w/)
    expect(ca.planets.lockedHintExam).toContain('’')
    expect(ca.planets.viewPlanets).toBe('Planetes')
  })
  it('the switch speaks each language', () => {
    for (const [loc, words] of [['es', ['Planetas', 'Mapa']], ['eu', ['Planetak', 'Mapa']], ['gl', ['Planetas', 'Mapa']]] as const) {
      applyLocale(loc)
      expect([i18n.global.t('planets.viewPlanets'), i18n.global.t('planets.viewMap')]).toEqual(words)
    }
    applyLocale('en')
  })
})

describe('layout and motion rules (CSS)', () => {
  const vue = readFileSync(resolve(process.cwd(), 'src/views/LearnView.vue'), 'utf8')
  const art = readFileSync(resolve(process.cwd(), 'src/components/PlanetArt.vue'), 'utf8')
  it('2 columns on phones, 3–4 on tablets, 5 on desktop, columns that can shrink (no sideways scroll)', () => {
    expect(vue).toMatch(/\.planet-grid \{[^}]*grid-template-columns: repeat\(2, minmax\(0, 1fr\)\)/)
    expect(vue).toMatch(/@media \(min-width: 560px\) \{\s*\.planet-grid \{\s*grid-template-columns: repeat\(3, minmax\(0, 1fr\)\)/)
    expect(vue).toMatch(/@media \(min-width: 760px\) \{\s*\.planet-grid \{\s*grid-template-columns: repeat\(4, minmax\(0, 1fr\)\)/)
    expect(vue).toMatch(/@media \(min-width: 1024px\) \{\s*\.planet-grid \{\s*grid-template-columns: repeat\(5, minmax\(0, 1fr\)\)/)
    expect(vue).toMatch(/\.planet-link \{[^}]*overflow-wrap: anywhere/)
  })
  it('the orbit animates only without reduced motion; no inline styles', () => {
    expect(art).toMatch(/@media \(prefers-reduced-motion: no-preference\) \{\s*\.pa-orbit/)
    expect(art).not.toMatch(/\sstyle=/)
    expect(art).not.toMatch(/<image|href=/)
  })
})
