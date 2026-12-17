import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, nextTick } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { api } from '@/api/client'
import { router as appRouter, guardDecision } from '@/router'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { durationParts, formatDuration } from '@/utils/format'
import { nextSkillAfter, showUnlockHint } from '@/utils/worlds'
import {
  canSubmitReview,
  countByStatus,
  sortSuggestions,
  suggestionLength,
  suggestionProblem,
  suggestionStatus,
} from '@/utils/suggestions'
import AppHeader from '@/components/AppHeader.vue'
import AppFooter from '@/components/AppFooter.vue'
import NewBadgesDialog from '@/components/NewBadgesDialog.vue'
import LearnView from '@/views/LearnView.vue'
import PracticeView from '@/views/PracticeView.vue'
import ProfileView from '@/views/ProfileView.vue'
import SuggestionsView from '@/views/SuggestionsView.vue'
import ClaudeView from '@/views/ClaudeView.vue'
import type { Badge, Locale } from '@/api/types'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })

function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/learn', name: 'learn', component: LearnView },
      { path: '/badges', component: Dummy },
      { path: '/leaderboard', component: Dummy },
      { path: '/friends', component: Dummy },
      { path: '/profile', component: ProfileView },
      { path: '/suggestions', component: SuggestionsView },
      { path: '/claude', component: ClaudeView },
      { path: '/change-password', component: Dummy },
      { path: '/login', component: Dummy },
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

