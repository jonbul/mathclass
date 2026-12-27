/// Cycle 52: Live Match without an account — coming in, "You are P3", nobody running the match, five languages.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, nextTick } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { LOCALES, type LiveState } from '@/api/types'
import { announcement } from '@/composables/useAnnouncer'
import { browserOnline } from '@/offline/connectivity'
import { guardDecision } from '@/router'
import { useAuthStore } from '@/stores/auth'
import { useLiveStore } from '@/stores/live'
import { listenForAppLinks } from '@/utils/appLinks'
import AppFooter from '@/components/AppFooter.vue'
import AppHeader from '@/components/AppHeader.vue'
import HomeView from '@/views/HomeView.vue'
import LiveRoomView from '@/views/LiveRoomView.vue'
import LiveView from '@/views/LiveView.vue'
import LoginView from '@/views/LoginView.vue'
import PrivacyView from '@/views/PrivacyView.vue'
import RegisterView from '@/views/RegisterView.vue'
import { FakeSocket, L, asking, choiceQuestion, guestState, liveState, place, revealing, stubSocket } from './live-fake'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const skills = [{ id: 8, key: 'count_to_20', world_key: 'numbers', title: L('Counting') }]
const preview = (over = {}) => ({
  code: 'ABC234', host: { name: 'P1', avatar: null }, phase: 'lobby', players: 3, max_players: 30, skill_ids: [8], questions: 5, pace: 'quick',
  can_join: true, reason: null, guests: true, skills, ...over,
})
const ROOM = '/live/ABC234'
const guestOk: Route = { method: 'POST', path: '/live/ABC234/guest', status: 201, body: { code: 'ABC234' } }
const refusedWith = (status: number, body: object): Route => ({ method: 'POST', path: '/live/ABC234/guest', status, body })
const unauthorized = { status: 401, body: { error: 'unauthorized', message: '' } }

const App = defineComponent({
  components: { AppHeader, AppFooter },
  template: '<div><AppHeader /><RouterView v-slot="{ Component, route }"><component :is="Component" :key="route.path" /></RouterView><AppFooter /></div>',
})
let mounted: VueWrapper | null = null

async function open(path: string, server: Route[] = [], who: Record<string, unknown> | null = null) {
  const calls = routeFetch([...server, guestOk, { path: ROOM, body: preview() }, { path: '/health', body: { version: '1' } }])
  const pinia = createPinia()
  setActivePinia(pinia)
  const auth = useAuthStore()
  if (who) auth.setUser(user(who) as never)
  const Dummy = defineComponent({ template: '<h1>other</h1>' })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'home', component: HomeView },
      { path: '/live', name: 'live', component: LiveView, meta: { auth: true } },
      { path: '/live/:code', name: 'live-room', component: LiveRoomView, props: (r) => ({ code: String(r.params.code) }) },
      { path: '/login', name: 'login', component: LoginView, meta: { guest: true } },
      { path: '/register', name: 'register', component: RegisterView, meta: { guest: true } },
      { path: '/privacy', name: 'privacy', component: PrivacyView },
      ...['learn', 'leaderboard', 'friends', 'profile'].map((n) => ({ path: `/${n}`, name: n, component: Dummy })),
    ],
  })
  router.beforeEach((to) => guardDecision(to, { loggedIn: auth.isLoggedIn, admin: false, mustChange: false }))
  await router.push(path)
  const w = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  mounted = w
  await flushPromises()
  return { w, router, calls, auth, live: useLiveStore() }
}
async function push(m: object) {
  FakeSocket.last.push(m)
  await flushPromises()
}
const id = (w: VueWrapper, name: string) => w.find(`[data-testid="${name}"]`)
async function playing(s: LiveState = guestState(), server: Route[] = []) {
  const r = await open(ROOM, server)
  await id(r.w, 'live-play-guest').trigger('click')
  await flushPromises()
  await push(s)
  return r
}
const asHost = (over: Parameters<typeof liveState>[0] = {}) => guestState({ ...over, me: { id: 1, host: true, guest: false, ...over.me } })
const confirmDialog = (w: VueWrapper) => w.find('dialog[open] [data-testid="dialog-confirm"]').trigger('click')

beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  stubSocket()
  vi.stubGlobal('scrollTo', vi.fn())
  localStorage.clear()
  sessionStorage.clear()
})
afterEach(() => {
  mounted?.unmount()
  mounted = null
  browserOnline.value = true
  delete window.mathclassOpenLink
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

describe('coming in without an account', () => {
  it('shows the room and two choices, and joins only with "Play as a guest"', async () => {
    const { w, calls } = await open(ROOM)
    const p = id(w, 'live-preview')
    expect(p.text()).toContain('You are invited to a Live Match')
    expect(p.text()).toContain('Counting') // the name comes with the room: there is no curriculum
    expect(id(w, 'live-names-hidden').text()).toContain('P1, P2, P3')
    expect(id(w, 'live-join').exists()).toBe(false)
    expect(id(w, 'live-login').attributes('href')).toBe(`/login?redirect=${ROOM}`)
    expect(calls.some((c) => c.method === 'POST')).toBe(false)
    expect(FakeSocket.all).toHaveLength(0)
    const b = id(w, 'live-play-guest')
    await Promise.all([b.trigger('click'), b.trigger('click')])
    await flushPromises()
    expect(calls.filter((c) => c.method === 'POST')).toEqual([{ method: 'POST', path: '/live/ABC234/guest', body: {} }])
    expect(FakeSocket.all).toHaveLength(1)
    await push(guestState())
    expect(id(w, 'live-lobby').exists()).toBe(true)
  })
  it('a whole match asks for nothing of an account, stores nothing and never goes to the login', async () => {
    const { w, calls, router } = await playing()
    for (const s of [
      guestState({ phase: 'countdown', round: 1, ends_in_ms: 3000 }),
      { ...asking(), ...guestState({ ...asking(), me: { id: 3, host: false, tries_left: 3 } }) },
      guestState({ ...revealing(), me: { id: 3, host: false } }),
      guestState({ phase: 'results', winners: [2], top: [place(2, 'x', 5, 1)], me: { id: 3, host: false } }),
      guestState(),
    ]) await push(s)
    expect([...new Set(calls.map((c) => c.path))].sort()).toEqual(['/health', '/live/ABC234', '/live/ABC234/guest'])
    expect(router.currentRoute.value.path).toBe(ROOM)
    expect(w.find('nav.nav').exists()).toBe(false)
    // (vue-router keeps the scroll position of each page while the tab is open)
    expect([Object.keys(localStorage), Object.keys(sessionStorage).filter((k) => k !== 'vue-router:scroll')]).toEqual([[], []])
  })
  it('a room that needs an account (or does not exist): log in, and back', async () => {
    const { router, calls } = await open(ROOM, [{ path: ROOM, ...unauthorized }])
    expect(router.currentRoute.value.fullPath).toBe(`/login?redirect=${ROOM}&account=live`)
    expect(calls.some((c) => c.path === '/live/mine' || c.path === '/curriculum')).toBe(false)
  })
  it('a reload in the middle of a match goes straight back; the waiting room asks only who is new', async () => {
    const { calls } = await open(ROOM, [{ path: ROOM, body: preview({ phase: 'question' }) }])
    expect(calls.map((c) => c.path)).toContain('/live/ABC234/guest')
    expect(FakeSocket.all).toHaveLength(1)
    FakeSocket.all.length = 0
    await open(ROOM, [{ path: ROOM, body: preview({ member: true }) }])
    expect(FakeSocket.all).toHaveLength(1)
    FakeSocket.all.length = 0
    await open(ROOM, [{ path: ROOM, body: preview({ member: false }) }])
    expect(FakeSocket.all).toHaveLength(0)
  })
  it.each([
    ['started', 'already started'],
    ['full', 'full'],
    ['locked', 'Nobody else can come'],
    ['removed', 'taken you out'],
  ])('says why there is no way in, before and after tapping: %s', async (reason, text) => {
    const a = await open(ROOM, [{ path: ROOM, body: preview({ can_join: false, reason }) }])
    expect(id(a.w, 'live-closed').text()).toContain(text)
    expect(id(a.w, 'live-exit').attributes('href')).toBe('/') // Live Match itself needs an account
    a.w.unmount()
    const b = await open(ROOM, [refusedWith(409, { error: 'live_not_joinable', message: '', reason })])
    await id(b.w, 'live-play-guest').trigger('click')
    await flushPromises()
    expect(id(b.w, 'live-closed').text()).toContain(text)
    expect(FakeSocket.all).toHaveLength(0)
  })
  it('the room closed before tapping, and too many tries', async () => {
    const a = await open(ROOM, [refusedWith(401, unauthorized.body)])
    await id(a.w, 'live-play-guest').trigger('click')
    await flushPromises()
    expect(id(a.w, 'live-closed').text()).toContain('doesn’t exist')
    expect(a.router.currentRoute.value.path).toBe(ROOM)
    a.w.unmount()
    const b = await open(ROOM, [refusedWith(429, { error: 'rate_limited', message: '' })])
    await id(b.w, 'live-play-guest').trigger('click')
    await flushPromises()
    expect(id(b.w, 'live-load-error').exists()).toBe(true)
  })
  it('logged in meanwhile in another tab: the account comes in', async () => {
    const { w, auth } = await open(ROOM, [refusedWith(409, { error: 'already_logged_in', message: '' }), { path: '/auth/me', body: { user: user() } }])
    await id(w, 'live-play-guest').trigger('click')
    await flushPromises()
    expect(auth.isLoggedIn).toBe(true)
    expect(id(w, 'live-join').exists()).toBe(true)
  })
  it('leaving the page while the place is on its way opens no connection', async () => {
    const { w } = await open(ROOM)
    void id(w, 'live-play-guest').trigger('click')
    w.unmount()
    await flushPromises()
    expect(FakeSocket.all).toHaveLength(0)
  })
  it('with an account it is "Join", and it plays as itself', async () => {
    const { w, calls } = await open(ROOM, [{ path: '/live/mine', body: { code: null } }], {})
    expect(id(w, 'live-names-hidden').exists()).toBe(true)
    expect(id(w, 'live-play-guest').exists()).toBe(false)
    await id(w, 'live-join').trigger('click')
    expect(FakeSocket.all).toHaveLength(1)
    expect(calls.some((c) => c.method === 'POST')).toBe(false)
  })
})

describe('P1, P2, P3…', () => {
  it('the waiting room: which one I am, a plain figure for everybody, and it is said', async () => {
    const { w } = await playing()
    expect(id(w, 'live-you-are').text()).toBe('You are P3')
    expect(announcement.value).toBe('You are P3')
    expect(id(w, 'live-players').text()).toContain('P1')
    expect(id(w, 'live-players').findAll('[data-testid="live-plain-face"]')).toHaveLength(3)
    expect(w.find('.room .avatar-svg').exists()).toBe(false)
    expect(w.find('[data-player="P3"]').text()).toContain('you')
    expect(id(w, 'live-topics').text()).toContain('Counting')
    expect(id(w, 'live-guest-tag').exists()).toBe(false) // only the host is told
  })
  it('during the match and at the end too', async () => {
    const { w } = await playing()
    await push(guestState({ phase: 'countdown', round: 1, ends_in_ms: 3000 }))
    expect(id(w, 'live-you-are').text()).toBe('You are P3')
    await push(guestState({ ...asking(1, { question: choiceQuestion() }), me: { id: 3, host: false, tries_left: 1 } }))
    expect(id(w, 'live-you-are').text()).toBe('You are P3')
    expect(id(w, 'live-sub').text()).toBe('0 of 2 have finished')
    await push(guestState({ ...revealing(1, { round_first: { id: 2, name: 'x' } }), me: { id: 3, host: false } }))
    expect(w.text()).toContain('P2 was the first')
    await push(guestState({ phase: 'results', winners: [2], top: [place(2, 'x', 5, 1)], me: { id: 3, host: false, score: 1, position: 2 } }))
    expect(id(w, 'live-winner').text()).toBe('P2 wins!')
    expect(id(w, 'live-you-are').text()).toContain('You are P3')
  })
  it('a room without guests is as before', async () => {
    await open(ROOM, [{ path: '/live/mine', body: { code: 'ABC234' } }], {})
    await push(liveState())
    for (const x of ['live-you-are', 'live-plain-face', 'live-lock-reminder', 'live-host-away']) expect(id(mounted!, x).exists()).toBe(false)
  })
  it('the big screen of who only runs the match does not say it to the class', async () => {
    await open(ROOM, [{ path: '/live/mine', body: { code: 'ABC234' } }], {})
    await push(guestState({ ...asking(), me: { id: 1, host: true, guest: false, plays: false } }))
    expect(id(mounted!, 'live-watch').exists()).toBe(true)
    expect(id(mounted!, 'live-you-are').exists()).toBe(false)
  })
})

describe('the host of a guest room', () => {
  const host = async (s: LiveState) => {
    const r = await open(ROOM, [{ path: '/live/mine', body: { code: 'ABC234' } }], {})
    await push(s)
    return r
  }
  it('is reminded to lock the room, and sees who has no account', async () => {
    const players = asHost().players!.map((p) => ({ ...p, guest: p.id === 3 }))
    const { w } = await host(asHost({ players }))
    expect(id(w, 'live-lock-reminder').text()).toContain('Don’t let anybody else in')
    expect(w.findAll('[data-testid="live-guest-tag"]')).toHaveLength(1)
    expect(w.find('[data-player="P3"]').text()).toContain('no account')
    await push(asHost({ players, locked: true }))
    expect(id(w, 'live-lock-reminder').exists()).toBe(false)
  })
  it('leaving says that the room closes when nobody else could run it', async () => {
    const all = asHost().players!.map((p) => ({ ...p, guest: !p.host }))
    const { w } = await host(asHost({ players: all }))
    await id(w, 'live-leave').trigger('click')
    await flushPromises()
    expect(w.find('dialog[open]').text()).toContain('the room will close for everybody')
    await push(asHost({ players: all.map((p) => ({ ...p, guest: p.id === 3 })) }))
    expect(w.find('dialog[open]').text()).toContain('Another player will run the match')
  })
  it('changing the match does not touch who can join', async () => {
    const { w } = await host(asHost())
    await id(w, 'live-change').trigger('click')
    await flushPromises()
    expect(id(w, 'live-guests').exists()).toBe(false)
  })
  it('the waiting room says who can join, unless it is locked', async () => {
    const { w } = await host(asHost())
    expect(id(w, 'live-open-to').text()).toContain('even without an account')
    await push(liveState({ settings: { ...asHost().settings, guests: false } }))
    expect(id(w, 'live-open-to').text()).toBe('Only people with an account can join.')
    await push(asHost({ locked: true }))
    expect(id(w, 'live-open-to').exists()).toBe(false)
  })
  it('who can join is chosen when the room is made: anyone with the link, unless changed', async () => {
    const { w, calls } = await open('/live', [
      { path: '/live/mine', body: { code: null } },
      { path: '/live/open', body: { rooms: [] } },
      { path: '/live/topics', body: { skill_ids: [8] } },
      { path: '/curriculum', body: { worlds: [{ id: 1, key: 'numbers', order: 1, title: L('Numbers'), description: L(''), unlocked: true, skills: [{ id: 8, key: 's8', order: 1, title: L('Counting'), description: L(''), unlocked: true, stars: 0, best_score: 0 }] }] } },
      { method: 'POST', path: '/live', status: 201, body: { code: 'ABC234' } },
    ], {})
    await id(w, 'live-create').trigger('click')
    await flushPromises()
    const s = w.find<HTMLInputElement>('[data-testid="live-guests"]')
    expect(s.element.checked).toBe(true)
    expect(s.element.closest('label')?.textContent).toContain('hidden')
    await w.find('[data-skill="8"]').trigger('change')
    await id(w, 'live-settings').trigger('submit')
    await flushPromises()
    expect(calls.find((c) => c.method === 'POST')?.body).toMatchObject({ guests: true })
  })
})

describe('waiting, the end and leaving', () => {
  it('nobody is running the match: wait, in the lobby and in the results', async () => {
    const { w } = await playing(guestState({ host_away: true }))
    expect(id(w, 'live-host-away').text()).toContain('Nobody is running the match')
    await push(guestState())
    expect(id(w, 'live-host-away').exists()).toBe(false)
    expect(id(w, 'live-lobby').text()).toContain('P1 will start the match')
    await push(guestState({ phase: 'results', winners: [], top: [], host_away: true }))
    expect(id(w, 'live-host-away').text()).toContain('Nobody is running the match')
  })
  it('after the match a guest is offered an account; the others are not', async () => {
    const { w } = await playing(guestState({ phase: 'results', winners: [], top: [] }))
    expect(id(w, 'live-account').find('a').attributes('href')).toBe('/register')
    expect(w.find('dialog[open]').exists()).toBe(false)
    w.unmount()
    await open(ROOM, [{ path: '/live/mine', body: { code: 'ABC234' } }], {})
    await push(asHost({ phase: 'results', winners: [], top: [] }))
    expect(id(mounted!, 'live-account').exists()).toBe(false)
  })
  it('leaving a match asks, also towards the login, and ends on the home page', async () => {
    const { w, router } = await playing()
    await push(guestState({ ...asking(), me: { id: 3, host: false, tries_left: 3 } }))
    await w.find('header a[href="/login"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe(ROOM)
    expect(w.find('dialog[open]').text()).toContain('the same link')
    await w.find('dialog[open] .btn-ghost').trigger('click')
    await id(w, 'live-quit').trigger('click')
    await flushPromises()
    await confirmDialog(w)
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/')
  })
  it('leaving the waiting room is at once', async () => {
    const { w, router } = await playing()
    await id(w, 'live-leave').trigger('click')
    await flushPromises()
    expect(FakeSocket.last.sent).toEqual([{ type: 'leave' }])
    expect(router.currentRoute.value.path).toBe('/')
  })
})

describe('losing the connection', () => {
  async function threeFailures(answer: Route) {
    const { live, calls, router, w } = await playing()
    routeFetch([answer]) // from now on
    vi.useFakeTimers()
    for (const ms of [500, 1000, 2000]) {
      FakeSocket.last.end(1006)
      await vi.advanceTimersByTimeAsync(ms)
    }
    await nextTick()
    return { live, calls, router, w }
  }
  it('comes back by itself with the same place', async () => {
    const { live, w } = await threeFailures(guestOk)
    expect(live.status).toBe('reconnecting')
    FakeSocket.last.push(guestState())
    await nextTick()
    expect(id(w, 'live-you-are').text()).toBe('You are P3')
  })
  it('the room is gone: says so, without asking to log in', async () => {
    const { live, router, w } = await threeFailures(refusedWith(401, unauthorized.body))
    expect([live.status, live.closeCode]).toEqual(['closed', 4004])
    expect(id(w, 'live-closed').text()).toContain('doesn’t exist')
    expect(router.currentRoute.value.path).toBe(ROOM)
  })
  it('the place is lost: says why', async () => {
    const { live } = await threeFailures(refusedWith(409, { error: 'live_not_joinable', message: '', reason: 'removed' }))
    expect(live.closeCode).toBe(4003)
  })
})

describe('links from the Android app', () => {
  const native = () => Object.assign(window, { Capacitor: { isNativePlatform: () => true } })
  afterEach(() => {
    delete (window as { Capacitor?: unknown }).Capacitor
  })
  it('only exist in the app', async () => {
    const { router } = await open('/')
    listenForAppLinks(router)
    expect(window.mathclassOpenLink).toBeUndefined()
  })
  it('open the room; anything else is refused', async () => {
    native()
    const { router } = await open('/')
    listenForAppLinks(router)
    for (const bad of ['/profile', '/live/ABC23', '/live/ABC230', 'https://evil.example/live/ABC234', '/live/ABC234/../x', '']) expect(window.mathclassOpenLink!(bad)).toBe(false)
    expect(window.mathclassOpenLink!(ROOM)).toBe(true)
    await flushPromises()
    expect(router.currentRoute.value.path).toBe(ROOM)
  })
  it('a match being played is not lost without asking; its own link changes nothing', async () => {
    native()
    const { w, router } = await playing(undefined, [{ path: '/live/XYZ789', body: preview({ code: 'XYZ789' }) }])
    listenForAppLinks(router)
    await push(guestState({ ...asking(), me: { id: 3, host: false, tries_left: 3 } }))
    expect(window.mathclassOpenLink!(ROOM)).toBe(true)
    await flushPromises()
    expect(w.find('dialog[open]').exists()).toBe(false)
    expect(window.mathclassOpenLink!('/live/XYZ789')).toBe(true)
    await flushPromises()
    expect(router.currentRoute.value.path).toBe(ROOM)
    expect(id(w, 'live-question').exists()).toBe(true)
    await confirmDialog(w)
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/live/XYZ789')
    expect(id(w, 'live-preview').exists()).toBe(true)
  })
})

describe('five languages', () => {
  it.each(LOCALES)('%s: every new text is there', async (lang) => {
    const { w } = await playing()
    applyLocale(lang)
    const seen: string[] = []
    const look = () => seen.push(w.find('.room').text())
    for (const s of [
      guestState(),
      guestState({ host_away: true }),
      asHost({ players: asHost().players!.map((p) => ({ ...p, guest: p.id === 3 })) }),
      guestState({ phase: 'countdown', round: 1, ends_in_ms: 3000 }),
      guestState({ ...asking(), me: { id: 3, host: false, tries_left: 3 } }),
      guestState({ phase: 'results', winners: [2], top: [place(2, 'x', 5, 1)], host_away: true, me: { id: 3, host: false, score: 1, position: 2 } }),
    ]) {
      await push(s)
      look()
    }
    w.unmount()
    const p = await open(ROOM)
    seen.push(p.w.find('.room').text())
    p.w.unmount()
    const v = await open('/privacy')
    for (const x of ['store', 'see', 'cookie']) seen.push(id(v.w, `privacy-guest-${x}`).text())
    expect(seen[seen.length - 1]).toContain('mc_guest')
    expect(seen.filter((x) => !x || /\b(live|privacy|common)\.[a-z]|\{[a-z]+\}| \| /i.test(x))).toEqual([])
    applyLocale('en')
  })
  it('the texts differ from English and keep their gaps', () => {
    const keys = ['guestsTitle', 'guests', 'guestsHint', 'invited', 'namesHidden', 'playAsGuest', 'youAre', 'guestTag', 'lockReminder', 'hostAway', 'quitTextGuest', 'accountTitle', 'accountText', 'accountButton']
    const at = (l: string) => (i18n.global.getLocaleMessage(l as 'en') as unknown as { live: Record<string, string> }).live
    for (const l of LOCALES.filter((x) => x !== 'en')) for (const k of keys) expect(at(l)[k], `${l} ${k}`).not.toBe(at('en')[k])
    for (const l of LOCALES) {
      expect(at(l).youAre).toContain('{name}')
      expect(at(l).lockReminder).toContain('{lock}')
      for (const k of ['guestsHint', 'namesHidden']) expect(at(l)[k]).toContain('P1, P2, P3')
    }
  })
})
