import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { api, ApiError } from '@/api/client'
import AppHeader from '@/components/AppHeader.vue'
import AppFooter from '@/components/AppFooter.vue'
import FriendsView from '@/views/FriendsView.vue'
import LeaderboardView from '@/views/LeaderboardView.vue'
import ProfileView from '@/views/ProfileView.vue'
import { activeDateIso, addFriendErrorKey, normalizeUsername } from '@/utils/friends'
import { ANDROID_APK_URL, isNativeApp } from '@/utils/native'
import { APP_URL, MESSAGES, pickLang, render } from '../capacitor-www/offline.js'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import type { Locale } from '@/api/types'
import offlineHtml from '../capacitor-www/offline.html?raw'
import capConfigRaw from '../capacitor.config.json?raw'
import { flush, mockMatchMedia, routeFetch, user, type Route } from './helpers'

const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })

function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/learn', component: Dummy },
      { path: '/friends', name: 'friends', component: FriendsView },
      { path: '/leaderboard', name: 'leaderboard', component: LeaderboardView },
      { path: '/badges', name: 'badges', component: Dummy },
      { path: '/profile', name: 'profile', component: ProfileView },
      { path: '/suggestions', component: Dummy },
      { path: '/change-password', component: Dummy },
      { path: '/claude', component: Dummy },
      { path: '/login', component: Dummy },
      { path: '/practice/:id', name: 'practice', component: Dummy },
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
  return { wrapper, calls, auth, router }
}

const friend = (username: string, over: Record<string, unknown> = {}) => ({
  username,
  level: 3,
  xp: 450,
  weekly_xp: 80,
  streak_days: 2,
  stars_total: 17,
  badges_count: 5,
  last_active_date: '2026-12-05',
  since: '2026-11-01T10:00:00Z',
  ...over,
})
const requests = (over: Record<string, unknown> = {}) => ({
  incoming: [{ id: 12, username: 'Bob', level: 4, created_at: '2026-12-05T10:00:00Z' }],
  outgoing: [{ id: 13, username: 'cid', created_at: '2026-12-04T10:00:00Z' }],
  ...over,
})
const friendsRoutes = (over: { friends?: unknown[]; reqs?: Record<string, unknown> } = {}): Route[] => [
  { path: '/friends', body: over.friends ?? [friend('zoe', { weekly_xp: 120 }), friend('dan', { last_active_date: null })] },
  { path: '/friends/requests', body: requests(over.reqs) },
]

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- utils + client
describe('friends utils', () => {
  it('normalizes usernames like the API (trim, 3–24 [A-Za-z0-9_])', () => {
    expect(normalizeUsername('  Bob_1 ')).toBe('Bob_1')
    expect(normalizeUsername('ab')).toBeNull()
    expect(normalizeUsername('a'.repeat(25))).toBeNull()
    expect(normalizeUsername('bob smith')).toBeNull()
    expect(normalizeUsername('bób')).toBeNull()
  })
  it('maps add-friend errors to friendly keys', () => {
    expect(addFriendErrorKey(new ApiError('not_found', 404))).toBe('friends.notFound')
    expect(addFriendErrorKey(new ApiError('cannot_friend_self', 400))).toBe('errors.cannot_friend_self')
    expect(addFriendErrorKey(new ApiError('already_friends', 409))).toBe('errors.already_friends')
    expect(addFriendErrorKey(new ApiError('request_pending', 409))).toBe('errors.request_pending')
    expect(addFriendErrorKey(new ApiError('rate_limited', 429))).toBe('friends.tooMany')
    expect(addFriendErrorKey(new ApiError('validation_error', 400))).toBe('friends.invalidUsername')
    expect(addFriendErrorKey(new ApiError('internal', 500))).toBe('errors.internal')
    expect(addFriendErrorKey(new Error('x'))).toBe('errors.network')
  })
  it('pins plain dates to midday UTC', () => {
    expect(activeDateIso('2026-12-05')).toBe('2026-12-05T12:00:00Z')
    expect(activeDateIso(null)).toBeNull()
    expect(activeDateIso('garbage')).toBeNull()
  })
})

