/**
 * Cycle 19: suggestion status "applied" (suggestion #9) — badge on the suggestions page, the
 * one-time status-change notice on /learn, "Mark as applied" on /claude, older-API fallbacks,
 * texts in all five languages, and the theme-color consistency fix (index.html vs manifest).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { readFileSync } from 'node:fs'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { api } from '@/api/client'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { THEME_COLORS } from '@/utils/theme'
import { formatDateTime } from '@/utils/format'
import {
  appliedVersionProblem,
  canMarkApplied,
  canReview,
  countByStatus,
  dismissedNotices,
  effectiveCounts,
  suggestionNotice,
  suggestionStatus,
} from '@/utils/suggestions'
import { SUGGESTION_STATUSES } from '@/api/types'
import SuggestionChip from '@/components/SuggestionChip.vue'
import SuggestionNotice from '@/components/SuggestionNotice.vue'
import SuggestionsView from '@/views/SuggestionsView.vue'
import ClaudeView from '@/views/ClaudeView.vue'
import LearnView from '@/views/LearnView.vue'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const LOCALES = { en, es, eu, ca, gl }
const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })

function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/learn', name: 'learn', component: LearnView },
      { path: '/notice', name: 'notice', component: SuggestionNotice },
      { path: '/suggestions', name: 'suggestions', component: SuggestionsView },
      { path: '/claude', component: ClaudeView },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      { path: '/mistakes', name: 'mistakes', component: Dummy },
      { path: '/daily', name: 'daily', component: Dummy },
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

const sugg = (id: number, status: string, over: Record<string, unknown> = {}) => ({
  id,
  text: `Suggestion number ${id} with enough text`,
  status,
  reason: null,
  created_at: `2026-12-0${id}T10:00:00Z`,
  reviewed_at: status === 'pending' ? null : `2026-12-0${id}T12:00:00Z`,
  applied_at: null,
  applied_version: null,
  ...over,
})
const admin = (id: number, st: string, over: Record<string, unknown> = {}) => ({
  ...sugg(id, st, over),
  username: `user${id}`,
  locale: 'es',
})

beforeEach(() => {
  localStorage.clear()
  dismissedNotices.clear()
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- helpers
describe('suggestion helpers (applied)', () => {
  it('knows the applied status; unknown values stay pending', () => {
    expect(SUGGESTION_STATUSES).toEqual(['pending', 'accepted', 'rejected', 'applied'])
    expect(suggestionStatus({ status: 'applied' })).toBe('applied')
    expect(suggestionStatus({ status: 'shipped' })).toBe('pending')
    expect(countByStatus([{ status: 'applied' }, { status: 'accepted' }, { status: 'applied' }])).toEqual({
      pending: 0,
      accepted: 1,
      rejected: 0,
      applied: 2,
    })
  })

  it('effectiveCounts uses the server applied count, or counts the list (older API without it)', () => {
    const list = [{ status: 'applied' }, { status: 'pending' }]
    expect(effectiveCounts({ pending: 4, accepted: 2, rejected: 1, applied: 9 }, list)).toEqual({
      pending: 4, accepted: 2, rejected: 1, applied: 9, all: 16,
    })
    expect(effectiveCounts({ pending: 4, accepted: 2, rejected: 1 }, list)).toEqual({
      pending: 4, accepted: 2, rejected: 1, applied: 1, all: 8,
    })
    expect(effectiveCounts(null, list).all).toBe(2)
  })

  it('only accepted can be marked applied; applied is final (no accept/reject)', () => {
    expect(canMarkApplied({ status: 'accepted' })).toBe(true)
    for (const st of ['pending', 'rejected', 'applied', 'weird']) expect(canMarkApplied({ status: st })).toBe(false)
    expect(canReview({ status: 'applied' }, 'accepted')).toBe(false)
    expect(canReview({ status: 'applied' }, 'rejected')).toBe(false)
    expect(canReview({ status: 'accepted' }, 'rejected')).toBe(true)
    expect(canReview({ status: 'accepted' }, 'accepted')).toBe(false)
    expect(canReview({ status: 'pending' }, 'accepted')).toBe(true)
  })

  it('validates the optional version like the API (trimmed, ≤ 40 characters, no control chars)', () => {
    expect(appliedVersionProblem('')).toBeNull()
    expect(appliedVersionProblem('  a1b2c3d  ')).toBeNull()
    expect(appliedVersionProblem('x'.repeat(40))).toBeNull()
    expect(appliedVersionProblem('x'.repeat(41))).toBe('tooLong')
    expect(appliedVersionProblem(` ${'x'.repeat(40)} `)).toBeNull()
    expect(appliedVersionProblem('v1\u0007')).toBe('invalid')
  })

  it('picks the most exciting notice (applied > accepted > rejected) and counts the rest', () => {
    expect(suggestionNotice([])).toBeNull()
    expect(suggestionNotice([sugg(1, 'pending')])).toBeNull()
    const n = suggestionNotice([sugg(1, 'rejected'), sugg(2, 'applied'), sugg(3, 'accepted')])!
    expect(n.kind).toBe('applied')
    expect(n.first.id).toBe(2)
    expect(n.ids).toEqual([1, 2, 3])
    expect(n.more).toBe(2)
    expect(suggestionNotice([sugg(4, 'rejected'), sugg(5, 'accepted')])!.kind).toBe('accepted')
    expect(suggestionNotice([sugg(4, 'rejected')])).toMatchObject({ kind: 'rejected', more: 0 })
  })
})

// ---------------------------------------------------------------- api client
describe('api client (docs/API.md cycle 19)', () => {
  it('GET /suggestions/unseen, POST /suggestions/seen {ids}, POST /admin/suggestions/{id}/applied', async () => {
    const calls = routeFetch([
      { path: '/suggestions/unseen', body: [sugg(1, 'applied')] },
      { method: 'POST', path: '/suggestions/seen', body: { marked: 1 } },
      { method: 'POST', path: '/admin/suggestions/7/applied', body: { suggestion: admin(7, 'applied', { applied_version: 'abc' }) } },
    ])
    expect((await api.unseenSuggestions()).map((s) => s.id)).toEqual([1])
    expect(await api.markSuggestionsSeen([1])).toBe(1)
    expect((await api.markSuggestionApplied(7, 'abc')).status).toBe('applied')
    await api.markSuggestionApplied(7)
    expect(calls.map((c) => [c.method, c.path, c.body])).toEqual([
      ['GET', '/suggestions/unseen', undefined],
      ['POST', '/suggestions/seen', { ids: [1] }],
      ['POST', '/admin/suggestions/7/applied', { version: 'abc' }],
      ['POST', '/admin/suggestions/7/applied', {}],
    ])
  })
})

// ---------------------------------------------------------------- badge
describe('SuggestionChip / suggestions page badges', () => {
  const chip = (status: string, soon = false) =>
    mount(SuggestionChip, { props: { status, soon }, global: { plugins: [i18n] } })

  it('has a distinct "Applied ✓" badge; accepted reads "Accepted — coming soon" for the author', () => {
    const a = chip('applied', true)
    expect(a.text()).toBe('Applied ✓')
    expect(a.classes()).toContain('chip-applied')
    expect(chip('accepted', true).text()).toBe('Accepted — coming soon ✓')
    expect(chip('accepted').text()).toBe('Accepted ✓')
    expect(chip('accepted').classes()).toContain('chip-accepted')
    expect(chip('rejected', true).classes()).toContain('chip-rejected')
    expect(chip('pending', true).classes()).toContain('chip-pending')
  })

  it('the applied badge uses the teal tokens (WCAG AA tested in theme-contrast.spec.ts), not the accepted green', () => {
    const src = read('../src/components/SuggestionChip.vue')
    const block = src.match(/\.chip-applied \{([^}]*)\}/)![1]
    expect(block).toContain('var(--c-teal-soft)')
    expect(block).toContain('var(--c-teal-ink)')
    expect(read('./theme-contrast.spec.ts')).toContain("['teal-ink', 'teal-soft'")
  })

  it('shows date (24 h) and version for applied, "coming soon" for accepted', async () => {
    const appliedAt = '2026-12-07T21:05:00Z'
    const { wrapper } = await mountAt('/suggestions', [
      {
        path: '/suggestions/mine',
        body: [
          sugg(3, 'applied', { applied_at: appliedAt, applied_version: 'a1b2c3d' }),
          sugg(2, 'accepted'),
          sugg(1, 'pending'),
        ],
      },
    ])
    const items = wrapper.findAll('li.item')
    expect(items[0].find('.chip').text()).toBe('Applied ✓')
    const info = items[0].find('[data-testid="applied-info"]').text()
    expect(info).toContain(`Applied ${formatDateTime(appliedAt, 'en')}`)
    expect(info).toContain('in version a1b2c3d')
    expect(info).toMatch(/\b21:05\b|\b\d{2}:05\b/)
    expect(info).not.toMatch(/AM|PM/i)
    expect(items[1].find('.chip').text()).toBe('Accepted — coming soon ✓')
    expect(items[1].find('[data-testid="applied-info"]').exists()).toBe(false)
    wrapper.unmount()
  })

  it('older API: applied without the new fields shows the badge but no date/version line', async () => {
    const { wrapper } = await mountAt('/suggestions', [
      { path: '/suggestions/mine', body: [{ id: 1, text: 'Old API row text', status: 'applied', reason: null, created_at: '2026-12-01T10:00:00Z', reviewed_at: null }] },
    ])
    expect(wrapper.find('.chip').text()).toBe('Applied ✓')
    expect(wrapper.find('[data-testid="applied-info"]').exists()).toBe(false)
    wrapper.unmount()
  })

  it('version only (no date) still shows "in version …"', async () => {
    const { wrapper } = await mountAt('/suggestions', [
      { path: '/suggestions/mine', body: [sugg(1, 'applied', { applied_version: 'v2' })] },
    ])
    expect(wrapper.find('[data-testid="applied-info"]').text()).toContain('in version v2')
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- notice
describe('status-change notice on /learn (shown once)', () => {
  const learnRoutes = (unseen: unknown, seenStatus = 200): Route[] => [
    { path: '/curriculum', body: { worlds: [] } },
    { path: '/suggestions/unseen', body: unseen },
    { method: 'POST', path: '/suggestions/seen', status: seenStatus, body: { marked: 1 } },
  ]

  it('applied → "Your suggestion is now in MathClass! 🎉" with a link to the suggestions page', async () => {
    const { wrapper } = await mountAt('/learn', learnRoutes([sugg(2, 'applied')]))
    const n = wrapper.find('[data-testid="suggestion-notice"]')
    expect(n.exists()).toBe(true)
    expect(n.attributes('data-kind')).toBe('applied')
    expect(n.find('h2').text()).toBe('Your suggestion is now in MathClass! 🎉')
    expect(n.text()).toContain('Suggestion number 2')
    expect(n.find('[data-testid="suggestion-notice-link"]').attributes('href')).toBe('/suggestions')
    wrapper.unmount()
  })

  it.each([
    ['accepted', 'Good news: your suggestion was accepted!'],
    ['rejected', 'The team has answered your suggestion'],
  ])('%s → short notice', async (st, title) => {
    const { wrapper } = await mountAt('/learn', learnRoutes([sugg(1, st)]))
    expect(wrapper.find('[data-testid="suggestion-notice"] h2').text()).toBe(title)
    wrapper.unmount()
  })

  it('several changes → one notice with "and N more"', async () => {
    const { wrapper } = await mountAt('/learn', learnRoutes([sugg(1, 'accepted'), sugg(2, 'applied'), sugg(3, 'rejected')]))
    expect(wrapper.findAll('[data-testid="suggestion-notice"]')).toHaveLength(1)
    expect(wrapper.find('[data-testid="suggestion-notice-more"]').text()).toBe('…and 2 more updates')
    wrapper.unmount()
  })

  it.each(['suggestion-notice-close', 'suggestion-notice-ok'])('dismiss (%s) hides it and calls seen with every id', async (btn) => {
    const { wrapper, calls } = await mountAt('/learn', learnRoutes([sugg(1, 'accepted'), sugg(2, 'applied')]))
    await wrapper.find(`[data-testid="${btn}"]`).trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="suggestion-notice"]').exists()).toBe(false)
    const seen = calls.filter((c) => c.path === '/suggestions/seen')
    expect(seen).toEqual([{ method: 'POST', path: '/suggestions/seen', body: { ids: [1, 2] } }])
    wrapper.unmount()
  })

  it('following the link also marks them seen and navigates', async () => {
    const { wrapper, calls, router } = await mountAt('/learn', [
      ...learnRoutes([sugg(2, 'applied')]),
      { path: '/suggestions/mine', body: [sugg(2, 'applied')] },
    ])
    await wrapper.find('[data-testid="suggestion-notice-link"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/suggestions')
    expect(calls.some((c) => c.method === 'POST' && c.path === '/suggestions/seen')).toBe(true)
    wrapper.unmount()
  })

  it('shown once: after dismissing (server then returns []), revisiting shows nothing', async () => {
    let unseen: unknown[] = [sugg(2, 'applied')]
    const calls = routeFetch([])
    vi.stubGlobal(
      'fetch',
      vi.fn(async (url: string, init: RequestInit = {}) => {
        const path = url.replace(/^\/api/, '')
        calls.push({ method: init.method ?? 'GET', path, body: init.body ? JSON.parse(String(init.body)) : undefined })
        if (path === '/suggestions/unseen') return new Response(JSON.stringify(unseen))
        if (path === '/suggestions/seen') {
          unseen = []
          return new Response(JSON.stringify({ marked: 1 }))
        }
        return new Response(JSON.stringify({ worlds: [] }))
      }),
    )
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = makeRouter()
    router.push('/notice')
    await router.isReady()
    useAuthStore().setUser(user() as never)
    const w1 = mount(App, { global: { plugins: [pinia, router, i18n] } })
    await flushPromises()
    expect(w1.find('[data-testid="suggestion-notice"]').exists()).toBe(true)
    await w1.find('[data-testid="suggestion-notice-ok"]').trigger('click')
    await flushPromises()
    w1.unmount()
    const w2 = mount(App, { global: { plugins: [pinia, router, i18n] } })
    await flushPromises()
    expect(w2.find('[data-testid="suggestion-notice"]').exists()).toBe(false)
    w2.unmount()
  })

  it('not shown twice in the session even if the seen call failed; a later change still shows', async () => {
    const r1 = await mountAt('/notice', learnRoutes([sugg(2, 'accepted')], 500))
    await r1.wrapper.find('[data-testid="suggestion-notice-ok"]').trigger('click')
    await flushPromises()
    r1.wrapper.unmount()
    const r2 = await mountAt('/notice', learnRoutes([sugg(2, 'accepted')], 500))
    expect(r2.wrapper.find('[data-testid="suggestion-notice"]').exists()).toBe(false)
    r2.wrapper.unmount()
    const r3 = await mountAt('/notice', learnRoutes([sugg(2, 'applied')]))
    expect(r3.wrapper.find('[data-testid="suggestion-notice"]').attributes('data-kind')).toBe('applied')
    r3.wrapper.unmount()
  })

  it('does not auto-scroll away from a shown notice, but still scrolls when there is none', async () => {
    vi.useFakeTimers()
    try {
      const world = (n: number) => ({
        id: n, key: `w${n}`, title: { en: 'W' }, description: { en: '' }, unlocked: true,
        skills: [{ id: n, title: { en: 'S' }, unlocked: true, stars: 0, best_time_ms: null }],
      })
      const curriculum = { worlds: [world(1), world(2)] }
      const scrolls: unknown[] = []
      Element.prototype.scrollIntoView = function () {
        scrolls.push(1)
      }
      // unseen resolves late (after the 1st microtask rounds) -> must still be waited for
      const withNotice = await mountAt('/learn', [
        { path: '/curriculum', body: curriculum },
        { path: '/suggestions/unseen', body: [sugg(2, 'applied')] },
      ])
      await vi.advanceTimersByTimeAsync(5000)
      await flushPromises()
      expect(withNotice.wrapper.find('[data-testid="suggestion-notice"]').exists()).toBe(true)
      expect(scrolls).toHaveLength(0)
      withNotice.wrapper.unmount()
      const none = await mountAt('/learn', [
        { path: '/curriculum', body: curriculum },
        { path: '/suggestions/unseen', body: [] },
      ])
      await vi.advanceTimersByTimeAsync(5000)
      await flushPromises()
      expect(none.wrapper.find('[data-testid="suggestion-notice"]').exists()).toBe(false)
      expect(scrolls.length).toBeGreaterThan(0)
      none.wrapper.unmount()
    } finally {
      vi.useRealTimers()
    }
  })

  it('older API (404 on /suggestions/unseen) or nothing unseen → no notice, no seen call', async () => {
    for (const routes of [
      [{ path: '/curriculum', body: { worlds: [] } }],
      learnRoutes([]),
    ] as Route[][]) {
      const { wrapper, calls } = await mountAt('/learn', routes)
      expect(wrapper.find('[data-testid="suggestion-notice"]').exists()).toBe(false)
      expect(calls.some((c) => c.path === '/suggestions/seen')).toBe(false)
      wrapper.unmount()
    }
  })
})

// ---------------------------------------------------------------- /claude admin
describe('ClaudeView: Mark as applied', () => {
  const status = {
    status: { state: 'developing', cycle: 19, current_task: null, agents: {}, updated_at: '2026-12-07T10:00:00Z' },
    history: [],
    plans: [],
    control: { stop_requested: false, updated_at: '2026-12-07T10:00:00Z', updated_by: '' },
  }
  let list: ReturnType<typeof admin>[] = []
  const freshList = () => [
    admin(4, 'applied', { applied_at: '2026-12-07T09:00:00Z', applied_version: 'old1' }),
    admin(3, 'accepted'),
    admin(2, 'rejected', { reason: 'No' }),
    admin(1, 'pending'),
  ]
  beforeEach(() => {
    list = freshList()
  })
  const routes = (over: Partial<Record<'counts' | 'applied', unknown>> = {}, appliedStatus = 200): Route[] => [
    { path: '/claude/status', body: status },
    { path: '/health', body: { status: 'ok', version: 'c0ffee1' } },
    {
      path: '/admin/suggestions?status=all',
      body: { counts: 'counts' in over ? over.counts : { pending: 1, accepted: 1, rejected: 1, applied: 1 }, suggestions: list },
    },
    {
      method: 'POST',
      path: /^\/admin\/suggestions\/\d+\/applied$/,
      status: appliedStatus,
      body: appliedStatus === 200 ? (over.applied ?? { suggestion: admin(3, 'applied', { applied_at: '2026-12-07T20:00:00Z', applied_version: 'c0ffee1' }) }) : { error: 'suggestion_wrong_state', message: 'x' },
    },
  ]
  const item = (w: ReturnType<typeof mount>, id: number) => w.find(`.sugg-item[data-id="${id}"]`)

  it('applied filter and count; older API without counts.applied counts the list', async () => {
    const { wrapper } = await mountAt('/claude', routes(), { is_admin: true })
    const counts = () => Object.fromEntries(wrapper.findAll('.sugg-filter').map((b) => [b.attributes('data-filter'), b.find('.pill').text()]))
    expect(counts()).toEqual({ pending: '1', accepted: '1', rejected: '1', applied: '1', all: '4' })
    await wrapper.find('.sugg-filter[data-filter="applied"]').trigger('click')
    expect(wrapper.findAll('.sugg-item').map((i) => i.attributes('data-id'))).toEqual(['4'])
    expect(wrapper.find('.sugg-filter[data-filter="applied"]').text()).toContain('Applied')
    wrapper.unmount()
    const old = await mountAt('/claude', routes({ counts: { pending: 1, accepted: 1, rejected: 1 } }), { is_admin: true })
    expect(old.wrapper.find('.sugg-filter[data-filter="applied"] .pill').text()).toBe('1')
    old.wrapper.unmount()
  })

  it('"Mark as applied" only on accepted; applied rows have no review buttons and show date/version', async () => {
    const { wrapper } = await mountAt('/claude', routes(), { is_admin: true })
    await wrapper.find('.sugg-filter[data-filter="all"]').trigger('click')
    expect(item(wrapper, 3).find('.sg-applied').exists()).toBe(true)
    for (const id of [1, 2, 4]) expect(item(wrapper, id).find('.sg-applied').exists(), `id ${id}`).toBe(false)
    const applied = item(wrapper, 4)
    expect(applied.find('.sg-accept').exists()).toBe(false)
    expect(applied.find('.sg-reject').exists()).toBe(false)
    expect(applied.find('.sugg-applied').text()).toContain('in version old1')
    expect(item(wrapper, 3).find('.sg-reject').exists()).toBe(true)
    wrapper.unmount()
  })

  it('flow: default version (empty → server default, shown as the current one) → POST {} → row becomes applied', async () => {
    const { wrapper, calls } = await mountAt('/claude', routes(), { is_admin: true })
    await wrapper.find('.sugg-filter[data-filter="accepted"]').trigger('click')
    await item(wrapper, 3).find('.sg-applied').trigger('click')
    await flushPromises()
    const input = wrapper.find('#sg-version-3')
    expect(input.exists()).toBe(true)
    expect(input.attributes('placeholder')).toBe('c0ffee1')
    expect(wrapper.find('.sg-applied-form').text()).toContain('current version (c0ffee1)')
    await wrapper.find('.sg-applied-form').trigger('submit')
    // the server now lists it as applied (the view reloads after the POST)
    list[1] = admin(3, 'applied', { applied_at: '2026-12-07T20:00:00Z', applied_version: 'c0ffee1' })
    await flushPromises()
    expect(calls.filter((c) => c.method === 'POST' && c.path === '/admin/suggestions/3/applied').map((c) => c.body)).toEqual([{}])
    expect(wrapper.find('.sg-applied-form').exists()).toBe(false)
    await wrapper.find('.sugg-filter[data-filter="all"]').trigger('click')
    expect(item(wrapper, 3).find('.chip').classes()).toContain('chip-applied')
    expect(item(wrapper, 3).find('.sg-applied').exists()).toBe(false)
    wrapper.unmount()
  })

  it('flow: custom version is trimmed and sent; > 40 characters is blocked client-side', async () => {
    const { wrapper, calls } = await mountAt('/claude', routes(), { is_admin: true })
    await wrapper.find('.sugg-filter[data-filter="accepted"]').trigger('click')
    await item(wrapper, 3).find('.sg-applied').trigger('click')
    await wrapper.find('#sg-version-3').setValue('x'.repeat(41))
    await wrapper.find('.sg-applied-form').trigger('submit')
    await flushPromises()
    expect(wrapper.find('.sg-applied-form .sugg-err').text()).toBe('Use 40 characters at most.')
    expect(calls.some((c) => c.path.endsWith('/applied'))).toBe(false)
    await wrapper.find('#sg-version-3').setValue('  v1.2.3 ')
    await wrapper.find('.sg-applied-form').trigger('submit')
    await flushPromises()
    expect(calls.filter((c) => c.path === '/admin/suggestions/3/applied').map((c) => c.body)).toEqual([{ version: 'v1.2.3' }])
    wrapper.unmount()
  })

  it('409 suggestion_wrong_state is shown in the form', async () => {
    const { wrapper } = await mountAt('/claude', routes({}, 409), { is_admin: true })
    await wrapper.find('.sugg-filter[data-filter="accepted"]').trigger('click')
    await item(wrapper, 3).find('.sg-applied').trigger('click')
    await wrapper.find('.sg-applied-form').trigger('submit')
    await flushPromises()
    expect(wrapper.find('.sg-applied-form').text()).toContain('This suggestion has already changed')
    wrapper.unmount()
  })

  it('409 also refreshes the list and counts, and closes the form when the row is no longer accepted', async () => {
    const { wrapper, calls } = await mountAt('/claude', routes({}, 409), { is_admin: true })
    await wrapper.find('.sugg-filter[data-filter="accepted"]').trigger('click')
    await item(wrapper, 3).find('.sg-applied').trigger('click')
    const before = calls.filter((c) => c.path.startsWith('/admin/suggestions?')).length
    // meanwhile someone else applied it
    list[1] = admin(3, 'applied', { applied_at: '2026-12-07T20:00:00Z', applied_version: 'zz' })
    await wrapper.find('.sg-applied-form').trigger('submit')
    await flushPromises()
    expect(calls.filter((c) => c.path.startsWith('/admin/suggestions?')).length).toBe(before + 1)
    expect(wrapper.find('.sg-applied-form').exists()).toBe(false)
    expect(wrapper.text()).toContain('This suggestion has already changed')
    wrapper.unmount()
  })

  it('cancel closes the form without a request', async () => {
    const { wrapper, calls } = await mountAt('/claude', routes(), { is_admin: true })
    await wrapper.find('.sugg-filter[data-filter="accepted"]').trigger('click')
    await item(wrapper, 3).find('.sg-applied').trigger('click')
    await wrapper.find('.sg-applied-form .btn-ghost').trigger('click')
    expect(wrapper.find('.sg-applied-form').exists()).toBe(false)
    expect(calls.some((c) => c.path.endsWith('/applied'))).toBe(false)
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- texts
describe('texts in all five languages', () => {
  const NEW = [
    'suggestions.status.applied',
    'suggestions.acceptedSoon',
    'suggestions.appliedOn',
    'suggestions.inVersion',
    'suggestions.notice.appliedTitle',
    'suggestions.notice.acceptedTitle',
    'suggestions.notice.rejectedTitle',
    'suggestions.notice.label',
    'suggestions.notice.more',
    'suggestions.notice.link',
    'suggestions.notice.dismiss',
    'suggestions.notice.close',
    'claude.sugg.markApplied',
    'claude.sugg.versionLabel',
    'claude.sugg.versionHint',
    'claude.sugg.versionHintNoCurrent',
    'claude.sugg.versionTooLong',
    'claude.sugg.confirmApplied',
    'errors.suggestion_wrong_state',
  ]
  const get = (o: unknown, k: string) => k.split('.').reduce<unknown>((a, p) => (a as Record<string, unknown>)?.[p], o)

  it.each(Object.keys(LOCALES))('%s has every new text, with placeholders kept', (loc) => {
    const m = LOCALES[loc as keyof typeof LOCALES]
    for (const k of NEW) {
      const v = get(m, k)
      expect(typeof v, `${loc}: ${k}`).toBe('string')
      expect((v as string).trim(), `${loc}: ${k}`).not.toBe('')
    }
    expect(get(m, 'suggestions.appliedOn')).toContain('{date}')
    expect(get(m, 'suggestions.inVersion')).toContain('{version}')
    expect(get(m, 'claude.sugg.versionHint')).toContain('{version}')
    expect(get(m, 'claude.sugg.versionTooLong')).toContain('{max}')
    expect(get(m, 'suggestions.notice.appliedTitle')).toContain('🎉')
    expect(get(m, 'suggestions.notice.appliedTitle')).toContain('MathClass')
    expect((get(m, 'suggestions.notice.more') as string).split('|')).toHaveLength(2)
  })

  it('es, eu, ca, gl are translated (not English copies)', () => {
    for (const loc of ['es', 'eu', 'ca', 'gl'] as const)
      for (const k of NEW) expect(get(LOCALES[loc], k), `${loc}: ${k}`).not.toBe(get(en, k))
  })

  it('Catalan apostrophes inside words are ’ (not straight quotes)', () => {
    const block = read('../src/i18n/locales/ca.ts')
    for (const k of NEW) {
      const v = get(ca, k) as string
      expect(v, k).not.toMatch(/\w'\w/)
    }
    expect(get(ca, 'suggestions.notice.rejectedTitle')).toBe('L’equip ha respost el teu suggeriment')
    expect(block).not.toMatch(/"[^"\n]*\w'\w[^"\n]*"/)
  })

  it('renders the notice title and badge in every language', async () => {
    for (const loc of Object.keys(LOCALES) as (keyof typeof LOCALES)[]) {
      applyLocale(loc)
      const c = mount(SuggestionChip, { props: { status: 'applied' }, global: { plugins: [i18n] } })
      expect(c.text()).toBe(`${get(LOCALES[loc], 'suggestions.status.applied')} ✓`)
      expect(i18n.global.t('suggestions.notice.more', { n: 1 }, 1)).not.toContain('|')
      c.unmount()
    }
    applyLocale('en')
  })
})

// ---------------------------------------------------------------- theme-color (cycle 18 QA)
describe('theme-color: index.html matches the manifest (and the runtime sources)', () => {
  const html = read('../index.html')
  const manifest = JSON.parse(read('../public/manifest.webmanifest'))
  const meta = (scheme: 'light' | 'dark', src = html) =>
    src.match(new RegExp(`<meta name="theme-color" media="\\(prefers-color-scheme: ${scheme}\\)" content="(#[0-9a-fA-F]{6})"`))?.[1]

  it('dark meta = manifest dark theme_color; light meta = manifest theme_color', () => {
    expect(meta('dark')).toBeTruthy()
    expect(meta('dark')!.toLowerCase()).toBe(String(manifest.user_preferences.color_scheme_dark.theme_color).toLowerCase())
    expect(meta('light')!.toLowerCase()).toBe(String(manifest.theme_color).toLowerCase())
  })

  it('the same colours are used by theme.ts, theme-init.js and the offline page', () => {
    expect(THEME_COLORS.dark.toLowerCase()).toBe(meta('dark')!.toLowerCase())
    expect(THEME_COLORS.light.toLowerCase()).toBe(meta('light')!.toLowerCase())
    const init = read('../public/theme-init.js')
    expect(init).toContain(`'${THEME_COLORS.dark}'`)
    expect(init).toContain(`'${THEME_COLORS.light}'`)
    const offline = read('../pwa/offline.html')
    expect(meta('dark', offline)?.toLowerCase()).toBe(THEME_COLORS.dark.toLowerCase())
    expect(meta('light', offline)?.toLowerCase()).toBe(THEME_COLORS.light.toLowerCase())
  })
})
