/**
 * Cycle 23: the admin /claude page gets a tab menu (Status · Roadmap · Suggestions · History) with
 * hash deep links, WAI-ARIA tabs, badges, and a roadmap built from plans.json in file order
 * (Now / Next with "≈ cycle N" / Ideas, labelled as not fixed / Done collapsed).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { router as appRouter } from '@/router'
import { buildRoadmap, CLAUDE_TABS, planGroup, tabFromHash } from '@/utils/roadmap'
import type { Plan } from '@/api/types'
import ClaudeView from '@/views/ClaudeView.vue'
import ClaudeRoadmap from '@/components/claude/ClaudeRoadmap.vue'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const App = defineComponent({ template: '<RouterView />' })
const Dummy = defineComponent({ template: '<div class="dummy" />' })

const plan = (id: string, status: string, priority = 'medium'): Plan => ({
  id,
  title: `Plan ${id}`,
  description: `About ${id}`,
  priority,
  status,
})

/** File order on purpose: low before high, so a priority sort would reorder "Next". */
const PLANS: Plan[] = [
  plan('d1', 'done', 'high'),
  plan('d2', 'done', 'low'),
  plan('now', 'in_progress', 'high'),
  plan('n1', 'planned', 'low'),
  plan('n2', 'planned', 'high'),
  plan('n3', 'planned', 'medium'),
  plan('i1', 'idea', 'low'),
  plan('x1', 'someday', 'high'),
]

const statusBody = (over: Record<string, unknown> = {}) => ({
  status: { state: 'developing', cycle: 23, current_task: null, agents: {}, updated_at: '2026-12-09T10:00:00Z' },
  history: [
    { cycle: 22, title: 'Automated QA suite', summary: 'e2e', branch: 'cycle-22', commit: 'abcdef123456', merged_at: '2026-12-09T08:00:00Z', qa_rounds: 1 },
  ],
  plans: PLANS,
  control: { stop_requested: false, updated_at: '2026-12-09T10:00:00Z', updated_by: '' },
  ...over,
})

const adminSugg = (id: number, status: string) => ({
  id,
  text: `Suggestion number ${id} with enough text`,
  status,
  reason: null,
  created_at: `2026-12-0${id}T10:00:00Z`,
  reviewed_at: null,
  applied_at: null,
  applied_version: null,
  username: `user${id}`,
  locale: 'en',
})

const routes = (body = statusBody(), counts: Record<string, number> = { pending: 2, accepted: 1, rejected: 0, applied: 0 }): Route[] => [
  { path: '/claude/status', body },
  {
    path: '/admin/suggestions?status=all',
    body: { counts, suggestions: [adminSugg(1, 'pending'), adminSugg(2, 'pending'), adminSugg(3, 'accepted')] },
  },
]

let wrapper: VueWrapper | null = null

async function mountAt(path: string, r: Route[] = routes()): Promise<{ wrapper: VueWrapper; router: Router }> {
  routeFetch(r)
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/claude', component: ClaudeView },
    ],
  })
  router.push(path)
  await router.isReady()
  useAuthStore().setUser(user({ is_admin: true }) as never)
  wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, router }
}

