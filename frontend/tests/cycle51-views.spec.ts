/// Cycle 51: Live Match screens — coming in, every phase, the host, reconnection, closed rooms, five languages.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, nextTick } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { announcement } from '@/composables/useAnnouncer'
import { guardDecision, router as appRouter } from '@/router'
import { BUSY_ROUTES } from '@/pwa/recovery'
import { browserOnline } from '@/offline/connectivity'
import { useAuthStore } from '@/stores/auth'
import { useLiveStore } from '@/stores/live'
import AppHeader from '@/components/AppHeader.vue'
import LiveQr from '@/components/live/LiveQr.vue'
import HomeView from '@/views/HomeView.vue'
import LiveView from '@/views/LiveView.vue'
import LiveRoomView from '@/views/LiveRoomView.vue'
import LoginView from '@/views/LoginView.vue'
import RegisterView from '@/views/RegisterView.vue'
import type { LiveState } from '@/api/types'
import { FakeSocket, L, asking, choiceQuestion, liveState, place, revealing, stubSocket } from './live-fake'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const skill = (id: number, title: string, unlocked = true) => ({
  id, key: `s${id}`, order: id, title: L(title), description: L(''), unlocked, stars: 0, best_score: 0,
})
const curriculum = {
  worlds: [
    { id: 1, key: 'numbers', order: 1, title: L('Numbers'), description: L(''), unlocked: true, skills: [skill(8, 'Counting'), skill(9, 'Comparing')] },
    { id: 2, key: 'fractions', order: 2, title: L('Fractions'), description: L(''), unlocked: false, skills: [10, 11, 12, 13].map((n) => skill(n, `Topic ${n}`, false)) },
  ],
}
const preview = (over = {}) => ({
  code: 'ABC234', host: { name: 'ana', avatar: null }, phase: 'lobby', players: 3, max_players: 30, skill_ids: [8], questions: 5, pace: 'quick',
  can_join: true, reason: null, ...over,
})
const routes = (over: Route[] = []): Route[] => [
  ...over,
  { path: '/curriculum', body: curriculum },
  { path: '/live/topics', body: { skill_ids: [8, 9, 10, 11, 12, 13] } },
  { path: '/live/mine', body: { code: null } },
  { path: '/live/open', body: { rooms: [] } },
  { path: '/live/ABC234', body: preview() },
]

const Dummy = defineComponent({ template: '<h1>other</h1>' })
const App = defineComponent({ components: { AppHeader }, template: '<div><AppHeader /><RouterView v-slot="{ Component, route }"><component :is="Component" :key="route.path" /></RouterView></div>' })
let mounted: VueWrapper | null = null

async function open(path: string, server: Route[] = [], who: Record<string, unknown> | null = {}) {
  const calls = routeFetch(routes(server))
  const pinia = createPinia()
  setActivePinia(pinia)
  const auth = useAuthStore()
  if (who) auth.setUser(user(who) as never)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'home', component: HomeView },
      { path: '/live', name: 'live', component: LiveView, meta: { auth: true } },
      { path: '/live/:code', name: 'live-room', component: LiveRoomView, props: (r) => ({ code: String(r.params.code) }) },
      { path: '/login', name: 'login', component: LoginView, meta: { guest: true } },
      { path: '/register', name: 'register', component: RegisterView, meta: { guest: true } },
      ...['learn', 'leaderboard', 'friends', 'profile', 'privacy'].map((n) => ({ path: `/${n}`, name: n, component: Dummy })),
    ],
  })
  router.beforeEach((to) => guardDecision(to, { loggedIn: auth.isLoggedIn, admin: false, mustChange: false }))
  await router.push(path)
  const w = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  mounted = w
  await flushPromises()
  return { w, router, calls, auth, live: useLiveStore() }
}
/** In the room, with the server's first message. */
async function inRoom(s: LiveState = liveState()) {
  const r = await open('/live/ABC234', [{ path: '/live/mine', body: { code: 'ABC234' } }])
  await push(s)
  return r
}
async function push(m: object) {
  FakeSocket.last.push(m)
  await flushPromises()
}
const id = (w: VueWrapper, name: string) => w.find(`[data-testid="${name}"]`)
const sent = () => FakeSocket.last.sent
const type = async (w: VueWrapper, text: string) => {
  await w.find('.answer-input').setValue(text)
  await w.find('.answer-form').trigger('submit')
}
const confirmDialog = (w: VueWrapper) => w.find('dialog[open] [data-testid="dialog-confirm"]').trigger('click')

beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  stubSocket()
  vi.stubGlobal('scrollTo', vi.fn())
})
afterEach(() => {
  mounted?.unmount()
  mounted = null
  browserOnline.value = true
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

describe('coming in', () => {
  it('Home and the duels page lead to Live Match', async () => {
    const { w, router } = await open('/')
    await id(w, 'live-card').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/live')
    expect(appRouter.resolve('/live/ABC234').name).toBe('live-room')
    expect(appRouter.resolve('/live').meta.auth).toBe(true)
    expect(appRouter.resolve('/live/ABC234').meta.auth).toBeUndefined() // cycle 52: the server says which rooms need a session
    expect(BUSY_ROUTES).toContain('live-room') // no automatic reload in the middle of a match
  })
  it('a link without a session: log in (or register) and back to the room', async () => {
    const back = '/live/ABC234'
    const room: Route = {
      path: back,
      get status() {
        return useAuthStore().isLoggedIn ? 200 : 401
      },
      get body() {
        return useAuthStore().isLoggedIn ? preview() : { error: 'unauthorized', message: '' }
      },
    }
    const { w, router } = await open(back, [room, { method: 'POST', path: '/auth/login', body: { user: user() } }], null)
    expect(router.currentRoute.value.fullPath).toBe(`/login?redirect=${back}&account=live`)
    expect(id(w, 'live-need-account').text()).toContain('You need an account to join this match')
    expect(w.find('.switch a').attributes('href')).toBe(`/register?redirect=${back}`)
    await w.find('#login').setValue('ana')
    await w.find('input[type=password]').setValue('secret-secret')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe(back)
    expect(id(w, 'live-preview').exists()).toBe(true)
  })
  it('registering goes back to the room too', async () => {
    const { w, router } = await open('/register?redirect=/live/ABC234', [{ method: 'POST', path: '/auth/register', body: { user: user() } }], null)
    expect(w.find('.switch a').attributes('href')).toBe('/login?redirect=/live/ABC234')
    await w.find('[data-testid=age-14plus]').setValue()
    await w.find('#email').setValue('a@example.com')
    await w.find('#username').setValue('ana')
    for (const p of w.findAll('input[type=password]')) await p.setValue('secret-secret')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/live/ABC234')
  })
  it('a link shows the room and joins only with "Join"', async () => {
    const { w } = await open('/live/abc234')
    expect(id(w, 'live-preview').text()).toContain('ana invites you')
    expect(id(w, 'live-preview').text()).toContain('3 people in the room')
    expect(id(w, 'live-preview').text()).toContain('Counting')
    expect(FakeSocket.all).toHaveLength(0)
    await id(w, 'live-join').trigger('click')
    expect(FakeSocket.last.url).toMatch(/^ws:\/\/.*\/api\/live\/ABC234\/ws$/)
    await push(liveState({ me: { id: 2, host: false } }))
    expect(id(w, 'live-lobby').exists()).toBe(true)
  })
  it('the room I am already in opens at once', async () => {
    await open('/live/ABC234', [{ path: '/live/mine', body: { code: 'ABC234' } }])
    expect(FakeSocket.all).toHaveLength(1)
  })
  it.each([
    ['started', 'already started'],
    ['full', 'full'],
    ['locked', 'Nobody else can come'],
    ['removed', 'taken you out'],
  ])('says why it cannot be joined: %s', async (reason, text) => {
    const { w } = await open('/live/ABC234', [{ path: '/live/ABC234', body: preview({ can_join: false, reason }) }])
    expect(id(w, 'live-closed').text()).toContain(text)
    expect(id(w, 'live-join').exists()).toBe(false)
  })
  it('a room that does not exist, and a code that cannot exist (no request)', async () => {
    const a = await open('/live/ZZZ234')
    expect(id(a.w, 'live-load-error').text()).toContain('doesn’t exist')
    a.w.unmount()
    const b = await open('/live/nope')
    expect(id(b.w, 'live-closed').text()).toContain('doesn’t exist')
    expect(b.calls.filter((c) => c.path.startsWith('/live/'))).toEqual([])
  })
  it('a code typed any way opens its room; a wrong one is explained', async () => {
    const { w, router } = await open('/live')
    await w.find('#live-code').setValue('abc')
    await w.find('form.enter').trigger('submit')
    expect(w.find('#live-code-hint').text()).toContain('6 letters')
    expect(w.find('#live-code').attributes('aria-invalid')).toBe('true')
    await w.find('#live-code').setValue(' abc 234')
    await w.find('form.enter').trigger('submit')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/live/ABC234')
  })
  it('offers my open room, and explains that it needs a connection', async () => {
    const { w } = await open('/live', [{ path: '/live/mine', body: { code: 'ABC234' } }])
    expect(id(w, 'live-return').attributes('href')).toBe('/live/ABC234')
    browserOnline.value = false
    await nextTick()
    expect(id(w, 'live-offline').text()).toContain('needs the internet')
    expect(id(w, 'live-create').exists()).toBe(false)
  })
})

describe('creating', () => {
  it('chooses 1 to 5 topics, questions, pace and role', async () => {
    const { w, calls, router } = await open('/live', [{ method: 'POST', path: '/live', status: 201, body: { code: 'ABC234' } }])
    await id(w, 'live-create').trigger('click')
    await flushPromises()
    const f = id(w, 'live-settings')
    await f.trigger('submit')
    expect(f.text()).toContain('Choose at least one topic')
    for (const n of [8, 9, 10, 11, 12]) await f.find(`[data-skill="${n}"]`).trigger('change')
    expect(f.text()).toContain('You have 5')
    expect(f.find('[data-skill="13"]').attributes('disabled')).toBeDefined()
    expect(f.findAll('.world')[1].text()).toContain('New to you') // a locked topic may be chosen
    for (const chip of f.findAll('.chip').slice(1).reverse()) await chip.trigger('click')
    await f.find('input[type=radio][value="5"]').setValue()
    await f.find('input[type=radio][value="quick"]').setValue()
    await f.find('input[type=radio][value="false"]').setValue()
    await id(w, 'live-accounts').setValue()
    await f.trigger('submit')
    await flushPromises()
    expect(calls.find((c) => c.method === 'POST')?.body).toEqual({ skill_ids: [8], questions: 5, pace: 'quick', host_plays: false, guests: false, open: false })
    expect(router.currentRoute.value.path).toBe('/live/ABC234')
  })
  it('an open room already: says so and offers it', async () => {
    const { w } = await open('/live', [{ method: 'POST', path: '/live', status: 409, body: { error: 'live_room_open', message: '', code: 'XYZ789' } }])
    await id(w, 'live-create').trigger('click')
    await flushPromises()
    await w.find('[data-skill="8"]').trigger('change')
    await id(w, 'live-settings').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('You already have an open room')
    expect(id(w, 'live-return').attributes('href')).toBe('/live/XYZ789')
  })
})

describe('the waiting room', () => {
  it('shows the code, the link, a QR drawn here, the players and the topics', async () => {
    const copy = vi.fn(async () => undefined)
    vi.stubGlobal('navigator', Object.assign(Object.create(navigator), { clipboard: { writeText: copy } }))
    const { w } = await inRoom(liveState({ topics: [{ skill_id: 8, new_to_me: true, new_to: 5 }], expires_in_ms: 119_000 }))
    expect(id(w, 'live-code').text()).toContain('ABC 234')
    await vi.waitFor(() => expect(id(w, 'live-qr').exists()).toBe(true))
    expect(id(w, 'live-qr').attributes('aria-label')).toContain('ABC 234')
    expect(w.html()).not.toMatch(/<img|https?:\/\/(?!localhost)/)
    await id(w, 'live-copy').trigger('click')
    await flushPromises()
    expect(copy).toHaveBeenCalledWith(`${location.origin}/live/ABC234`)
    expect(id(w, 'live-topics').text()).toContain('New to you')
    expect(id(w, 'live-topics').text()).toContain('New to 5 players')
    expect(id(w, 'live-players').findAll('li')).toHaveLength(2)
    expect(id(w, 'live-lobby').text()).toContain('closes in 2 minutes')
  })
  it('the QR code says exactly the link (finder patterns and quiet zone)', async () => {
    const q = mount(LiveQr, { props: { text: 'https://mathclass.jaes.app/live/ABC234', label: 'x' } })
    await vi.waitFor(() => expect(q.find('path').exists()).toBe(true))
    const size = Number(q.find('svg').attributes('viewBox')!.split(' ')[2])
    const dark = new Set([...q.find('path').attributes('d')!.matchAll(/M(\d+) (\d+)/g)].map((m) => `${m[1]},${m[2]}`))
    for (const [x, y] of [[4, 4], [size - 5, 4], [4, size - 5]]) expect(dark.has(`${x},${y}`)).toBe(true)
    expect(dark.has(`${size - 5},${size - 5}`) && dark.has('3,3')).toBe(false)
    q.unmount()
  })
  it('the host starts with two connected players, locks, and removes after confirming', async () => {
    const { w } = await inRoom(liveState({ players: [liveState().players![0], { ...liveState().players![1], connected: false }] }))
    expect(id(w, 'live-start').attributes('disabled')).toBeDefined()
    expect(w.text()).toContain('At least 2 players')
    expect(w.find('[data-player="bob"]').text()).toContain('coming back')
    await push(liveState())
    await id(w, 'live-start').trigger('click')
    await id(w, 'live-lock').trigger('change')
    expect(w.find('[data-player="ana"] [data-action=remove]').exists()).toBe(false)
    await w.find('[data-player="bob"] [data-action=remove]').trigger('click')
    expect(sent()).toHaveLength(2) // not yet
    await flushPromises()
    await confirmDialog(w)
    expect(sent()).toEqual([{ type: 'start' }, { type: 'lock', locked: true }, { type: 'remove', id: 2 }])
  })
  it('a refused action is explained', async () => {
    const { w } = await inRoom()
    await push({ type: 'error', code: 'not_enough_players' })
    expect(id(w, 'live-refusal').text()).toContain('enough players')
    expect(id(w, 'live-refusal').attributes('role')).toBe('alert')
  })
  it('the host changes the match; the others only wait', async () => {
    const { w } = await inRoom()
    await id(w, 'live-change').trigger('click')
    await flushPromises()
    await w.find('input[type=radio][value="20"]').setValue()
    await id(w, 'live-settings').trigger('submit')
    expect(sent()).toEqual([{ type: 'settings', skill_ids: [8], questions: 20, pace: 'quick', host_plays: true }])
    await push(liveState({ me: { id: 2, host: false } }))
    for (const x of ['live-start', 'live-lock', 'live-change']) expect(id(w, x).exists()).toBe(false)
    expect(w.find('[data-action=remove]').exists()).toBe(false)
    expect(w.text()).toContain('ana will start the match')
  })
  it('tells a player who becomes the host', async () => {
    const { w } = await inRoom(liveState({ me: { id: 2, host: false } }))
    expect(id(w, 'live-notice').exists()).toBe(false)
    await push(liveState({ me: { id: 2, host: true } }))
    expect(id(w, 'live-notice').text()).toContain('Now you run the match')
    expect(announcement.value).toContain('Now you run the match')
  })
  it('a guest leaves at once; the host is asked first', async () => {
    const a = await inRoom(liveState({ me: { id: 2, host: false } }))
    await id(a.w, 'live-leave').trigger('click')
    await flushPromises()
    expect(sent()).toEqual([{ type: 'leave' }])
    expect(a.router.currentRoute.value.path).toBe('/live')
    a.w.unmount()
    const b = await inRoom()
    await id(b.w, 'live-leave').trigger('click')
    await flushPromises()
    expect(sent()).toEqual([])
    await confirmDialog(b.w)
    await flushPromises()
    expect(sent()).toEqual([{ type: 'leave' }])
  })
})

describe('a question', () => {
  it('keeps what the child is typing when news arrive', async () => {
    const { w } = await inRoom(liveState({ phase: 'countdown', ends_in_ms: 3000 }))
    expect(w.find('[data-warmup="countdown"]').text()).toContain('Get ready')
    await push(asking())
    const box = w.find<HTMLInputElement>('.answer-input')
    expect(document.activeElement).toBe(box.element)
    await box.setValue('12')
    await push({ type: 'progress', answered: 1, answering: 2, ends_in_ms: 10_000 })
    await push(asking(1, { answered: 1, ends_in_ms: 9900, top: [place(2, 'bob', 5, 1)] }))
    expect(w.find('.answer-input').element).toBe(box.element)
    expect(box.element.value).toBe('12')
    expect(document.activeElement).toBe(box.element)
    expect(id(w, 'live-sub').text()).toBe('1 of 2 have finished')
    expect(id(w, 'live-message').text()).toContain('Somebody got it right')
  })
  it('counts down before every question, saying which one comes', async () => {
    const { w } = await inRoom(liveState({ phase: 'countdown', round: 1, ends_in_ms: 3000 }))
    const text = () => w.find('[data-warmup="countdown"]').text()
    expect(text()).toContain('Question 1 of 5')
    await push(liveState({ phase: 'countdown', round: 3, ends_in_ms: 3000 }))
    expect(text()).toContain('Question 3 of 5')
    await push(liveState({ phase: 'countdown', round: 7, sudden_death: true, sudden_round: 2, ends_in_ms: 3000 }))
    expect(text()).toContain('Tie-break: question 2')
  })
  it('says the question once, and nothing for every new number', async () => {
    const { w } = await inRoom(liveState())
    await push(asking())
    expect(announcement.value).toBe('Question 1 of 5. Work it out 1 plus 1 equals ?')
    await push({ type: 'progress', answered: 1, answering: 9, ends_in_ms: 29_900 })
    expect(announcement.value).toContain('Question 1 of 5')
    expect(id(w, 'live-timer').attributes('aria-live')).toBeUndefined()
  })
  it('wrong: another try with the old answer selected; right: done, without the points yet', async () => {
    const { w } = await inRoom(liveState())
    await push(asking())
    await type(w, '9')
    expect(sent()[0]).toMatchObject({ type: 'answer', round: 1, answer: '9' })
    await push({ type: 'answer_result', round: 1, correct: false, tries_left: 2 })
    expect(id(w, 'live-message').text()).toContain('2 tries left')
    expect(id(w, 'live-message').find('.icon').text()).toBe('✗') // not by colour alone
    expect(announcement.value).toContain('2 tries left')
    const box = w.find<HTMLInputElement>('.answer-input').element
    expect([box.selectionStart, box.selectionEnd, box.readOnly]).toEqual([0, 1, false])
    await type(w, '2')
    await push({ type: 'answer_result', round: 1, correct: true, tries_left: 1 })
    expect(id(w, 'live-message').text()).toContain('Correct!')
    expect(id(w, 'live-message').text()).not.toMatch(/\d/)
    expect(box.readOnly).toBe(true)
  })
  it('an unreadable answer keeps the try; a choice has only one', async () => {
    const { w } = await inRoom(liveState())
    await push(asking())
    await type(w, '1/')
    await push({ type: 'invalid_answer', round: 1 })
    expect(id(w, 'live-message').text()).toContain('haven’t lost a try')
    await push(asking(2, { question: choiceQuestion(2), me: { tries_left: 1 } }))
    expect(id(w, 'live-message').text()).toBe('You have 1 try.')
    await w.findAll('.choice')[0].trigger('click')
    await push({ type: 'answer_result', round: 2, correct: false, tries_left: 0 })
    expect(id(w, 'live-message').text()).toContain('Not this time')
    expect(w.findAll('.choice').every((c) => c.attributes('disabled') !== undefined)).toBe(true)
  })
  it('the host who only hosts gets a screen to read: no answer box, no own points', async () => {
    const { w } = await inRoom(liveState({ me: { plays: false } }))
    await push(asking(1, { question: choiceQuestion(), answered: 4, answering: 28, top: [place(2, 'bob', 5, 1)], players: liveState().players, me: { host: true, plays: false } }))
    expect(w.find('.room').classes()).toContain('wide')
    expect(id(w, 'live-watch').text()).toContain('1 + 1')
    expect(id(w, 'live-watch').findAll('.choice')).toHaveLength(3)
    expect(w.find('button.choice, .answer-input').exists()).toBe(false)
    expect(id(w, 'live-sub').text()).toBe('4 of 28 have finished')
    expect(id(w, 'live-top').text()).toContain('bob')
    expect(id(w, 'live-mine').exists()).toBe(false)
    await id(w, 'live-end').trigger('click')
    await flushPromises()
    await confirmDialog(w)
    expect(sent()).toEqual([{ type: 'end' }])
  })
  it('leaving asks first, keeps the place, and the tab bar makes room for the keypad', async () => {
    const { w, router } = await inRoom(liveState())
    await push(asking())
    expect(w.find('nav.nav').classes()).toContain('in-practice')
    await id(w, 'live-quit').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/live/ABC234')
    const s = FakeSocket.last
    await confirmDialog(w)
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/live')
    expect(s.sent).toEqual([]) // not `leave`: coming back is possible
    expect(s.closedWith).toBe(1000)
  })
  it('offers the minus key when any of the room’s topics may need it', async () => {
    mockMatchMedia(true)
    const world = { ...curriculum.worlds[0], id: 6, key: 'integers_powers', skills: [skill(60, 'Integers')] }
    const { w } = await open('/live/ABC234', [
      { path: '/curriculum', body: { worlds: [...curriculum.worlds, world] } },
      { path: '/live/mine', body: { code: 'ABC234' } },
    ])
    await push(asking())
    expect(w.find('[data-key="-"]').exists()).toBe(false)
    await push(asking(2, { settings: { ...liveState().settings, skill_ids: [8, 60] } }))
    expect(w.find('[data-key="-"]').exists()).toBe(true)
  })
})

describe('the answer, the tie-break and the results', () => {
  it('shows the answer, my points, who was first and the top 3', async () => {
    const { w } = await inRoom(liveState())
    await push(revealing(1, {
      explanation: L('Add one.'), round_first: { id: 2, name: 'bob' }, top: [place(2, 'bob', 5, 1), place(1, 'ana', 3, 2)],
      me: { score: 3, points: 3, correct: true, done: true, position: 2 },
    }))
    expect(id(w, 'live-answer').text()).toBe('2')
    expect(id(w, 'live-gained').text()).toContain('+3 points')
    expect(w.text()).toContain('bob was the first')
    expect(w.text()).toContain('Add one.')
    expect(document.activeElement?.tagName).toBe('H1')
    expect(announcement.value).toContain('+3 points')
    await push(revealing(2, { top: [], me: { points: 0, correct: null } }))
    expect(w.text()).toContain('Nobody got it this time')
  })
  it('one reaction per second', async () => {
    const { w } = await inRoom(liveState())
    await push(revealing())
    const b = w.find('[data-reaction="well_played"]')
    await b.trigger('click')
    await b.trigger('click')
    expect(sent()).toEqual([{ type: 'reaction', reaction: 'well_played' }])
    await push({ type: 'reaction', id: 2, name: 'bob', reaction: 'good_game' })
    expect(id(w, 'live-reactions-seen').text()).toContain('bob: Good game')
  })
  it('the tie: who plays it and who watches', async () => {
    const tie = { phase: 'sudden_intro' as const, ends_in_ms: 4000, top: [place(2, 'bob', 8, 1), place(3, 'eva', 8, 1), place(1, 'ana', 5, 3)], sudden_death: true }
    const { w } = await inRoom(liveState())
    await push(liveState({ ...tie, me: { in_sudden_death: true } }))
    expect(w.text()).toContain('You are in the tie-break')
    await push(liveState({ ...tie, me: { in_sudden_death: false } }))
    expect(w.text()).toContain('bob and eva play the tie-break')
    await push(asking(6, { sudden_death: true, sudden_round: 1, me: { in_sudden_death: false } }))
    expect(id(w, 'live-question').text()).toContain('Tie-break: question 1')
    expect(id(w, 'live-watch').exists()).toBe(true)
    expect(w.find('.answer-input').exists()).toBe(false)
  })
  const ended = (over: Parameters<typeof liveState>[0]) => liveState({ phase: 'results', player_count: 12, top: [place(2, 'bob', 8, 1)], winners: [2], ...over })
  it('the winner for everybody, my place only for me, and nothing about being last', async () => {
    const { w } = await inRoom(ended({ me: { id: 1, host: false, score: 1, position: 12 } }))
    expect(id(w, 'live-winner').text()).toBe('bob wins!')
    expect(id(w, 'live-mine').text()).toContain('1 point · Place 12')
    expect(id(w, 'live-mine').text()).toContain('Only you can see this')
    expect(id(w, 'live-results').text()).not.toMatch(/last|of 12|12 players/i)
    expect(id(w, 'live-top').findAll('li')).toHaveLength(1)
    expect(id(w, 'live-again').exists()).toBe(false)
    expect(id(w, 'live-results').text()).toContain('bob can start another match'.replace('bob', 'ana'))
  })
  it('without points there is no place, only kind words', async () => {
    const { w } = await inRoom(ended({ me: { host: false, score: 0, position: 12 } }))
    expect(id(w, 'live-mine').text()).toContain('The next match is a new chance')
    expect(id(w, 'live-mine').text()).not.toContain('12')
  })
  it('winning, sharing the win and nobody scoring', async () => {
    const { w } = await inRoom(ended({ winners: [1], me: { score: 9, position: 1 } }))
    expect(id(w, 'live-winner').text()).toBe('You win!')
    expect(id(w, 'live-again').exists()).toBe(true)
    await id(w, 'live-again').trigger('click')
    expect(sent()).toEqual([{ type: 'again' }])
    await push(ended({ winners: [2, 3], top: [place(2, 'bob', 8, 1), place(3, 'eva', 8, 1)] }))
    expect(id(w, 'live-winner').text()).toBe('bob and eva share first place!')
    await push(ended({ winners: [2, 3, 4, 5], top: [place(2, 'bob', 8, 1), place(3, 'eva', 8, 1)], top_more: 2 }))
    expect(id(w, 'live-winner').text()).toBe('bob, eva, and 2 more share first place!')
    await push(ended({ winners: [], top: [] }))
    expect(id(w, 'live-winner').text()).toBe('Nobody scored this time')
    expect(id(w, 'live-top').exists()).toBe(false)
  })
})

describe('losing the connection', () => {
  it('a calm notice, the same screen, and the answer goes when it is back', async () => {
    const { w } = await inRoom(liveState())
    await push(asking())
    vi.useFakeTimers()
    FakeSocket.last.end(1006)
    await nextTick()
    expect(id(w, 'live-reconnecting').text()).toContain('Reconnecting')
    expect(id(w, 'live-reconnecting').attributes('role')).toBe('status')
    await type(w, '2')
    expect(id(w, 'live-message').text()).toContain('when the connection is back')
    vi.advanceTimersByTime(500)
    FakeSocket.last.push(asking(1, { ends_in_ms: 20_000 }))
    await nextTick()
    expect(sent()).toMatchObject([{ type: 'answer', answer: '2' }])
    expect(id(w, 'live-sub').exists()).toBe(true)
  })
  it.each([
    [4000, 'has closed'], [4001, 'another place'], [4003, 'taken you out'], [4004, 'doesn’t exist'], [4005, 'already started'],
    [4006, 'full'], [4007, 'Nobody else'], [4008, 'Too many messages'], [4010, 'log in again'],
  ])('close %i has its own text', async (code, text) => {
    const { w } = await inRoom()
    FakeSocket.last.end(code)
    await nextTick()
    expect(id(w, 'live-closed').text()).toContain(text)
    expect(id(w, 'live-lobby').exists()).toBe(false)
  })
  it('"Play here" takes the match back; "Log in" returns to the room', async () => {
    const a = await inRoom()
    FakeSocket.last.end(4001)
    await nextTick()
    await id(a.w, 'live-retry').trigger('click')
    expect(FakeSocket.all).toHaveLength(2)
    FakeSocket.last.end(4010)
    await nextTick()
    await id(a.w, 'live-closed').find('button').trigger('click')
    await flushPromises()
    expect(a.router.currentRoute.value.fullPath).toBe('/login?redirect=/live/ABC234')
  })
  it('keeps the screen awake only while playing', async () => {
    const release = vi.fn(async () => undefined)
    const request = vi.fn(async () => ({ released: false, release }))
    vi.stubGlobal('navigator', Object.assign(Object.create(navigator), { wakeLock: { request } }))
    await inRoom()
    expect(request).not.toHaveBeenCalled()
    await push(asking())
    expect(request).toHaveBeenCalledTimes(1)
    await push(asking(2))
    expect(request).toHaveBeenCalledTimes(1)
    await push(liveState({ phase: 'results', winners: [], top: [] }))
    expect(release).toHaveBeenCalledTimes(1)
  })
})

describe('five languages', () => {
  it.each(LOCALES)('%s: every screen has its texts', async (lang) => {
    const missing: string[] = []
    const { w } = await inRoom()
    applyLocale(lang)
    const states = [
      liveState({ locked: true, expires_in_ms: 60_000, topics: [{ skill_id: 8, new_to_me: true, new_to: 1 }] }),
      liveState({ phase: 'countdown', ends_in_ms: 3000 }),
      asking(1),
      revealing(1, { round_first: { id: 1, name: 'ana' }, me: { points: 5, correct: true } }),
      liveState({ phase: 'sudden_intro', ends_in_ms: 4000, sudden_death: true, top: [place(2, 'bob', 8, 1)] }),
      asking(6, { sudden_death: true, sudden_round: 1 }),
      liveState({ phase: 'results', winners: [2], top: [place(2, 'bob', 8, 1)], me: { score: 1, position: 2 } }),
      liveState({ phase: 'results', winners: [], top: [] }),
    ]
    for (const s of states) {
      await push(s)
      const text = w.find('.room').text()
      if (/\blive\.[a-z]|\{[a-z]+\}| \| /i.test(text)) missing.push(`${s.phase}: ${text}`)
    }
    expect(missing).toEqual([])
    applyLocale('en')
  })
})
