/// <reference types="node" />
/**
 * Cycle 24 — world 12 (statistics & probability) on the map: the carnival-of-chance scene and
 * banner (light and dark), the die reward and its rolling celebration; and "New in MathClass":
 * the one-time content-update notice on /learn (queued with the suggestion notice, announced
 * politely, "Take me there"), and the "New" badges on the world header and new skill nodes.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { readFileSync } from 'node:fs'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { announcement, clearAnnouncement } from '@/composables/useAnnouncer'
import { MAP_SCENES, WORLD_THEMES, worldScene, worldTheme } from '@/utils/worlds'
import { barFlags, DIE_PIPS, MOTIFS, sceneLayout } from '@/utils/scenery'
import { CELEBRATION_STYLE, REWARD_SHAPES, rewardFor } from '@/utils/rewards'
import { contentNotice, dismissedUpdates, normalizeUpdates, pickNotice, updateTarget } from '@/utils/contentUpdates'
import { dismissedNotices } from '@/utils/suggestions'
import type { ContentUpdate } from '@/api/types'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'
import WorldCelebration from '@/components/WorldCelebration.vue'
import StarRow from '@/components/StarRow.vue'
import LearnView from '@/views/LearnView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { negativesPossible } from '@/utils/answer'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const LOCALES = { en, es, eu, ca, gl }

beforeEach(() => {
  localStorage.clear()
  dismissedUpdates.clear()
  dismissedNotices.clear()
  clearAnnouncement()
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- world 12 map
describe('world 12: carnival of chance', () => {
  it('statistics has its own scene, colour and icon', () => {
    expect(worldScene('statistics')).toBe('fairground')
    expect(MAP_SCENES).toContain('fairground')
    expect(worldTheme('statistics', 0)).toEqual({ name: 'magenta', icon: 'P(A)' })
    expect(WORLD_THEMES.filter((t) => t.name === 'magenta')).toHaveLength(1)
    expect(new Set(WORLD_THEMES.map((t) => t.icon)).size).toBe(WORLD_THEMES.length)
  })

  it('deterministic layout with its own motifs (never another scene’s drawing)', () => {
    const a = sceneLayout('fairground', 6)
    expect(sceneLayout('fairground', 6)).toEqual(a)
    for (const d of a.decor) expect(MOTIFS.fairground).toContain(d.kind)
    expect(new Set(a.decor.map((d) => d.kind)).size).toBeGreaterThanOrEqual(6)
    const others = new Set(Object.entries(MOTIFS).filter(([k]) => k !== 'fairground').flatMap(([, v]) => v))
    for (const m of MOTIFS.fairground) expect(others.has(m), m).toBe(false)
  })

  it('every motif is drawn, decorative, no inline styles, within the node budget', () => {
    const w = mount(WorldScenery, { props: { scene: 'fairground', count: 6 } })
    for (const kind of new Set(MOTIFS.fairground)) {
      const g = w.findAll(`g.m-${kind}`)
      expect(g.length, kind).toBeGreaterThan(0)
      expect(g[0].element.children.length, kind).toBeGreaterThan(0)
    }
    expect(w.find('svg').classes()).toContain('sc-fairground')
    expect(w.find('svg').attributes('aria-hidden')).toBe('true')
    expect(w.html()).not.toContain('style=')
    expect(w.element.querySelectorAll('*').length).toBeLessThan(600)
    w.unmount()
  })

  it('the bunting is a real bar chart and dice show real faces', () => {
    const flags = barFlags([10, 16, 8], 60, -14)
    expect(flags.map((f) => f.h)).toEqual([10, 16, 8])
    expect(flags.every((f) => f.y === -14)).toBe(true)
    // equal widths, in order, inside the rope
    expect(new Set(flags.map((f) => f.w)).size).toBe(1)
    expect(flags[0].x).toBeGreaterThanOrEqual(-30)
    expect(flags[2].x + flags[2].w).toBeLessThanOrEqual(30)
    expect(DIE_PIPS.map((p) => p.length)).toEqual([1, 2, 3, 4, 5, 6])
  })

  it('banner drawn and decorative', () => {
    const b = mount(WorldBanner, { props: { scene: 'fairground' } })
    const svg = b.find('svg')
    expect(svg.classes()).toContain('bn-fairground')
    expect(svg.attributes('aria-hidden')).toBe('true')
    expect(svg.element.querySelectorAll('*').length).toBeGreaterThan(25)
    expect(b.html()).not.toContain('style=')
    b.unmount()
  })

  it('light and dark palettes for the scene, banner, ground and world colour', () => {
    const sc = read('../src/components/WorldScenery.vue')
    const bn = read('../src/components/WorldBanner.vue')
    const lv = read('../src/views/LearnView.vue')
    expect(sc).toMatch(/\n\.sc-fairground \{/)
    expect(sc).toContain(":root[data-theme='dark'] .sc-fairground {")
    expect(bn).toMatch(/\n\.bn-fairground \{/)
    expect(bn).toContain(":root[data-theme='dark'] .bn-fairground {")
    expect(lv).toMatch(/\n\.scene-fairground \{/)
    expect(lv).toContain(":root[data-theme='dark'] .scene-fairground {")
    expect(lv).toMatch(/\n\.theme-magenta \{/)
    expect(lv).toContain(":root[data-theme='dark'] .theme-magenta {")
  })

  it('reward: a die, with its own rolling celebration', () => {
    expect(rewardFor('statistics')).toBe('die')
    expect(REWARD_SHAPES.die.length).toBe(2)
    expect(CELEBRATION_STYLE.die).toBe('roll')
    const s = mount(StarRow, { props: { stars: 2, world: 'statistics' }, global: { plugins: [i18n] } })
    expect(s.attributes('data-reward')).toBe('die')
    expect(s.attributes('aria-label')).toBe('2 of 3 stars')
    const c = mount(WorldCelebration, { props: { world: 'statistics' } })
    expect(c.get('[data-testid="world-celebration"]').classes()).toContain('cele-roll')
    expect(read('../src/components/WorldCelebration.vue')).toMatch(/@keyframes cele-roll \{/)
  })
})

// ---------------------------------------------------------------- content updates: pure parts
const upd = (id: string, over: Partial<ContentUpdate> = {}): ContentUpdate => ({
  id,
  date: '2026-12-10',
  kind: 'world',
  world_key: 'statistics',
  skill_keys: ['mean_median_mode', 'range_spread'],
  title: 'World 12 — Statistics & probability',
  body: 'Charts, averages and chance: six new skills.',
  ...over,
})

describe('content updates: helpers', () => {
  it('normalizes the API list (valid entries only, newest first)', () => {
    const list = normalizeUpdates([
      upd('a', { date: '2026-11-01' }),
      { id: '', title: 'x' },
      { id: 'no-title', title: '' },
      null,
      upd('b', { date: '2026-12-10', kind: 'weird' as never, skill_keys: [1, 'x'] as never }),
    ])
    expect(list.map((u) => u.id)).toEqual(['b', 'a'])
    expect(list[0].kind).toBe('world')
    expect(list[0].skill_keys).toEqual(['x'])
    expect(normalizeUpdates({ updates: [] })).toEqual([])
  })

  it('one notice for several updates: the newest, "and N more", every id; localized titles', () => {
    const n = contentNotice([upd('b'), upd('a', { title: { en: 'Old', es: 'Viejo' } })], 'es')!
    expect(n.title).toBe('World 12 — Statistics & probability')
    expect(n.more).toBe(1)
    expect(n.ids).toEqual(['b', 'a'])
    expect(contentNotice([upd('a', { title: { en: 'Old', es: 'Viejo' } })], 'es')!.title).toBe('Viejo')
    dismissedUpdates.add('b')
    expect(contentNotice([upd('b')], 'en')).toBeNull()
  })

  it('"Take me there": the first new skill (skills update) or the world', () => {
    const worlds = [
      { id: 11, key: 'calculus', skills: [{ id: 60, key: 'limits_basic' }] },
      { id: 12, key: 'statistics', skills: [{ id: 70, key: 'mean_median_mode' }, { id: 71, key: 'range_spread' }] },
    ]
    expect(updateTarget(upd('w'), worlds)).toEqual({ worldId: 12, skillId: null })
    expect(updateTarget(upd('s', { kind: 'skills', skill_keys: ['range_spread'] }), worlds)).toEqual({ worldId: 12, skillId: 71 })
    expect(updateTarget(upd('s', { kind: 'skills', world_key: null, skill_keys: ['limits_basic'] }), worlds)).toEqual({ worldId: 11, skillId: 60 })
    expect(updateTarget(upd('x', { world_key: 'future' , skill_keys: [] }), worlds)).toBeNull()
  })

  it('queue: never two notices; the suggestion first; the shown one stays until closed', () => {
    expect(pickNotice(null, 'pending', 'shown', false)).toBeNull()
    expect(pickNotice(null, 'pending', 'shown', true)).toBe('content')
    expect(pickNotice(null, 'shown', 'shown', false)).toBe('suggestion')
    expect(pickNotice(null, 'none', 'shown', false)).toBe('content')
    expect(pickNotice('content', 'shown', 'shown', true)).toBe('content')
    expect(pickNotice('content', 'shown', 'none', true)).toBe('suggestion')
    expect(pickNotice('suggestion', 'none', 'shown', true)).toBe('content')
    expect(pickNotice(null, 'none', 'none', true)).toBeNull()
  })

  it('texts in all five languages (Catalan with ’)', () => {
    for (const [name, loc] of Object.entries(LOCALES)) {
      const l = loc as typeof en
      for (const k of ['kicker', 'go', 'dismiss', 'close', 'more'] as const) expect(l.contentUpdate[k], `${name} ${k}`).toBeTruthy()
      for (const k of ['newPill', 'newWorld', 'newSkill'] as const) expect(l.learn[k], `${name} ${k}`).toBeTruthy()
    }
    expect(ca.contentUpdate.go).toBe('Porta-m’hi')
    expect(JSON.stringify(ca.contentUpdate) + JSON.stringify(ca.figure)).not.toMatch(/\w'\w/)
  })
})

// ---------------------------------------------------------------- /learn integration
const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })
function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', name: 'learn', component: LearnView },
      { path: '/suggestions', name: 'suggestions', component: Dummy },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      { path: '/mistakes', name: 'mistakes', component: Dummy },
      { path: '/daily', name: 'daily', component: Dummy },
    ],
  })
}
async function mountLearn(routes: Route[]) {
  const calls = routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = makeRouter()
  router.push('/learn')
  await router.isReady()
  useAuthStore().setUser(user() as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, calls }
}
const skill = (id: number, key: string, over: Record<string, unknown> = {}) => ({
  id, key, order: id, title: { en: `Skill ${key}` }, description: { en: '' }, unlocked: true, stars: 0, best_score: 0, best_time_ms: null, ...over,
})
const CURRICULUM = {
  worlds: [
    { id: 11, key: 'calculus', order: 11, title: { en: 'Calculus' }, description: { en: '' }, unlocked: true, skills: [skill(60, 'limits_basic', { stars: 3 })] },
    {
      id: 12, key: 'statistics', order: 12, title: { en: 'Statistics & probability' }, description: { en: '' }, unlocked: true, is_new: true,
      skills: [skill(70, 'mean_median_mode', { is_new: true }), skill(71, 'range_spread', { is_new: true, unlocked: false }), skill(72, 'read_charts')],
    },
  ],
}
const SUGG = { id: 3, text: 'Please add statistics questions', status: 'applied', reason: null, created_at: '2026-12-03T10:00:00Z', reviewed_at: null, applied_at: null, applied_version: null }
const routes = (o: { updates?: unknown; suggestions?: unknown } = {}): Route[] => [
  { path: '/curriculum', body: CURRICULUM },
  ...(o.updates !== undefined ? [{ path: '/content-updates/unseen', body: o.updates }] : []),
  ...(o.suggestions !== undefined ? [{ path: '/suggestions/unseen', body: o.suggestions }] : []),
  { method: 'POST', path: '/content-updates/seen', body: { marked: 1 } },
  { method: 'POST', path: '/content-updates/opened', body: { marked: 1 } },
  { method: 'POST', path: '/suggestions/seen', body: { marked: 1 } },
]
const notice = (w: ReturnType<typeof mount>) => w.find('[data-testid="content-update-notice"]')

describe('/learn: the content-update notice', () => {
  it('shown once with the server title, announced politely; "Got it" marks it seen', async () => {
    const { wrapper, calls } = await mountLearn(routes({ updates: [upd('2026-12-world-12')], suggestions: [] }))
    const n = notice(wrapper)
    expect(n.exists()).toBe(true)
    expect(n.get('h2').text()).toBe('World 12 — Statistics & probability')
    expect(n.text()).toContain("What's new")
    expect(n.text()).toContain('Charts, averages and chance')
    expect(n.get('[data-testid="content-update-go"]').text()).toBe('Take me there')
    expect(announcement.value).toBe('World 12 — Statistics & probability. Charts, averages and chance: six new skills.')
    await n.get('[data-testid="content-update-ok"]').trigger('click')
    await flushPromises()
    expect(notice(wrapper).exists()).toBe(false)
    expect(calls.filter((c) => c.path === '/content-updates/seen')).toEqual([{ method: 'POST', path: '/content-updates/seen', body: { ids: ['2026-12-world-12'] } }])
    wrapper.unmount()
    // same session, the server still lists it (seen call lost): not shown again
    const again = await mountLearn(routes({ updates: [upd('2026-12-world-12')], suggestions: [] }))
    expect(notice(again.wrapper).exists()).toBe(false)
    again.wrapper.unmount()
  })

  it('"Take me there" marks it seen, scrolls to the new world and focuses its heading', async () => {
    const scrolls: unknown[] = []
    window.scrollTo = ((o: unknown) => scrolls.push(o)) as typeof window.scrollTo
    const { wrapper, calls } = await mountLearn(routes({ updates: [upd('2026-12-world-12')], suggestions: [] }))
    await notice(wrapper).get('[data-testid="content-update-go"]').trigger('click')
    await flushPromises()
    expect(notice(wrapper).exists()).toBe(false)
    expect(calls.some((c) => c.method === 'POST' && c.path === '/content-updates/seen')).toBe(true)
    // going there opens the world; its "New" badge clears at once (cycle 25), not after a reload
    expect(calls.filter((c) => c.path === '/content-updates/opened')).toEqual([{ method: 'POST', path: '/content-updates/opened', body: { world_keys: ['statistics'] } }])
    expect(wrapper.find('[data-testid="new-world"]').exists()).toBe(false)
    // the skill badges stay until a skill is opened
    expect(wrapper.findAll('[data-testid="new-skill"]').length).toBeGreaterThan(0)
    expect(document.activeElement?.id).toBe('world-12')
    expect(scrolls.length).toBe(1)
    wrapper.unmount()
  })

  it('"Take me there" for new skills focuses the first new skill node', async () => {
    Element.prototype.scrollIntoView = vi.fn()
    const { wrapper } = await mountLearn(routes({ updates: [upd('2027-skills', { kind: 'skills', skill_keys: ['mean_median_mode'] })], suggestions: [] }))
    await notice(wrapper).get('[data-testid="content-update-go"]').trigger('click')
    await flushPromises()
    expect((document.activeElement as HTMLElement).dataset.skillId).toBe('70')
    wrapper.unmount()
  })

  it('queued with the suggestion notice: never two at once, the content notice after the first closes', async () => {
    const { wrapper } = await mountLearn(routes({ updates: [upd('2026-12-world-12')], suggestions: [SUGG] }))
    expect(wrapper.find('[data-testid="suggestion-notice"]').exists()).toBe(true)
    expect(notice(wrapper).exists()).toBe(false)
    // the queued notice is not announced while hidden
    expect(announcement.value).not.toContain('World 12')
    await wrapper.get('[data-testid="suggestion-notice-ok"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="suggestion-notice"]').exists()).toBe(false)
    expect(notice(wrapper).exists()).toBe(true)
    expect(announcement.value).toContain('World 12 — Statistics & probability.')
    wrapper.unmount()
  })

  it('a late suggestion never joins a content notice already on screen', async () => {
    vi.useFakeTimers()
    try {
      let release: (v: Response) => void = () => undefined
      const calls = routeFetch(routes({ updates: [upd('2026-12-world-12')] }))
      const routed = globalThis.fetch as unknown as (u: string, i?: RequestInit) => Promise<Response>
      vi.stubGlobal('fetch', vi.fn((url: string, init?: RequestInit) => (url.endsWith('/suggestions/unseen') ? new Promise<Response>((r) => (release = r)) : routed(url, init))))
      const pinia = createPinia()
      setActivePinia(pinia)
      const router = makeRouter()
      router.push('/learn')
      await router.isReady()
      useAuthStore().setUser(user() as never)
      const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
      await flushPromises()
      // the suggestion request hangs: nothing yet, then the content notice after the short wait
      expect(notice(wrapper).exists()).toBe(false)
      await vi.advanceTimersByTimeAsync(3000)
      expect(notice(wrapper).exists()).toBe(true)
      release(new Response(JSON.stringify([SUGG])))
      await flushPromises()
      expect(wrapper.find('[data-testid="suggestion-notice"]').exists()).toBe(false)
      await wrapper.get('[data-testid="content-update-close"]').trigger('click')
      await flushPromises()
      expect(wrapper.find('[data-testid="suggestion-notice"]').exists()).toBe(true)
      expect(calls.length).toBeGreaterThan(0)
      wrapper.unmount()
    } finally {
      vi.useRealTimers()
    }
  })

  it('no auto-scroll away from a shown content notice; still scrolls without one', async () => {
    vi.useFakeTimers()
    try {
      const scrolls: unknown[] = []
      Element.prototype.scrollIntoView = function () {
        scrolls.push(1)
      }
      const shown = await mountLearn(routes({ updates: [upd('2026-12-world-12')], suggestions: [] }))
      await vi.advanceTimersByTimeAsync(5000)
      expect(notice(shown.wrapper).exists()).toBe(true)
      expect(scrolls).toHaveLength(0)
      shown.wrapper.unmount()
      const none = await mountLearn(routes({ updates: [], suggestions: [] }))
      await vi.advanceTimersByTimeAsync(5000)
      expect(scrolls.length).toBeGreaterThan(0)
      none.wrapper.unmount()
    } finally {
      vi.useRealTimers()
    }
  })

  it('older API (404) → no notice, no seen call', async () => {
    const { wrapper, calls } = await mountLearn(routes({ suggestions: [] }))
    expect(notice(wrapper).exists()).toBe(false)
    expect(calls.some((c) => c.path === '/content-updates/seen')).toBe(false)
    wrapper.unmount()
  })
})

describe('/learn: "New" badges (text, not colour)', () => {
  it('on the new world header and on each new skill node, in the accessible name too', async () => {
    const { wrapper } = await mountLearn(routes({ updates: [], suggestions: [] }))
    const worlds = wrapper.findAll('section.world')
    expect(worlds[0].find('[data-testid="new-world"]').exists()).toBe(false)
    expect(worlds[1].get('[data-testid="new-world"]').text()).toBe('New')
    expect(worlds[1].attributes('data-scene')).toBe('fairground')
    expect(worlds[1].classes()).toContain('theme-magenta')
    const tags = worlds[1].findAll('[data-testid="new-skill"]')
    expect(tags.map((t) => t.text())).toEqual(['New', 'New'])
    const n70 = worlds[1].get('.node[data-skill-id="70"]')
    expect(n70.attributes('aria-label')).toBe('1. Lesson: New skill: Skill mean_median_mode — 0 of 3 stars')
    expect(worlds[1].get('.node[data-skill-id="71"]').attributes('aria-label')).toBe('2. New skill: Skill range_spread — Locked')
    expect(worlds[1].get('.node[data-skill-id="72"]').attributes('aria-label')).not.toContain('New')
    wrapper.unmount()
  })

  it('in Spanish', async () => {
    applyLocale('es')
    const { wrapper } = await mountLearn(routes({ updates: [], suggestions: [] }))
    expect(wrapper.get('[data-testid="new-world"]').text()).toBe('Nuevo')
    expect(wrapper.get('.node[data-skill-id="70"]').attributes('aria-label')).toContain('Habilidad nueva:')
    wrapper.unmount()
  })
})

describe('world 12 answers: the minus key only where an answer can be negative', () => {
  it('range_spread may be negative (a missing smallest value); probabilities and charts never', () => {
    expect(negativesPossible('statistics', '2, 5, 7, ?', 'range_spread')).toBe(true)
    for (const k of ['mean_median_mode', 'read_charts', 'pie_charts', 'probability_basic', 'combined_events'])
      expect(negativesPossible('statistics', '3 🔴, 5 🟦 → P(🟦) = ?', k), k).toBe(false)
    // a negative temperature in the list still shows it
    expect(negativesPossible('statistics', '4, −3, 7', 'mean_median_mode')).toBe(true)
  })
})