async function mountAt(path: string, routes: Route[], u: Record<string, unknown> = {}, component: unknown = App) {
  const calls = routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = makeRouter()
  router.push(path)
  await router.isReady()
  const auth = useAuthStore()
  auth.setUser(user(u) as never)
  const wrapper = mount(component as never, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, calls, router, auth }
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
describe('formatDuration / durationParts', () => {
  it('formats mm:ss, h:mm:ss past an hour, rounding down', () => {
    expect(formatDuration(0)).toBe('00:00')
    expect(formatDuration(5_999)).toBe('00:05')
    expect(formatDuration(83_500)).toBe('01:23')
    expect(formatDuration(600_000)).toBe('10:00')
    expect(formatDuration(3_725_000)).toBe('1:02:05')
  })
  it('shows a dash for missing or invalid values', () => {
    for (const v of [null, undefined, NaN, -1, Infinity]) expect(formatDuration(v as number)).toBe('—')
  })
  it('gives minutes/seconds for spoken labels', () => {
    expect(durationParts(83_500)).toEqual({ m: 1, s: 23 })
    expect(durationParts(-5)).toEqual({ m: 0, s: 0 })
  })
})

describe('unlock helpers (2-star rule)', () => {
  const worlds = [
    { skills: [{ id: 1, unlocked: true }, { id: 2, unlocked: false }] },
    { skills: [] },
    { skills: [{ id: 3, unlocked: false }] },
  ]
  it('finds the next skill in the world, then across worlds', () => {
    expect(nextSkillAfter(worlds, 1)?.id).toBe(2)
    expect(nextSkillAfter(worlds, 2)?.id).toBe(3)
    expect(nextSkillAfter(worlds, 3)).toBeNull()
    expect(nextSkillAfter(worlds, 99)).toBeUndefined()
  })
  it('hints "get 2 stars" only for 1-star sessions while the next skill is locked', () => {
    expect(showUnlockHint(1, { unlocked: false })).toBe(true)
    expect(showUnlockHint(1, undefined)).toBe(true) // curriculum unknown
    expect(showUnlockHint(1, { unlocked: true })).toBe(false) // already unlocked (e.g. grandfathered)
    expect(showUnlockHint(1, null)).toBe(false) // last skill
    expect(showUnlockHint(0, { unlocked: false })).toBe(false)
    expect(showUnlockHint(2, { unlocked: false })).toBe(false)
  })
})

describe('suggestion helpers', () => {
  it('counts characters after trimming (code points, like the server)', () => {
    expect(suggestionLength('  hola  ')).toBe(4)
    expect(suggestionLength('😀😀')).toBe(2)
    expect(suggestionProblem('   short   ')).toBe('tooShort')
    expect(suggestionProblem('1234567890')).toBeNull()
    expect(suggestionProblem('x'.repeat(1000))).toBeNull()
    expect(suggestionProblem('x'.repeat(1001))).toBe('tooLong')
  })
  it('normalises status, counts and sorts newest first', () => {
    expect(suggestionStatus({ status: 'weird' })).toBe('pending')
    const list = [
      { id: 1, status: 'accepted', created_at: '2026-12-01T00:00:00Z' },
      { id: 2, status: 'pending', created_at: '2026-12-03T00:00:00Z' },
      { id: 3, status: 'rejected', created_at: '2026-12-03T00:00:00Z' },
    ]
    expect(countByStatus(list)).toEqual({ pending: 1, accepted: 1, rejected: 1, applied: 0 })
    expect(sortSuggestions(list).map((s) => s.id)).toEqual([3, 2, 1])
  })
  it('rejecting needs a reason, accepting does not', () => {
    expect(canSubmitReview('rejected', '   ')).toBe(false)
    expect(canSubmitReview('rejected', 'Already planned')).toBe(true)
    expect(canSubmitReview('accepted', '')).toBe(true)
  })
})

describe('api client: suggestions (docs/API.md shapes)', () => {
  it('unwraps {suggestion}, bare arrays and {counts, suggestions}', async () => {
    const s = { id: 7, text: 'More games please', status: 'pending', reason: null, created_at: 'x', reviewed_at: null }
    const calls = routeFetch([
      { method: 'POST', path: '/suggestions', status: 201, body: { suggestion: s } },
      { path: '/suggestions/mine', body: [s] },
      { path: '/admin/suggestions?status=all', body: { counts: { pending: 1, accepted: 0, rejected: 0 }, suggestions: [{ ...s, username: 'ana', locale: 'eu' }] } },
      { method: 'PATCH', path: '/admin/suggestions/7', body: { suggestion: { ...s, status: 'rejected', reason: 'No', username: 'ana', locale: 'eu' } } },
    ])
    expect((await api.createSuggestion('More games please')).id).toBe(7)
    expect(await api.mySuggestions()).toHaveLength(1)
    expect((await api.adminSuggestions())[0]!.username).toBe('ana')
    expect((await api.reviewSuggestion(7, { status: 'rejected', reason: 'No' })).status).toBe('rejected')
    expect(calls.map((c) => [c.method, c.path, c.body])).toEqual([
      ['POST', '/suggestions', { text: 'More games please' }],
      ['GET', '/suggestions/mine', undefined],
      ['GET', '/admin/suggestions?status=all', undefined],
      ['PATCH', '/admin/suggestions/7', { status: 'rejected', reason: 'No' }],
    ])
  })
})

describe('router and texts', () => {
  it('/suggestions exists and needs a login', () => {
    const r = appRouter.getRoutes().find((x) => x.path === '/suggestions')
    expect(r?.meta.auth).toBe(true)
    expect(guardDecision({ name: 'suggestions', meta: { auth: true }, fullPath: '/suggestions' }, { loggedIn: false, admin: false, mustChange: false }))
      .toEqual({ name: 'login', query: { redirect: '/suggestions' } })
  })
  it.each(Object.entries({ en, es, eu, ca, gl }))('locked hints say 2 stars / 80%% (%s)', (_name, loc) => {
    for (const s of [loc.learn.lockedSkill, loc.learn.lockedWorld, loc.results.needTwoStars]) {
      expect(s).toContain('2')
      expect(s).toContain('80')
    }
  })
})

// ---------------------------------------------------------------- map
function curriculum(over: Record<string, unknown>[] = []) {
  const skills = [
    { id: 7, key: 'a', order: 1, title: L('Alpha'), description: L(''), unlocked: true, stars: 2, best_score: 9, best_time_ms: 83_500 },
    { id: 8, key: 'b', order: 2, title: L('Beta'), description: L(''), unlocked: true, stars: 1, best_score: 6, best_time_ms: null },
    { id: 9, key: 'c', order: 3, title: L('Gamma'), description: L(''), unlocked: false, stars: 0, best_score: 0, best_time_ms: null },
  ].map((s, i) => ({ ...s, ...(over[i] ?? {}) }))
  return { worlds: [{ id: 1, key: 'numbers', order: 1, title: L('W'), description: L(''), unlocked: true, skills }] }
}

describe('LearnView: best times and the 2-star hint', () => {
  it('shows the best time on nodes that have one (visible + in the accessible name)', async () => {
    const { wrapper } = await mountAt('/learn', [{ path: '/curriculum', body: curriculum() }])
    const alpha = wrapper.find('.node[data-skill-id="7"]')
    // cycle 20: the name starts with the visible node number (label in name)
    expect(alpha.attributes('aria-label')).toBe('1. Alpha — 2 of 3 stars, Best time: 1 min 23 s')
    const labels = wrapper.findAll('.node-label')
    expect(labels[0]!.find('.node-time').text()).toBe('⏱ 01:23')
    expect(labels[1]!.find('.node-time').exists()).toBe(false)
    expect(wrapper.find('.node[data-skill-id="8"]').attributes('aria-label')).toMatch(/^2\. (Lesson: )?Beta — 1 of 3 stars$/)
    expect(document.body.innerHTML).not.toMatch(/node-time[^>]*style=/)
    wrapper.unmount()
  })

  it.each<Locale>(['en', 'es', 'eu', 'ca', 'gl'])('locked node toast mentions 2 stars (%s)', async (loc) => {
    applyLocale(loc)
    const { wrapper } = await mountAt('/learn', [{ path: '/curriculum', body: curriculum() }])
    await wrapper.find('.node[data-skill-id="9"]').trigger('click')
    expect(wrapper.find('.toast').text()).toContain(i18n.global.t('learn.lockedSkill'))
    expect(wrapper.find('.toast').text()).toContain('80')
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- practice
function practiceRoutes(finish: Record<string, unknown>, cur = curriculum()): Route[] {
  return [
    { path: '/curriculum', body: cur },
    { path: '/badges', body: { badges: [] } },
    {
      method: 'POST',
      path: '/skills/8/sessions',
      body: { session_id: 's1', skill_id: 8, total: 1, questions: [{ id: 'q0', index: 0, kind: 'numeric', input: 'integer', prompt: L('Solve'), expression: '1 + 1 = ?', choices: null }] },
    },
    { method: 'POST', path: '/sessions/s1/answer', body: { correct: true, correct_answer: '2', explanation: null, answered: 1, correct_count: 1 } },
    {
      method: 'POST',
      path: '/sessions/s1/finish',
      body: { correct_count: 1, total: 1, stars: 1, xp_gained: 10, total_xp: 10, level: 1, level_up: false, streak_days: 1, unlocked_skill_ids: [], new_badges: [], ...finish },
    },
  ]
}
async function play(finish: Record<string, unknown>, cur = curriculum()) {
  const r = await mountAt('/practice/8', practiceRoutes(finish, cur))
  await r.wrapper.find('input#answer').setValue('2')
  await r.wrapper.find('form.answer-form').trigger('submit')
  await flushPromises()
  await r.wrapper.find('.feedback button').trigger('click')
  await flushPromises()
  return r
}

describe('PracticeView: best time, new record and the 2-star hint', () => {
  it('shows the previous best time while playing', async () => {
    const { wrapper } = await mountAt('/practice/8', practiceRoutes({}, curriculum([{}, { best_time_ms: 65_000 }])))
    expect(wrapper.find('.best-time').text()).toContain('Best time: 01:05')
    expect(wrapper.find('.best-time .sr-only').text()).toBe('Best time: 1 min 5 s')
    wrapper.unmount()
  })

  it('no best-time line without a previous time', async () => {
    const { wrapper } = await mountAt('/practice/8', practiceRoutes({}))
    expect(wrapper.find('.best-time').exists()).toBe(false)
    wrapper.unmount()
  })

  it('celebrates a new record', async () => {
    const { wrapper } = await play({ duration_ms: 42_000, new_record: true })
    const tile = wrapper.find('.res-tile.time')
    expect(tile.classes()).toContain('record')
    expect(tile.find('.res-badge').text()).toBe('New record!')
    expect(tile.find('.res-big').text()).toBe('⏱ 00:42')
    expect(tile.text()).toContain('Your fastest time on this skill so far.')
    expect(wrapper.find('.confetti, [class*="confetti"]').exists()).toBe(true)
    wrapper.unmount()
  })

  it('shows the time and the previous best when not a record', async () => {
    const { wrapper } = await play({ duration_ms: 90_000, new_record: false }, curriculum([{}, { best_time_ms: 61_000 }]))
    const tile = wrapper.find('.res-tile.time')
    expect(tile.classes()).not.toContain('record')
    expect(tile.find('.res-badge').exists()).toBe(false)
    expect(tile.find('.res-big').text()).toBe('⏱ 01:30')
    expect(tile.find('.res-small [aria-hidden="true"]').text()).toBe('Best time: 01:01')
    wrapper.unmount()
  })

  it('older API without duration → no time tile', async () => {
    const { wrapper } = await play({})
    expect(wrapper.find('.results').exists()).toBe(true)
    expect(wrapper.find('.res-tile.time').exists()).toBe(false)
    wrapper.unmount()
  })

  it.each<Locale>(['en', 'es', 'eu', 'ca', 'gl'])('1 star with the next skill locked → "get 2 stars" hint (%s)', async (loc) => {
    applyLocale(loc)
    const { wrapper } = await play({ stars: 1 })
    expect(wrapper.find('.unlock-hint').text()).toContain(i18n.global.t('results.needTwoStars'))
    wrapper.unmount()
  })

  it('no hint with 2 stars, or when the next skill is already unlocked', async () => {
    let r = await play({ stars: 2, unlocked_skill_ids: [9] })
    expect(r.wrapper.find('.unlock-hint').exists()).toBe(false)
    r.wrapper.unmount()
    document.body.innerHTML = ''
    r = await play({ stars: 1 }, curriculum([{}, {}, { unlocked: true }]))
    expect(r.wrapper.find('.unlock-hint').exists()).toBe(false)
    r.wrapper.unmount()
  })

  it('after closing the new-badges dialog focus lands on the results heading', async () => {
    const b: Badge = { key: 'first_session', icon: 'play', category: 'sessions', title: L('First'), description: L('d'), earned_at: '2026-12-06T10:00:00Z', progress: null }
    const { wrapper } = await play({ new_badges: [b] })
    expect(wrapper.find('dialog.nb-dialog').attributes('open')).toBeDefined()
    await wrapper.find('dialog .btn-yellow').trigger('click')
    await flushPromises()
    expect(document.activeElement?.id).toBe('res-title')
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- new-badges dialog
describe('NewBadgesDialog (cycle-5 leftovers)', () => {
  const many = Array.from({ length: 9 }, (_, i): Badge => ({
    key: `b${i}`, icon: 'star', category: 'stars', title: L(`B${i}`), description: L('d'), earned_at: '2026-12-06T10:00:00Z', progress: null,
  }))
  function mountDialog(props: Record<string, unknown>) {
    const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/:p(.*)*', component: Dummy }] })
    return mount(NewBadgesDialog, { props: { badges: many, open: false, ...props } as never, global: { plugins: [createPinia(), router, i18n] }, attachTo: document.body })
  }

  it('opens scrolled to the top, focusing the button without scrolling', async () => {
    const spy = vi.spyOn(HTMLElement.prototype, 'focus')
    const w = mountDialog({})
    const dlg = w.find('dialog').element as HTMLDialogElement
    dlg.scrollTop = 300
    await w.setProps({ open: true })
    await flushPromises()
    expect(dlg.scrollTop).toBe(0)
    expect(spy).toHaveBeenCalledWith({ preventScroll: true })
    expect(document.activeElement?.classList.contains('btn-yellow')).toBe(true)
    w.unmount()
  })

  it('returns focus to the opener when it still exists, else to the fallback', async () => {
    const opener = document.createElement('button')
    const fallback = document.createElement('h1')
    fallback.tabIndex = -1
    document.body.append(opener, fallback)
    opener.focus()
    const w = mountDialog({ fallbackFocus: fallback })
    await w.setProps({ open: true })
    await flushPromises()
    await w.setProps({ open: false })
    await flushPromises()
    expect(document.activeElement).toBe(opener)

    opener.focus()
    await w.setProps({ open: true })
    await flushPromises()
    opener.remove()
    await w.setProps({ open: false })
    await flushPromises()
    expect(document.activeElement).toBe(fallback)
    w.unmount()
  })
})

describe('Friends tab bubble (replaced the Badges tab in cycle 8)', () => {
  it('is hidden while there are no incoming friend requests', async () => {
    const badges = [{ key: 'x', icon: 'star', category: 'stars', title: L('X'), description: L('d'), earned_at: null, progress: { current: 0, target: 1 } }]
    const { wrapper } = await mountAt('/learn', [{ path: '/badges', body: { badges } }], { incoming_friend_requests: 0 }, AppHeader)
    expect(wrapper.find('[data-nav="badges"]').exists()).toBe(false)
    expect(wrapper.find('[data-nav="friends"]').exists()).toBe(true)
    expect(wrapper.find('[data-nav="friends"] .nav-count').exists()).toBe(false)
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- suggestions
const sugg = (id: number, status: string, over: Record<string, unknown> = {}) => ({
  id,
  text: `Suggestion number ${id}`,
  status,
  reason: null,
  created_at: `2026-12-0${id}T10:00:00Z`,
  reviewed_at: null,
  ...over,
})

describe('links to the suggestions page', () => {
  it('footer link only when logged in; profile card links too', async () => {
    const { wrapper, auth } = await mountAt('/learn', [{ path: '/health', body: { ok: true, version: 'v' } }], {}, AppFooter)
    expect(wrapper.find('a[href="/suggestions"]').text()).toBe('Send a suggestion')
    auth.setUser(null)
    await nextTick()
    expect(wrapper.find('a[href="/suggestions"]').exists()).toBe(false)
    wrapper.unmount()

    const p = await mountAt('/profile', [
      { path: '/me/stats', body: { xp: 0, level: 1, streak_days: 0, stars_total: 0, skills_completed: 0, sessions_played: 0, accuracy: 0 } },
      { path: '/badges', body: { badges: [] } },
    ])
    expect(p.wrapper.find('.suggest-card a').attributes('href')).toBe('/suggestions')
    p.wrapper.unmount()
  })
})

describe('SuggestionsView', () => {
  it('lists only my suggestions with status chips and the team reply', async () => {
    const { wrapper, calls } = await mountAt('/suggestions', [
      { path: '/suggestions/mine', body: [sugg(1, 'accepted', { reason: 'Coming soon', reviewed_at: '2026-12-05T10:00:00Z' }), sugg(3, 'rejected', { reason: 'We already have it' }), sugg(2, 'pending')] },
    ])
    expect(calls.map((c) => c.path)).toEqual(['/suggestions/mine'])
    const items = wrapper.findAll('.mine .item')
    expect(items.map((i) => i.attributes('data-status'))).toEqual(['rejected', 'pending', 'accepted'])
    expect(items[0]!.find('.chip').text()).toContain('Not accepted')
    expect(items[0]!.find('.reply-text').text()).toBe('We already have it')
    expect(items[1]!.find('.reply').exists()).toBe(false)
    expect(items[2]!.find('.chip').text()).toContain('Accepted')
    expect(wrapper.text()).toContain('1 of 5 waiting for review')
    expect(document.body.innerHTML).not.toContain('style=')
    wrapper.unmount()
  })

  it('counts characters, blocks short texts and sends the trimmed text', async () => {
    const created = sugg(4, 'pending', { text: 'Add a times-tables race' })
    const { wrapper, calls } = await mountAt('/suggestions', [
      { path: '/suggestions/mine', body: [] },
      { method: 'POST', path: '/suggestions', status: 201, body: { suggestion: created } },
    ])
    expect(wrapper.find('.card.muted').text()).toBe("You haven't sent any suggestions yet.")
    const ta = wrapper.find('textarea#sg-text')
    await ta.setValue('  short ')
    expect(wrapper.find('#sg-counter').text()).toBe('5 / 1000')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    expect(calls.filter((c) => c.method === 'POST')).toHaveLength(0)
    expect(wrapper.find('#sg-problem').text()).toBe('Write at least 10 characters.')
    expect(ta.attributes('aria-invalid')).toBe('true')

    await ta.setValue('  Add a times-tables race  ')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    expect(calls.filter((c) => c.method === 'POST').map((c) => c.body)).toEqual([{ text: 'Add a times-tables race' }])
    expect(wrapper.find('.sent').text()).toContain('Thanks!')
    expect((wrapper.find('textarea#sg-text').element as HTMLTextAreaElement).value).toBe('')
    expect(wrapper.findAll('.mine .item')).toHaveLength(1)
    wrapper.unmount()
  })

  it('flags texts over 1000 characters right away', async () => {
    const { wrapper } = await mountAt('/suggestions', [{ path: '/suggestions/mine', body: [] }])
    await wrapper.find('textarea#sg-text').setValue('x'.repeat(1001))
    expect(wrapper.find('#sg-counter').classes()).toContain('over')
    expect(wrapper.find('#sg-problem').text()).toBe('Use 1000 characters at most.')
    wrapper.unmount()
  })

  it.each<Locale>(['en', 'es', 'eu', 'ca', 'gl'])('429 rate_limited → "5 pending" notice, typed text kept, list reloaded (%s)', async (loc) => {
    applyLocale(loc)
    const { wrapper, calls } = await mountAt('/suggestions', [
      { path: '/suggestions/mine', body: [] },
      { method: 'POST', path: '/suggestions', status: 429, body: { error: 'rate_limited', message: 'x' } },
    ])
    await wrapper.find('textarea#sg-text').setValue('A perfectly fine idea')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    expect(wrapper.find('.notice').text()).toBe(i18n.global.t('suggestions.tooMany', { max: 5 }))
    // Cycle-7 fix: the text survives and the submit is disabled; the list is fetched again.
    expect((wrapper.find('textarea#sg-text').element as HTMLTextAreaElement).value).toBe('A perfectly fine idea')
    expect(wrapper.find('button[type="submit"]').attributes('disabled')).toBeDefined()
    expect(calls.filter((c) => c.method === 'GET' && c.path === '/suggestions/mine')).toHaveLength(2)
    wrapper.unmount()
  })

  it('hides the form when 5 suggestions are already pending', async () => {
    const { wrapper } = await mountAt('/suggestions', [{ path: '/suggestions/mine', body: [1, 2, 3, 4, 5].map((i) => sugg(i, 'pending')) }])
    expect(wrapper.find('form').exists()).toBe(false)
    expect(wrapper.find('.notice').text()).toContain('5 suggestions waiting for review')
    wrapper.unmount()
  })
})

describe('ClaudeView: suggestions review', () => {
  const status = {
    status: { state: 'developing', cycle: 6, current_task: null, agents: {}, updated_at: '2026-12-06T10:00:00Z' },
    history: [],
    plans: [],
    control: { stop_requested: false, updated_at: '2026-12-06T10:00:00Z', updated_by: '' },
  }
  const admin = (id: number, st: string, over: Record<string, unknown> = {}) => ({ ...sugg(id, st, over), username: `user${id}`, locale: 'eu' })
  const routes = (patchBody: unknown = { suggestion: admin(2, 'rejected', { reason: 'Already planned' }) }): Route[] => [
    { path: '/claude/status', body: status },
    {
      path: '/admin/suggestions?status=all',
      body: { counts: { pending: 2, accepted: 1, rejected: 0 }, suggestions: [admin(1, 'accepted', { reason: 'Yes' }), admin(2, 'pending'), admin(3, 'pending')] },
    },
    { method: 'PATCH', path: /^\/admin\/suggestions\/\d+$/, body: patchBody },
  ]

  it('shows counts per status, pending first, and filters', async () => {
    const { wrapper } = await mountAt('/claude', routes(), { is_admin: true })
    const counts = Object.fromEntries(wrapper.findAll('.sugg-filter').map((b) => [b.attributes('data-filter'), b.find('.pill').text()]))
    expect(counts).toEqual({ pending: '2', accepted: '1', rejected: '0', applied: '0', all: '3' })
    expect(wrapper.findAll('.sugg-item').map((i) => i.attributes('data-id'))).toEqual(['3', '2'])
    expect(wrapper.find('.sugg-item').text()).toContain('user3 · EU')
    await wrapper.find('[data-filter="all"]').trigger('click')
    expect(wrapper.findAll('.sugg-item')).toHaveLength(3)
    expect(wrapper.find('[data-filter="all"]').attributes('aria-pressed')).toBe('true')
    await wrapper.find('[data-filter="rejected"]').trigger('click')
    expect(wrapper.find('.sugg .card.muted').text()).toBe('No suggestions here')
    wrapper.unmount()
  })

  it('rejecting requires a reason; the reason is sent with the PATCH', async () => {
    const { wrapper, calls } = await mountAt('/claude', routes(), { is_admin: true })
    const item = () => wrapper.find('.sugg-item[data-id="2"]')
    await item().find('.sg-reject').trigger('click')
    await flushPromises()
    expect(item().find('label').text()).toBe('Reason for the user (required)')
    await item().find('form').trigger('submit')
    await flushPromises()
    expect(calls.filter((c) => c.method === 'PATCH')).toHaveLength(0)
    expect(item().find('.sugg-err').text()).toBe('Write a reason before rejecting.')
    expect(item().find('textarea').attributes('aria-invalid')).toBe('true')
    await item().find('textarea').setValue('  Already planned ')
    await item().find('form').trigger('submit')
    await flushPromises()
    expect(calls.filter((c) => c.method === 'PATCH').map((c) => [c.path, c.body])).toEqual([
      ['/admin/suggestions/2', { status: 'rejected', reason: 'Already planned' }],
    ])
    wrapper.unmount()
  })

  it('accepting works without a note', async () => {
    const { wrapper, calls } = await mountAt('/claude', routes({ suggestion: admin(3, 'accepted') }), { is_admin: true })
    const item = wrapper.find('.sugg-item[data-id="3"]')
    await item.find('.sg-accept').trigger('click')
    await flushPromises()
    expect(item.find('label').text()).toBe('Note for the user (optional)')
    await item.find('form').trigger('submit')
    await flushPromises()
    expect(calls.filter((c) => c.method === 'PATCH').map((c) => c.body)).toEqual([{ status: 'accepted' }])
    wrapper.unmount()
  })
})