const tabEl = (w: VueWrapper, id: string) => w.find(`[role="tab"][data-tab="${id}"]`)
const panelEl = (w: VueWrapper, id: string) => w.find(`#cpanel-${id}`)
const shown = (w: VueWrapper, id: string) => (panelEl(w, id).element as HTMLElement).style.display !== 'none'
const visiblePanels = (w: VueWrapper) => CLAUDE_TABS.filter((id) => shown(w, id))
const selectedTab = (w: VueWrapper) =>
  w.findAll('[role="tab"]').filter((t) => t.attributes('aria-selected') === 'true').map((t) => t.attributes('data-tab'))

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- pure helpers
describe('roadmap helpers', () => {
  it('tabFromHash: known hashes select their tab, anything else is Status', () => {
    expect(CLAUDE_TABS).toEqual(['status', 'roadmap', 'suggestions', 'history', 'teachers'])
    expect(tabFromHash('#roadmap')).toBe('roadmap')
    expect(tabFromHash('#Suggestions')).toBe('suggestions')
    expect(tabFromHash('history')).toBe('history')
    for (const h of ['', '#', '#nope', '#status-x', null, undefined]) expect(tabFromHash(h)).toBe('status')
  })

  it('groups by status; idea and unknown statuses are ideas', () => {
    expect(planGroup('in_progress')).toBe('now')
    expect(planGroup('In-Progress')).toBe('now')
    expect(planGroup('planned')).toBe('next')
    expect(planGroup('done')).toBe('done')
    expect(planGroup('idea')).toBe('ideas')
    for (const s of ['someday', '', null, undefined, 42]) expect(planGroup(s)).toBe('ideas')
  })

  it('keeps plans.json order (not priority) and estimates cycles after the one in progress', () => {
    const r = buildRoadmap(PLANS, 23)
    expect(r.now.map((p) => p.id)).toEqual(['now'])
    expect(r.next.map((n) => [n.plan.id, n.cycle])).toEqual([
      ['n1', 24],
      ['n2', 25],
      ['n3', 26],
    ])
    expect(r.ideas.map((p) => p.id)).toEqual(['i1', 'x1'])
    expect(r.done.map((p) => p.id)).toEqual(['d2', 'd1']) // newest first
    // the input is not mutated
    expect(PLANS[0].id).toBe('d1')
  })

  it('while idle status.cycle is the last finished cycle, so the next plan is cycle + 1; unknown cycle → no estimate', () => {
    const plans = PLANS.filter((p) => p.status !== 'in_progress')
    expect(buildRoadmap(plans, 23).next.map((n) => n.cycle)).toEqual([24, 25, 26])
    expect(buildRoadmap(PLANS, 0).next.map((n) => n.cycle)).toEqual([null, null, null])
    expect(buildRoadmap(PLANS, undefined).next.map((n) => n.cycle)).toEqual([null, null, null])
  })

  it('never crashes on a missing or odd plans list', () => {
    for (const bad of [null, undefined, [], [null, 3, 'x'] as unknown as Plan[]]) {
      expect(buildRoadmap(bad, 5)).toEqual({ now: [], next: [], ideas: [], done: [] })
    }
  })
})

