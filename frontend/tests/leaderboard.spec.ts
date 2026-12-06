import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import LeaderboardView from '@/views/LeaderboardView.vue'
import { countdownParts, needsPinnedRow, nextWeekReset } from '@/utils/leaderboard'
import type { Locale } from '@/api/types'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })

function entries(n: number, from = 1) {
  return Array.from({ length: n }, (_, i) => ({ rank: from + i, username: `p${from + i}`, level: 3, xp: 1000 - i }))
}

async function mountBoard(routes: Route[], u: Record<string, unknown> = {}) {
  const calls = routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/leaderboard', name: 'leaderboard', component: LeaderboardView },
      { path: '/profile', name: 'profile', component: Dummy },
    ],
  })
  router.push('/leaderboard')
  await router.isReady()
  useAuthStore().setUser(user({ username: 'ana', level: 2, ...u }) as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, calls, router }
}

const week = (over: Record<string, unknown> = {}) => ({
  period: 'week',
  week_start: '2026-11-30T00:00:00+01:00',
  week_end: '2026-12-07T00:00:00+01:00',
  entries: [
    { rank: 1, username: 'bea', level: 4, xp: 340 },
    { rank: 2, username: 'ana', level: 2, xp: 90 },
    { rank: 2, username: 'cai', level: 3, xp: 90 },
  ],
  me: { rank: 2, xp: 90 },
  ...over,
})
const all = (over: Record<string, unknown> = {}) => ({
  period: 'all',
  entries: [{ rank: 1, username: 'zoe', level: 9, xp: 9000 }],
  me: { rank: 7, xp: 400 },
  ...over,
})

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

describe('weekly reset (Monday 00:00 Europe/Madrid)', () => {
  it('mid-week in winter (UTC+1)', () => {
    expect(nextWeekReset(new Date('2026-12-02T12:00:00Z')).toISOString()).toBe('2026-12-06T23:00:00.000Z')
  })
  it('Sunday late evening in Madrid is still the old week', () => {
    expect(nextWeekReset(new Date('2026-12-06T22:30:00Z')).toISOString()).toBe('2026-12-06T23:00:00.000Z')
  })
  it('right after the reset the next one is a week later', () => {
    expect(nextWeekReset(new Date('2026-12-06T23:00:00Z')).toISOString()).toBe('2026-12-13T23:00:00.000Z')
  })
  it('summer time (UTC+2)', () => {
    expect(nextWeekReset(new Date('2026-07-01T10:00:00Z')).toISOString()).toBe('2026-07-05T22:00:00.000Z')
  })
  it('across the DST change (last Sunday of March / October)', () => {
    expect(nextWeekReset(new Date('2026-03-27T12:00:00Z')).toISOString()).toBe('2026-03-29T22:00:00.000Z')
    expect(nextWeekReset(new Date('2026-10-23T12:00:00Z')).toISOString()).toBe('2026-10-25T23:00:00.000Z')
  })
  it('countdown parts round up to the minute and never go negative', () => {
    const now = new Date('2026-12-02T12:00:30Z')
    expect(countdownParts(now, new Date('2026-12-06T23:00:00Z'))).toEqual({ d: 4, h: 11, m: 0 })
    expect(countdownParts(now, new Date('2026-12-02T12:05:00Z'))).toEqual({ d: 0, h: 0, m: 5 })
    expect(countdownParts(now, new Date('2026-12-01T00:00:00Z'))).toEqual({ d: 0, h: 0, m: 0 })
  })
})

describe('needsPinnedRow', () => {
  it('pins when ranked but not listed (outside the top 50 or hidden)', () => {
    expect(needsPinnedRow(entries(50), { rank: 51 }, 'ana')).toBe(true)
    expect(needsPinnedRow([], { rank: 3 }, 'ana')).toBe(true)
    expect(needsPinnedRow([{ rank: 1, username: 'ana', level: 1, xp: 5 }], { rank: 1 }, 'ana')).toBe(false)
    expect(needsPinnedRow(entries(5), null, 'ana')).toBe(false)
  })
})