describe('friends API client', () => {
  it('uses the documented paths, methods and bodies', async () => {
    const calls = routeFetch([
      { method: 'POST', path: '/friends/requests', status: 201, body: { status: 'pending', request: { id: 1, username: 'Bob', created_at: 'x' } } },
      { method: 'POST', path: '/friends/requests/7/accept', body: { friend: friend('bob') } },
      { method: 'POST', path: '/friends/requests/7/decline', status: 204 },
      { method: 'DELETE', path: '/friends/requests/8', status: 204 },
      { method: 'DELETE', path: '/friends/a_b', status: 204 },
      { path: '/friends/requests', body: { incoming: null } },
      { path: '/leaderboard?period=all&scope=friends', body: { period: 'all', entries: [], me: null } },
      { path: '/leaderboard?period=week', body: { period: 'week', entries: [], me: null } },
    ])
    expect((await api.sendFriendRequest('Bob')).status).toBe('pending')
    expect((await api.acceptFriendRequest(7)).username).toBe('bob')
    await api.declineFriendRequest(7)
    await api.cancelFriendRequest(8)
    await api.removeFriend('a_b')
    expect(await api.friendRequests()).toEqual({ incoming: [], outgoing: [] })
    await api.leaderboard('all', { scope: 'friends' })
    await api.leaderboard('week', { scope: 'global' })
    expect(calls[0].body).toEqual({ username: 'Bob' })
    // accept/decline/cancel/remove send no body
    expect(calls.slice(1, 5).map((c) => c.body)).toEqual([undefined, undefined, undefined, undefined])
    expect(calls.map((c) => c.path).slice(-2)).toEqual(['/leaderboard?period=all&scope=friends', '/leaderboard?period=week'])
  })
  it('knows the new error codes', async () => {
    routeFetch([{ method: 'POST', path: '/friends/requests', status: 409, body: { error: 'already_friends', message: 'x' } }])
    await expect(api.sendFriendRequest('bob')).rejects.toMatchObject({ code: 'already_friends', status: 409 })
  })
})