// ---------------------------------------------------------------- tabs
describe('ClaudeView: tab menu', () => {
  it('Status is first and selected by default; WAI-ARIA wiring', async () => {
    const { wrapper } = await mountAt('/claude')
    const list = wrapper.find('[role="tablist"]')
    expect(list.exists()).toBe(true)
    expect(list.attributes('aria-label')).toBe('Sections of the Claude page')
    const tabs = wrapper.findAll('[role="tab"]')
    expect(tabs.map((t) => t.attributes('data-tab'))).toEqual(['status', 'roadmap', 'suggestions', 'history', 'teachers'])
    expect(tabs[0].find('.ctab-label').text()).toBe('Status')
    for (const t of tabs) {
      const id = t.attributes('data-tab')!
      expect(t.attributes('id')).toBe(`ctab-${id}`)
      expect(t.attributes('aria-controls')).toBe(`cpanel-${id}`)
      const panel = panelEl(wrapper, id)
      expect(panel.attributes('role')).toBe('tabpanel')
      expect(panel.attributes('aria-labelledby')).toBe(`ctab-${id}`)
    }
    expect(selectedTab(wrapper)).toEqual(['status'])
    expect(tabs.map((t) => t.attributes('tabindex'))).toEqual(['0', '-1', '-1', '-1', '-1'])
    expect(visiblePanels(wrapper)).toEqual(['status'])
    // the status panel holds the team status: state, task, control, agents
    const status = panelEl(wrapper, 'status')
    expect(status.find('.state-card').text()).toContain('Cycle 23')
    expect(status.find('.task-card').exists()).toBe(true)
    expect(status.find('.control-card').exists()).toBe(true)
    expect(status.findAll('.agent')).toHaveLength(5)
    expect(status.findAll('.agent h3').map((h) => h.text())).toEqual(['Manager', 'Backend', 'Frontend', 'Tester', 'Infra'])
  })

  it('clicking a tab selects it and writes the hash', async () => {
    const { wrapper, router } = await mountAt('/claude')
    await tabEl(wrapper, 'roadmap').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.hash).toBe('#roadmap')
    expect(selectedTab(wrapper)).toEqual(['roadmap'])
    expect(visiblePanels(wrapper)).toEqual(['roadmap'])
    expect(tabEl(wrapper, 'roadmap').attributes('tabindex')).toBe('0')
    expect(tabEl(wrapper, 'status').attributes('tabindex')).toBe('-1')
    await tabEl(wrapper, 'history').trigger('click')
    await flushPromises()
    expect(visiblePanels(wrapper)).toEqual(['history'])
    expect(panelEl(wrapper, 'history').text()).toContain('Automated QA suite')
  })

  it('arrow keys, Home and End move focus and selection (wrapping)', async () => {
    const { wrapper, router } = await mountAt('/claude')
    const press = async (id: string, key: string) => {
      await tabEl(wrapper, id).trigger('keydown', { key })
      await flushPromises()
    }
    ;(tabEl(wrapper, 'status').element as HTMLElement).focus()
    await press('status', 'ArrowRight')
    expect(selectedTab(wrapper)).toEqual(['roadmap'])
    expect(document.activeElement?.id).toBe('ctab-roadmap')
    expect(router.currentRoute.value.hash).toBe('#roadmap')
    await press('roadmap', 'End')
    // cycle 33: Teachers is the last tab
    expect(selectedTab(wrapper)).toEqual(['teachers'])
    expect(document.activeElement?.id).toBe('ctab-teachers')
    await press('teachers', 'ArrowRight')
    expect(selectedTab(wrapper)).toEqual(['status'])
    await press('status', 'ArrowLeft')
    expect(selectedTab(wrapper)).toEqual(['teachers'])
    await press('teachers', 'Home')
    expect(selectedTab(wrapper)).toEqual(['status'])
    expect(document.activeElement?.id).toBe('ctab-status')
    // other keys do nothing
    await press('status', 'a')
    expect(selectedTab(wrapper)).toEqual(['status'])
  })

  it('deep links select the tab; an unknown hash shows Status', async () => {
    for (const id of ['roadmap', 'suggestions', 'history', 'status']) {
      const { wrapper } = await mountAt(`/claude#${id}`)
      expect(selectedTab(wrapper)).toEqual([id])
      expect(visiblePanels(wrapper)).toEqual([id])
      wrapper.unmount()
    }
    const { wrapper: w } = await mountAt('/claude#whatever')
    expect(selectedTab(w)).toEqual(['status'])
    expect(visiblePanels(w)).toEqual(['status'])
  })

  it('back and forward follow the tabs', async () => {
    const { wrapper, router } = await mountAt('/claude')
    await tabEl(wrapper, 'roadmap').trigger('click')
    await flushPromises()
    await tabEl(wrapper, 'suggestions').trigger('click')
    await flushPromises()
    expect(selectedTab(wrapper)).toEqual(['suggestions'])
    router.back()
    await vi.waitFor(() => expect(selectedTab(wrapper)).toEqual(['roadmap']))
    router.back()
    await vi.waitFor(() => expect(selectedTab(wrapper)).toEqual(['status']))
    router.forward()
    await vi.waitFor(() => expect(selectedTab(wrapper)).toEqual(['roadmap']))
    expect(visiblePanels(wrapper)).toEqual(['roadmap'])
  })

  it('badges: planned count on Roadmap, pending suggestions on Suggestions (with accessible text)', async () => {
    const { wrapper } = await mountAt('/claude')
    expect(tabEl(wrapper, 'roadmap').find('.ctab-badge').text()).toBe('3')
    expect(tabEl(wrapper, 'roadmap').find('.sr-only').text()).toBe('(3 planned)')
    expect(tabEl(wrapper, 'suggestions').find('.ctab-badge').text()).toBe('2')
    expect(tabEl(wrapper, 'suggestions').find('.sr-only').text()).toBe('(2 pending)')
    expect(tabEl(wrapper, 'status').find('.ctab-badge').exists()).toBe(false)
    expect(tabEl(wrapper, 'history').find('.ctab-badge').exists()).toBe(false)
  })

  it('no badge when nothing is planned or pending', async () => {
    const { wrapper } = await mountAt(
      '/claude',
      routes(statusBody({ plans: [plan('d', 'done')] }), { pending: 0, accepted: 1, rejected: 0, applied: 0 }),
    )
    expect(tabEl(wrapper, 'roadmap').find('.ctab-badge').exists()).toBe(false)
    expect(tabEl(wrapper, 'suggestions').find('.ctab-badge').exists()).toBe(false)
  })

  it('the Suggestions tab keeps the review block (filters and items)', async () => {
    const { wrapper } = await mountAt('/claude#suggestions')
    const panel = panelEl(wrapper, 'suggestions')
    expect(panel.findAll('.sugg-filter')).toHaveLength(5)
    expect(panel.findAll('.sugg-item').map((i) => i.attributes('data-id'))).toEqual(['2', '1'])
  })
})