describe('LeaderboardView', () => {
  it('loads the week board, highlights my row and shows the countdown', async () => {
    vi.useFakeTimers({ now: new Date('2026-12-04T10:00:00Z'), toFake: ['Date'] })
    const { wrapper, calls } = await mountBoard([{ path: '/leaderboard?period=week', body: week() }])
    expect(calls.map((c) => c.path)).toContain('/leaderboard?period=week')
    const rows = wrapper.findAll('tbody tr')
    expect(rows).toHaveLength(3)
    expect(rows[1].classes()).toContain('me')
    expect(rows[1].attributes('aria-current')).toBe('true')
    expect(rows[1].find('.you').text()).toBe('You')
    expect(rows[0].attributes('aria-current')).toBeUndefined()
    // shared rank 2
    expect(rows.map((r) => r.find('.rank').text())).toEqual(['1', '2', '2'])
    expect(wrapper.find('.pinned').exists()).toBe(false)
    // countdown to week_end (Mon 7 Dec 00:00 Madrid = 6 Dec 23:00 UTC)
    expect(wrapper.find('.reset time').text()).toBe('New week in 2d 13h 0m')
    expect(wrapper.find('.reset time').attributes('datetime')).toBe('2026-12-06T23:00:00.000Z')
    wrapper.unmount()
  })

  it('switches tabs (click and arrow keys) and fetches the all-time board', async () => {
    const { wrapper, calls } = await mountBoard([
      { path: '/leaderboard?period=week', body: week() },
      { path: '/leaderboard?period=all', body: all() },
    ])
    const tabs = wrapper.findAll('[role="tab"]')
    expect(tabs.map((t) => t.text())).toEqual(['This week', 'All time'])
    expect(tabs[0].attributes('aria-selected')).toBe('true')
    await tabs[1].trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.path === '/leaderboard?period=all')).toBe(true)
    expect(wrapper.findAll('[role="tab"]')[1].attributes('aria-selected')).toBe('true')
    expect(wrapper.find('.reset').exists()).toBe(false)
    expect(wrapper.find('[role="tabpanel"]').attributes('aria-labelledby')).toBe('lb-tab-all')
    // I'm 7th, not in the list → pinned row with my rank
    const pinned = wrapper.find('.pinned tr.me')
    expect(pinned.find('.rank').text()).toBe('7')
    expect(pinned.text()).toContain('ana')
    expect(pinned.text()).toContain('400')
    await wrapper.findAll('[role="tab"]')[1].trigger('keydown', { key: 'ArrowLeft' })
    await flushPromises()
    expect(wrapper.findAll('[role="tab"]')[0].attributes('aria-selected')).toBe('true')
    expect(wrapper.find('.reset').exists()).toBe(true)
    wrapper.unmount()
  })

  it('pins my rank when I am outside the top 50', async () => {
    const { wrapper } = await mountBoard([
      { path: '/leaderboard?period=week', body: week({ entries: entries(50), me: { rank: 63, xp: 12 } }) },
    ])
    expect(wrapper.findAll('tbody:not(.pinned) tr')).toHaveLength(50)
    expect(wrapper.find('.pinned .gap').exists()).toBe(true)
    expect(wrapper.find('.pinned tr.me .rank').text()).toBe('63')
    wrapper.unmount()
  })

  it('tells hidden users that others cannot see them, yet shows their own rank', async () => {
    const { wrapper } = await mountBoard(
      [{ path: '/leaderboard?period=week', body: week({ entries: [{ rank: 1, username: 'bea', level: 4, xp: 340 }], me: { rank: 2, xp: 90 } }) }],
      { show_on_leaderboard: false },
    )
    expect(wrapper.find('.hidden-note').exists()).toBe(true)
    expect(wrapper.find('.hidden-note a').attributes('href')).toBe('/profile')
    expect(wrapper.find('.pinned tr.me .rank').text()).toBe('2')
    wrapper.unmount()
  })

  it('empty week and not ranked yet', async () => {
    const { wrapper } = await mountBoard([{ path: '/leaderboard?period=week', body: week({ entries: [], me: null }) }])
    expect(wrapper.find('table').exists()).toBe(false)
    expect(wrapper.find('.empty').text()).toContain('this week')
    expect(wrapper.find('.not-ranked').exists()).toBe(true)
    expect(wrapper.find('.hidden-note').exists()).toBe(false)
    wrapper.unmount()
  })

  it('shows an error with retry', async () => {
    const { wrapper } = await mountBoard([{ path: '/leaderboard?period=week', status: 500, body: { error: 'internal' } }])
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    wrapper.unmount()
  })

  it('never renders inline style attributes', async () => {
    const { wrapper } = await mountBoard([{ path: '/leaderboard?period=week', body: week() }])
    expect(document.body.innerHTML).not.toContain('style=')
    wrapper.unmount()
  })

  it.each<[Locale, string, string]>([
    ['es', 'Esta semana', 'Tú'],
    ['eu', 'Aste honetan', 'Zu'],
    ['ca', 'Aquesta setmana', 'Tu'],
    ['gl', 'Esta semana', 'Ti'],
  ])('is translated (%s)', async (loc, tab, you) => {
    applyLocale(loc)
    const { wrapper } = await mountBoard([{ path: '/leaderboard?period=week', body: week() }])
    expect(wrapper.find('[role="tab"]').text()).toBe(tab)
    expect(wrapper.find('tr.me .you').text()).toBe(you)
    wrapper.unmount()
  })
})