// ---------------------------------------------------------------- friends page
describe('FriendsView', () => {
  it('shows incoming, outgoing and friend cards (numbers only, sorted by weekly XP)', async () => {
    const { wrapper, calls, auth } = await mountAt('/friends', friendsRoutes(), { incoming_friend_requests: 3 })
    expect(calls.map((c) => c.path)).toEqual(expect.arrayContaining(['/friends', '/friends/requests']))
    const inc = wrapper.find('[data-testid="incoming"]')
    expect(inc.text()).toContain('Bob')
    expect(inc.text()).toContain('Lv 4')
    expect(inc.find('[data-action="accept"]').attributes('aria-label')).toBe('Accept Bob')
    expect(wrapper.find('[data-testid="outgoing"]').text()).toContain('cid')
    const cards = wrapper.findAll('[data-testid="friends"] > li')
    expect(cards.map((c) => c.find('h3').text())).toEqual(['zoe', 'dan'])
    expect(cards[0].find('.s-week dd').text()).toBe('120')
    expect(cards[0].find('.s-badges dd').text()).toBe('5')
    expect(cards[0].text()).toContain('2 days')
    expect(cards[1].text()).toContain('Has not played yet')
    // the nav badge follows the real number of incoming requests
    expect(auth.user?.incoming_friend_requests).toBe(1)
    // no free-text input other than the username field
    expect(wrapper.findAll('textarea')).toHaveLength(0)
    expect(wrapper.findAll('input')).toHaveLength(1)
    wrapper.unmount()
  })

  it('accepts a request: moves it to friends and updates the badge', async () => {
    const { wrapper, calls, auth } = await mountAt('/friends', [
      ...friendsRoutes(),
      { method: 'POST', path: '/friends/requests/12/accept', body: { friend: friend('Bob', { weekly_xp: 500 }) } },
    ])
    await wrapper.find('[data-action="accept"]').trigger('click')
    await flushPromises()
    expect(calls.at(-1)).toMatchObject({ method: 'POST', path: '/friends/requests/12/accept' })
    expect(wrapper.find('[data-testid="incoming"]').exists()).toBe(false)
    expect(wrapper.findAll('[data-testid="friends"] h3').map((h) => h.text())).toEqual(['Bob', 'zoe', 'dan'])
    expect(wrapper.find('[role="status"]').text()).toBe('You and Bob are now friends!')
    expect(auth.user?.incoming_friend_requests).toBe(0)
    wrapper.unmount()
  })

  it('declines a request and cancels an outgoing one', async () => {
    const { wrapper, calls } = await mountAt('/friends', [
      ...friendsRoutes(),
      { method: 'POST', path: '/friends/requests/12/decline', status: 204 },
      { method: 'DELETE', path: '/friends/requests/13', status: 204 },
    ])
    await wrapper.find('[data-action="decline"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="incoming"]').exists()).toBe(false)
    expect(wrapper.find('[role="status"]').text()).toBe('Request from Bob declined.')
    await wrapper.find('[data-action="cancel"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="outgoing"]').exists()).toBe(false)
    expect(calls.map((c) => `${c.method} ${c.path}`)).toEqual(
      expect.arrayContaining(['POST /friends/requests/12/decline', 'DELETE /friends/requests/13']),
    )
    wrapper.unmount()
  })

  it('a request answered elsewhere (404) shows the error and reloads the lists', async () => {
    const { wrapper, calls } = await mountAt('/friends', [
      ...friendsRoutes(),
      { method: 'POST', path: '/friends/requests/12/accept', status: 404, body: { error: 'not_found', message: 'x' } },
    ])
    const before = calls.filter((c) => c.path === '/friends/requests').length
    await wrapper.find('[data-action="accept"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('.alert[role="alert"]').text()).toContain('This request is no longer available.') // cycle 9 wording
    expect(calls.filter((c) => c.path === '/friends/requests').length).toBe(before + 1)
    wrapper.unmount()
  })

  it('sends a request by username (trimmed) → listed as sent', async () => {
    const { wrapper, calls } = await mountAt('/friends', [
      ...friendsRoutes({ reqs: { outgoing: [] } }),
      { method: 'POST', path: '/friends/requests', status: 201, body: { status: 'pending', request: { id: 20, username: 'Eva', created_at: '2026-12-06T10:00:00Z' } } },
    ])
    await wrapper.find('#fr-username').setValue('  eva ')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    expect(calls.at(-1)).toMatchObject({ method: 'POST', path: '/friends/requests', body: { username: 'eva' } })
    expect(wrapper.find('[data-testid="outgoing"]').text()).toContain('Eva')
    expect(wrapper.find('[role="status"]').text()).toBe('Request sent to Eva.')
    expect((wrapper.find('#fr-username').element as HTMLInputElement).value).toBe('')
    wrapper.unmount()
  })

  it('a crossed request is accepted at once (200 status accepted)', async () => {
    const { wrapper, auth } = await mountAt('/friends', [
      ...friendsRoutes(),
      { method: 'POST', path: '/friends/requests', body: { status: 'accepted', friend: friend('Bob', { weekly_xp: 1 }) } },
    ])
    await wrapper.find('#fr-username').setValue('bob')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    expect(wrapper.find('[data-testid="incoming"]').exists()).toBe(false)
    expect(wrapper.findAll('[data-testid="friends"] h3').map((h) => h.text())).toContain('Bob')
    expect(wrapper.find('[role="status"]').text()).toBe('You and Bob are now friends!')
    expect(auth.user?.incoming_friend_requests).toBe(0)
    wrapper.unmount()
  })

  it('rejects an invalid username locally (no request)', async () => {
    const { wrapper, calls } = await mountAt('/friends', friendsRoutes())
    const n = calls.length
    await wrapper.find('#fr-username').setValue('a b')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    expect(calls.length).toBe(n)
    expect(wrapper.find('#fr-add-error').text()).toBe('Use 3–24 letters, numbers or _.')
    expect(wrapper.find('#fr-username').attributes('aria-invalid')).toBe('true')
    wrapper.unmount()
  })

  it.each([
    [404, 'not_found', 'There is no player with that username.'],
    [400, 'cannot_friend_self', "You can't add yourself as a friend."],
    [409, 'already_friends', 'You are already friends.'],
    [409, 'request_pending', 'You already sent a request to this player.'],
    [429, 'rate_limited', 'Too many friend requests. Wait a while and try again.'],
  ])('shows the %s %s error and keeps the typed name', async (status, error, text) => {
    const { wrapper } = await mountAt('/friends', [
      ...friendsRoutes(),
      { method: 'POST', path: '/friends/requests', status, body: { error, message: 'x' } },
    ])
    await wrapper.find('#fr-username').setValue('somebody')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    expect(wrapper.find('#fr-add-error').text()).toBe(text)
    expect((wrapper.find('#fr-username').element as HTMLInputElement).value).toBe('somebody')
    // typing again clears the error
    await wrapper.find('#fr-username').setValue('somebody2')
    expect(wrapper.find('#fr-add-error').text()).toBe('')
    wrapper.unmount()
  })

  it('removes a friend only after confirming', async () => {
    const { wrapper, calls } = await mountAt('/friends', [...friendsRoutes(), { method: 'DELETE', path: '/friends/zoe', status: 204 }])
    await wrapper.find('[data-action="remove"]').trigger('click')
    await flushPromises()
    const dlg = wrapper.find('dialog')
    expect(dlg.text()).toContain('Remove zoe?')
    // cancel: nothing happens
    await dlg.find('.btn-ghost').trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.method === 'DELETE')).toBe(false)
    await wrapper.find('[data-action="remove"]').trigger('click')
    await flushPromises()
    await wrapper.find('dialog .btn-red').trigger('click')
    await flushPromises()
    expect(calls.at(-1)).toMatchObject({ method: 'DELETE', path: '/friends/zoe' })
    expect(wrapper.findAll('[data-testid="friends"] h3').map((h) => h.text())).toEqual(['dan'])
    expect(wrapper.find('[role="status"]').text()).toBe('zoe is no longer your friend.')
    wrapper.unmount()
  })

  it('empty state, and a load error with retry', async () => {
    const { wrapper } = await mountAt('/friends', friendsRoutes({ friends: [], reqs: { incoming: [], outgoing: [] } }))
    expect(wrapper.find('.empty').text()).toContain("You haven't added any friends yet")
    expect(wrapper.find('[data-testid="incoming"]').exists()).toBe(false)
    wrapper.unmount()

    const r = await mountAt('/friends', [{ path: '/friends', status: 500, body: { error: 'internal', message: 'x' } }])
    expect(r.wrapper.find('.list-section [role="alert"]').text()).toContain('The server had a problem')
    routeFetch(friendsRoutes())
    await r.wrapper.find('.list-section [role="alert"] button').trigger('click')
    await flushPromises()
    expect(r.wrapper.findAll('[data-testid="friends"] > li')).toHaveLength(2)
    r.wrapper.unmount()
  })
})