// ---------------------------------------------------------------- roadmap
describe('ClaudeView: roadmap', () => {
  it('Now · Next · Ideas in that order, file order, estimates, priority pills, ideas label, done collapsed', async () => {
    const { wrapper } = await mountAt('/claude#roadmap')
    const panel = panelEl(wrapper, 'roadmap')
    expect(panel.find('.rm-note').text()).toBe(
      'The order and the cycle estimates are tentative: they change as suggestions and bugs come in.',
    )
    expect(panel.findAll('[data-group]').map((g) => g.attributes('data-group'))).toEqual(['now', 'next', 'ideas', 'done'])
    expect(panel.findAll('[data-group] > h2').map((h) => h.text())).toEqual(['Now', 'Next', 'Ideas'])

    const now = panel.find('[data-group="now"]')
    expect(now.findAll('.plan').map((p) => p.attributes('data-plan-id'))).toEqual(['now'])
    expect(now.find('.est-now').text()).toBe('Cycle 23')

    const next = panel.find('[data-group="next"]')
    const items = next.findAll('.plan')
    expect(items.map((p) => p.attributes('data-plan-id'))).toEqual(['n1', 'n2', 'n3'])
    expect(items.map((p) => p.find('[data-testid="estimate"]').text())).toEqual(['≈ cycle 24', '≈ cycle 25', '≈ cycle 26'])
    expect(items.map((p) => p.find('.prio').text())).toEqual(['Low', 'High', 'Medium'])
    expect(items[0].find('.plan-desc').text()).toBe('About n1')

    const ideas = panel.find('[data-group="ideas"]')
    expect(ideas.find('[data-testid="ideas-label"]').text()).toContain('Not fixed — may change or be dropped')
    expect(ideas.find('ul').attributes('aria-describedby')).toBe('rm-ideas-label')
    expect(ideas.findAll('.plan').map((p) => p.attributes('data-plan-id'))).toEqual(['i1', 'x1'])

    const done = panel.find('details[data-group="done"]')
    expect((done.element as HTMLDetailsElement).open).toBe(false)
    expect(done.find('summary').text()).toBe('Done (2)')
    expect(done.findAll('.plan').map((p) => p.attributes('data-plan-id'))).toEqual(['d2', 'd1'])
  })

  it('friendly empty state when there are no plans (missing plans.json)', async () => {
    const { wrapper } = await mountAt('/claude#roadmap', routes(statusBody({ plans: [] })))
    const panel = panelEl(wrapper, 'roadmap')
    expect(panel.find('[data-testid="roadmap-empty"]').text()).toBe(
      'No plans yet: the roadmap appears here once the team writes its plans.',
    )
    expect(panel.find('[data-group]').exists()).toBe(false)
  })

  it('empty groups say so; no Done section without done plans', () => {
    const w = mount(ClaudeRoadmap, { props: { plans: [plan('d', 'done')], cycle: 3 }, global: { plugins: [i18n] } })
    expect(w.find('[data-group="now"] .rm-empty').text()).toBe('Nothing in progress right now.')
    expect(w.find('[data-group="next"] .rm-empty').text()).toBe('Nothing planned yet.')
    expect(w.find('[data-group="ideas"] .rm-empty').text()).toBe('No ideas written down yet.')
    w.unmount()
    const w2 = mount(ClaudeRoadmap, { props: { plans: [plan('i', 'idea')], cycle: 3 }, global: { plugins: [i18n] } })
    expect(w2.find('details').exists()).toBe(false)
    expect(w2.find('[data-group="ideas"] .plan').exists()).toBe(true)
    w2.unmount()
  })

  it('works in another language', async () => {
    applyLocale('es')
    const w = mount(ClaudeRoadmap, { props: { plans: PLANS, cycle: 23 }, global: { plugins: [i18n] } })
    expect(w.find('[data-testid="estimate"]').text()).toBe('≈ ciclo 24')
    expect(w.find('[data-testid="ideas-label"]').text()).toContain('No es definitivo')
    expect(w.find('summary').text()).toBe('Hecho (2)')
    w.unmount()
  })
})