// ---------------------------------------------------------------- nav
describe('nav: Friends tab with the incoming badge', () => {
  it('shows the count of incoming requests', async () => {
    const { wrapper, auth } = await mountAt('/learn', [], { incoming_friend_requests: 2 }, AppHeader)
    const badge = wrapper.find('[data-nav="friends"] [data-testid="friend-requests-badge"]')
    expect(badge.find('[aria-hidden="true"]').text()).toBe('2')
    expect(badge.find('.sr-only').text()).toBe('2 friend requests')
    auth.setIncomingFriendRequests(1)
    await flush()
    expect(wrapper.find('[data-testid="friend-requests-badge"] .sr-only').text()).toBe('1 friend request')
    auth.setIncomingFriendRequests(0)
    await flush()
    expect(wrapper.find('[data-testid="friend-requests-badge"]').exists()).toBe(false)
    wrapper.unmount()
  })

  it('caps big numbers and tolerates older APIs without the field', async () => {
    const { wrapper, auth } = await mountAt('/learn', [], { incoming_friend_requests: 150 }, AppHeader)
    expect(wrapper.find('[data-testid="friend-requests-badge"] [aria-hidden="true"]').text()).toBe('99+')
    auth.setUser(user() as never)
    await flush()
    expect(wrapper.find('[data-testid="friend-requests-badge"]').exists()).toBe(false)
    wrapper.unmount()
  })

  it.each<Locale>(['en', 'es', 'eu', 'ca', 'gl'])('at most 5 short items even for admins (%s), fits 390px', async (loc) => {
    applyLocale(loc)
    const { wrapper } = await mountAt('/learn', [], { is_admin: true }, AppHeader)
    const links = wrapper.findAll('nav .nav-link')
    expect(links.length).toBeLessThanOrEqual(5)
    expect(links.map((l) => l.attributes('data-nav'))).toEqual(['learn', 'leaderboard', 'friends', 'profile', 'claude'])
    // 390px / 5 items = 78px per tab: labels must stay short
    for (const l of links) expect(l.find('.nav-text').text().length).toBeLessThanOrEqual(12)
    wrapper.unmount()
  })

  it('Profile stays highlighted on /badges (badges live inside Profile)', async () => {
    const { wrapper, router } = await mountAt('/badges', [], {}, AppHeader)
    expect(wrapper.find('[data-nav="profile"]').classes()).toContain('router-link-active')
    await router.push('/learn')
    await flushPromises()
    expect(wrapper.find('[data-nav="profile"]').classes()).not.toContain('router-link-active')
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- leaderboard scope
const board = (over: Record<string, unknown> = {}) => ({
  period: 'week',
  scope: 'global',
  week_start: '2026-11-30T00:00:00+01:00',
  week_end: '2026-12-07T00:00:00+01:00',
  entries: [
    { rank: 1, username: 'bea', level: 4, xp: 340 },
    { rank: 2, username: 'ana', level: 2, xp: 90 },
  ],
  me: { rank: 2, xp: 90 },
  ...over,
})

describe('leaderboard: Global/Friends scope × Week/All time', () => {
  const routes: Route[] = [
    { path: '/leaderboard?period=week', body: board() },
    { path: '/leaderboard?period=week&scope=friends', body: board({ scope: 'friends', entries: [{ rank: 1, username: 'zoe', level: 3, xp: 120 }, { rank: 2, username: 'ana', level: 2, xp: 90 }] }) },
    { path: '/leaderboard?period=all&scope=friends', body: board({ period: 'all', scope: 'friends', entries: [{ rank: 1, username: 'ana', level: 2, xp: 0 }], me: { rank: 1, xp: 0 } }) },
  ]

  it('switches scope, keeps the period, and remembers both in the URL', async () => {
    const { wrapper, calls, router } = await mountAt('/leaderboard', routes)
    const scopeBtns = wrapper.findAll('.scope-btn')
    expect(scopeBtns.map((b) => b.text())).toEqual(['Everyone', 'Friends'])
    expect(scopeBtns[0].attributes('aria-pressed')).toBe('true')
    await wrapper.find('[data-scope="friends"]').trigger('click')
    await flushPromises()
    expect(calls.at(-1)?.path).toBe('/leaderboard?period=week&scope=friends')
    expect(router.currentRoute.value.query).toEqual({ scope: 'friends' })
    expect(wrapper.find('[data-scope="friends"]').attributes('aria-pressed')).toBe('true')
    expect(wrapper.findAll('tbody tr .name').map((n) => n.text())).toEqual(['zoe', 'ana'])
    expect(wrapper.find('caption').text()).toBe('Friends leaderboard: This week')
    expect(wrapper.find('.friends-empty').exists()).toBe(false)

    // period tab inside the friends scope
    await wrapper.find('#lb-tab-all').trigger('click')
    await flushPromises()
    expect(calls.at(-1)?.path).toBe('/leaderboard?period=all&scope=friends')
    expect(router.currentRoute.value.query).toEqual({ period: 'all', scope: 'friends' })
    // only me in the circle → invite to add friends
    expect(wrapper.find('.friends-empty').text()).toContain('Add friends to compare')
    expect(wrapper.find('.friends-empty a').attributes('href')).toBe('/friends')

    // back to global week: cached board, no extra call for the friends week either
    await wrapper.find('#lb-tab-week').trigger('click')
    await wrapper.find('[data-scope="global"]').trigger('click')
    await flushPromises()
    expect(wrapper.findAll('tbody tr .name').map((n) => n.text())).toEqual(['bea', 'ana'])
    wrapper.unmount()
  })

  it('starts in the friends scope from ?scope=friends and hides the privacy note there', async () => {
    const { wrapper, calls } = await mountAt('/leaderboard?scope=friends', routes, { show_on_leaderboard: false })
    expect(calls.map((c) => c.path)).toContain('/leaderboard?period=week&scope=friends')
    expect(calls.map((c) => c.path)).not.toContain('/leaderboard?period=week')
    expect(wrapper.find('.hidden-note').exists()).toBe(false)
    await wrapper.find('[data-scope="global"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('.hidden-note').exists()).toBe(true)
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- Android link
describe('Get the Android app link', () => {
  it('detects the Capacitor shell (bridge or user agent) and plain browsers', () => {
    const w = (over: Record<string, unknown>) => ({ navigator: { userAgent: 'Mozilla/5.0' }, ...over }) as never
    expect(isNativeApp(w({}))).toBe(false)
    expect(isNativeApp(w({ Capacitor: { isNativePlatform: () => true } }))).toBe(true)
    expect(isNativeApp(w({ Capacitor: { isNativePlatform: () => false, getPlatform: () => 'web' } }))).toBe(false)
    expect(isNativeApp(w({ Capacitor: { getPlatform: () => 'android' } }))).toBe(true)
    expect(isNativeApp(w({ navigator: { userAgent: 'Mozilla/5.0 (Linux; Android 14) Chrome/130 MathClassApp' } }))).toBe(true)
    expect(isNativeApp(w({ Capacitor: { isNativePlatform: () => { throw new Error('x') } } }))).toBe(false)
    expect(isNativeApp(undefined)).toBe(false)
  })

  it('is shown in the footer and on the profile in a browser', async () => {
    const r = await mountAt('/learn', [{ path: '/health', body: { ok: true, version: 'v' } }], {}, AppFooter)
    const a = r.wrapper.find('[data-testid="android-app-link"]')
    expect(a.attributes('href')).toBe(ANDROID_APK_URL)
    expect(ANDROID_APK_URL).toBe('https://github.com/jonbul/mathclass/releases/download/latest-apk/mathclass.apk')
    expect(a.text()).toBe('Get the Android app')
    r.wrapper.unmount()
    const p = await mountAt('/profile', [{ path: '/me/stats', body: { xp: 0, level: 1, streak_days: 0, stars_total: 0, skills_completed: 0, sessions_played: 0, accuracy: 0 } }, { path: '/badges', body: { badges: [] } }])
    expect(p.wrapper.find('.android-card [data-testid="android-app-link"]').exists()).toBe(true)
    p.wrapper.unmount()
  })

  it('is hidden inside the app (window.Capacitor)', async () => {
    vi.stubGlobal('Capacitor', { isNativePlatform: () => true, getPlatform: () => 'android' })
    const r = await mountAt('/learn', [{ path: '/health', body: { ok: true, version: 'v' } }], {}, AppFooter)
    expect(r.wrapper.find('[data-testid="android-app-link"]').exists()).toBe(false)
    r.wrapper.unmount()
    const p = await mountAt('/profile', [{ path: '/me/stats', body: { xp: 0, level: 1, streak_days: 0, stars_total: 0, skills_completed: 0, sessions_played: 0, accuracy: 0 } }, { path: '/badges', body: { badges: [] } }])
    expect(p.wrapper.find('.android-card').exists()).toBe(false)
    expect(document.body.innerHTML).not.toContain('latest-apk')
    p.wrapper.unmount()
  })
})

// ---------------------------------------------------------------- offline page (APK)
describe('Android offline fallback page', () => {
  it('detects the device language (base tag), defaulting to Basque', () => {
    expect(pickLang(['es-ES', 'en'])).toBe('es')
    expect(pickLang(['fr-FR', 'ca-ES-valencia'])).toBe('ca')
    expect(pickLang(['GL-es'])).toBe('gl')
    expect(pickLang(['en-US'])).toBe('en')
    expect(pickLang(['eu'])).toBe('eu')
    expect(pickLang(['fr', 'de'])).toBe('eu')
    expect(pickLang([])).toBe('eu')
    expect(pickLang(undefined)).toBe('eu')
    expect(pickLang([null, undefined, ''])).toBe('eu')
  })

  it('has every message in the 5 languages', () => {
    expect(Object.keys(MESSAGES).sort()).toEqual(['ca', 'en', 'es', 'eu', 'gl'])
    for (const m of Object.values(MESSAGES)) {
      for (const v of Object.values(m)) expect(v.trim()).not.toBe('')
    }
    expect(MESSAGES.en.title).toBe('No connection')
    expect(MESSAGES.en.retry).toBe('Try again')
  })

  it('renders the bundled page in the device language and retries the live site', () => {
    const html = offlineHtml
    document.documentElement.innerHTML = html.replace(/^<!DOCTYPE html>/i, '')
    const go = vi.fn()
    expect(render(document, { languages: ['gl-ES'], language: 'gl-ES' }, go)).toBe('gl')
    expect(document.documentElement.lang).toBe('gl')
    expect(document.getElementById('title')?.textContent).toBe(MESSAGES.gl.title)
    expect(document.getElementById('text')?.textContent).toBe(MESSAGES.gl.text)
    const btn = document.getElementById('retry') as HTMLButtonElement
    expect(btn.textContent).toBe(MESSAGES.gl.retry)
    btn.click()
    expect(go).toHaveBeenCalledWith(APP_URL)
    // navigator.language only (old WebViews without navigator.languages)
    document.documentElement.innerHTML = html.replace(/^<!DOCTYPE html>/i, '')
    expect(render(document, { languages: [], language: 'es-MX' }, go)).toBe('es')
    // no inline script/style: a strict CSP works offline too
    expect(html).not.toMatch(/<script>(?!<)/)
    expect(html).not.toContain('style=')
  })

  it('Capacitor config: app id, live server URL, offline page and theme colour', () => {
    const cfg = JSON.parse(capConfigRaw)
    expect(cfg.appId).toBe('net.ddns.jonbul.mathclass')
    expect(cfg.appName).toBe('MathClass')
    expect(cfg.server.url).toBe('https://jonbul.ddns.net:10000')
    expect(`${cfg.server.url}/`).toBe(APP_URL)
    expect(cfg.server.cleartext).toBe(false)
    // the offline page imported above lives in webDir
    expect(cfg.webDir).toBe('capacitor-www')
    expect(cfg.server.errorPath).toBe('offline.html')
    expect(cfg.backgroundColor.toLowerCase()).toBe('#5b3df5')
    expect(cfg.appendUserAgent).toBe('MathClassApp')
  })
})

// ---------------------------------------------------------------- i18n
describe('cycle 8 strings', () => {
  it('exist in all five languages', () => {
    for (const loc of [en, es, eu, ca, gl]) {
      expect(loc.friends.title.trim()).not.toBe('')
      expect(loc.nav.friends.trim()).not.toBe('')
      expect(loc.android.getApp.trim()).not.toBe('')
      expect(loc.leaderboard.friends.trim()).not.toBe('')
      expect(loc.errors.already_friends.trim()).not.toBe('')
    }
    expect(new Set([en, es, eu, ca, gl].map((l) => l.friends.privacy)).size).toBe(5)
  })
})