// ---------------------------------------------------------------- texts and router
describe('cycle 23 texts and scrolling', () => {
  const LOCALES = { en, es, eu, ca, gl }
  const get = (o: unknown, path: string) => path.split('.').reduce<unknown>((a, k) => (a as Record<string, unknown>)?.[k], o)

  it('every new key exists in all five languages, with its placeholders', () => {
    const keys = [
      'claude.tabs.label', 'claude.tabs.status', 'claude.tabs.roadmap', 'claude.tabs.suggestions', 'claude.tabs.history',
      'claude.tabs.plannedCount', 'claude.tabs.pendingCount',
      'claude.roadmap.note', 'claude.roadmap.now', 'claude.roadmap.next', 'claude.roadmap.ideas', 'claude.roadmap.notFixed',
      'claude.roadmap.estimate', 'claude.roadmap.done', 'claude.roadmap.emptyNow', 'claude.roadmap.emptyNext',
      'claude.roadmap.emptyIdeas', 'claude.roadmap.empty',
    ]
    for (const [name, m] of Object.entries(LOCALES)) {
      for (const k of keys) expect(typeof get(m, k), `${name}: ${k}`).toBe('string')
      for (const k of ['claude.tabs.plannedCount', 'claude.tabs.pendingCount', 'claude.roadmap.estimate', 'claude.roadmap.done'])
        expect(get(m, k), `${name}: ${k}`).toContain('{n}')
      expect(String(get(m, 'claude.roadmap.estimate'))).toMatch(/^≈ /)
    }
    expect(String(get(ca, 'claude.roadmap.note'))).not.toContain("'")
  })

  it('switching tabs on /claude never scrolls; other hashes still scroll to their target', async () => {
    const sb = appRouter.options.scrollBehavior!
    type To = Parameters<typeof sb>[0]
    const r = (path: string, hash = '') => appRouter.resolve({ path, hash }) as unknown as To
    expect(await sb(r('/claude', '#roadmap'), r('/claude'), null)).toBe(false)
    expect(await sb(r('/claude', '#history'), r('/learn'), null)).toEqual({ top: 0 })
    expect(await sb(r('/claude', '#roadmap'), r('/claude'), { left: 0, top: 120 })).toEqual({ left: 0, top: 120 })
    expect(await sb(r('/learn'), r('/claude'), null)).toEqual({ top: 0 })
  })
})
