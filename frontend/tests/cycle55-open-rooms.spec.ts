/// Cycle 55: the list of open rooms, showing my name where names are hidden, five languages.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, type Component } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { LOCALES, type LiveOpenRoom } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useLiveStore } from '@/stores/live'
import LiveOpenRooms from '@/components/live/LiveOpenRooms.vue'
import LiveSettingsForm from '@/components/live/LiveSettingsForm.vue'
import LiveRoomView from '@/views/LiveRoomView.vue'
import { FakeSocket, L, liveState, stubSocket } from './live-fake'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const skill = (id: number, name: string, unlocked = true) => ({ id, key: `s${id}`, order: id, title: L(name), description: L(''), unlocked, stars: 0, best_score: 0 })
const world = (id: number, name: string, skills: object[]) => ({ id, key: `w${id}`, order: id, title: L(name), description: L(''), unlocked: true, skills })
const curriculum = { worlds: [world(1, 'Numbers', [skill(8, 'Counting'), skill(9, 'Pairs')]), world(2, 'Series', [skill(20, 'Sums', false)]), world(3, 'Empty', [skill(30, 'Other')])] }
const room = (code: string, skill_ids: number[], over: Partial<LiveOpenRoom> = {}): LiveOpenRoom => ({ code, skill_ids, questions: 10, pace: 'normal', players: 2, max_players: 30, ...over })
const id = (w: VueWrapper, name: string) => w.find(`[data-testid="${name}"]`)
let mounted: VueWrapper | null = null

async function show(path: string, component: object, server: Route[], props = {}) {
  const calls = routeFetch([...server, { path: '/curriculum', body: curriculum }, { path: '/live/mine', body: { code: null } }, { path: '/live/topics', body: { skill_ids: [8, 9, 20] } }])
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser(user({ username: 'ana' }) as never)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/live', name: 'live', component: defineComponent({ template: '<i/>' }) },
      { path: '/live/:code', name: 'live-room', component: defineComponent({ template: '<i/>' }) },
      { path: '/friends', name: 'friends', component: defineComponent({ template: '<i/>' }) },
      { path: '/login', name: 'login', component: defineComponent({ template: '<i/>' }) },
      { path: '/', name: 'home', component: defineComponent({ template: '<i/>' }) },
    ],
  })
  await router.push(path)
  const w = mount(component as Component, { props, global: { plugins: [pinia, router, i18n] }, attachTo: document.body }) as VueWrapper
  mounted = w
  await flushPromises()
  return { w, calls, router }
}
const list = (rooms: LiveOpenRoom[]) => show('/live', LiveOpenRooms, [{ path: '/live/open', body: { rooms } }])
const codes = (w: VueWrapper) => w.findAll('[data-room]').map((r) => r.attributes('data-room'))

beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  stubSocket()
  vi.stubGlobal('scrollTo', vi.fn())
  localStorage.clear()
})
afterEach(() => {
  mounted?.unmount()
  mounted = null
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

describe('the list of open rooms', () => {
  it('what I have unlocked first, with topics, questions, pace and players', async () => {
    const { w } = await list([room('NEW222', [8, 20]), room('AAA222', [8, 9], { players: 1 }), room('BBB222', [9])])
    expect(codes(w)).toEqual(['AAA222', 'BBB222', 'NEW222'])
    const text = w.find('[data-room="AAA222"]').text()
    for (const part of ['Counting · Pairs', '10 questions', '60 seconds', '1 of 30 player']) expect(text).toContain(part)
    expect(text).not.toContain('New to you')
    expect(w.find('[data-room="NEW222"]').text()).toContain('New to you')
    expect(w.find('[data-room="BBB222"] a').attributes('href')).toBe('/live/BBB222')
    expect(w.find('[data-room="AAA222"] a').attributes('aria-label')).toBe('See the room: Counting, Pairs')
  })
  it('one world only; the choice offers only worlds with a room', async () => {
    const { w } = await list([room('AAA222', [8]), room('BBB222', [20])])
    const select = id(w, 'live-rooms-world')
    expect(select.findAll('option').map((o) => o.text())).toEqual(['All the worlds', 'World 1 · Numbers', 'World 2 · Series'])
    await select.setValue(2)
    expect(codes(w)).toEqual(['BBB222'])
  })
  it('refreshes by itself and with the button, and keeps the list when that fails', async () => {
    vi.useFakeTimers()
    const rooms = [room('AAA222', [8])]
    const answer = { path: '/live/open', status: 200, body: { rooms } as object }
    const { w, calls } = await show('/live', LiveOpenRooms, [answer])
    const asked = () => calls.filter((c) => c.path === '/live/open').length
    expect(asked()).toBe(1)
    answer.status = 500
    answer.body = { error: 'internal', message: '' }
    await vi.advanceTimersByTimeAsync(15_000)
    expect(asked()).toBe(2)
    expect(codes(w)).toEqual(['AAA222'])
    answer.status = 200
    answer.body = { rooms: [] }
    await id(w, 'live-rooms-refresh').trigger('click')
    await flushPromises()
    expect(id(w, 'live-rooms-none').text()).toContain('no open rooms right now')
    w.unmount()
    mounted = null
    await vi.advanceTimersByTimeAsync(60_000)
    expect(asked()).toBe(3)
  })
})

describe('making a room open', () => {
  it('is off unless the host turns it on, and says what it means', async () => {
    const { w } = await show('/live', LiveSettingsForm, [], { submitLabel: 'Go' })
    const box = w.find<HTMLInputElement>('[data-testid="live-open-new"]')
    expect(box.element.checked).toBe(false)
    expect(document.getElementById(box.attributes('aria-describedby')!)?.textContent).toContain('people you don’t know')
    await w.find('[data-skill="8"]').trigger('change')
    await w.find('form').trigger('submit')
    expect(w.emitted('submit')![0][0]).toMatchObject({ guests: true, open: false })
    await id(w, 'live-accounts').setValue()
    expect(w.text()).toContain('Everybody sees the others’ names')
    await box.setValue(true)
    expect(w.text()).not.toContain('Everybody sees the others’ names')
    await w.find('form').trigger('submit')
    expect(w.emitted('submit')![1][0]).toMatchObject({ guests: false, open: true })
  })
})

const openRoom = (over: Parameters<typeof liveState>[0] = {}) =>
  liveState({
    settings: { skill_ids: [8], questions: 5, pace: 'quick', host_plays: true, guests: false, open: true, names_hidden: true },
    players: [
      { id: 1, name: 'P1', avatar: null, host: true, connected: true, plays: true },
      { id: 2, name: 'P2', avatar: null, host: false, connected: true, plays: true },
    ],
    ...over,
    me: { id: 1, name: 'P1', host: true, guest: false, shows_name: false, ...over.me },
  })
async function inRoom(first = openRoom()) {
  const r = await show('/live/ABC234', LiveRoomView, [{ path: '/live/mine', body: { code: 'ABC234' } }, { path: '/live/ABC234', body: { ...room('ABC234', [8]), host: { name: 'P1', avatar: null }, phase: 'lobby', can_join: true, reason: null, names_hidden: true, guests: false } }], { code: 'ABC234' })
  FakeSocket.last.push(first)
  await flushPromises()
  return r
}
const push = async (m: object) => {
  FakeSocket.last.push(m)
  await flushPromises()
}

describe('in the waiting room', () => {
  it('the host takes it off the list and puts it back; everybody knows it is listed', async () => {
    const { w } = await inRoom()
    expect(id(w, 'live-listed').text()).toContain('list of open rooms')
    await id(w, 'live-open').trigger('change')
    expect(FakeSocket.last.sent.at(-1)).toEqual({ type: 'open', open: false })
    await push(openRoom({ settings: { ...openRoom().settings, open: false } }))
    expect(id(w, 'live-listed').exists()).toBe(false)
    await id(w, 'live-open').trigger('change')
    expect(FakeSocket.last.sent.at(-1)).toEqual({ type: 'open', open: true })
    await push(openRoom({ locked: true }))
    expect(id(w, 'live-listed').exists()).toBe(false)
    // a room with names is never listed
    await push(liveState())
    expect(id(w, 'live-open').exists()).toBe(false)
    expect(id(w, 'live-show-name').exists()).toBe(false)
  })
  it('I show my name, and the others see it with my picture', async () => {
    const { w } = await inRoom()
    expect(id(w, 'live-you-are').text()).toBe('You are P1')
    expect(id(w, 'live-who').text()).toContain('will see “ana”')
    expect(w.findAll('[data-testid="live-players"] [data-testid="live-plain-face"]')).toHaveLength(2)
    await id(w, 'live-show-name').trigger('change')
    expect(FakeSocket.last.sent.at(-1)).toEqual({ type: 'show_name', show: true })
    const avatar = { face: 'a' } as never
    const players = openRoom().players!.map((p) => (p.id === 1 ? { ...p, name: 'ana', avatar } : p))
    await push(openRoom({ players, me: { name: 'ana', shows_name: true } }))
    expect(id(w, 'live-you-are').text()).toBe('You are ana')
    expect(w.findAll('[data-testid="live-players"] [data-testid="live-plain-face"]')).toHaveLength(1)
    expect(useLiveStore().seenAs).toBe('ana')
  })
  it('a guest has no name to show', async () => {
    const { w } = await inRoom(openRoom({ me: { id: 2, name: 'P2', host: false, guest: true } }))
    expect(id(w, 'live-show-name').exists()).toBe(false)
    expect(id(w, 'live-open').exists()).toBe(false)
  })
})

describe('five languages', () => {
  it.each(LOCALES)('%s: the list and the switches have their texts', async (locale) => {
    applyLocale(locale)
    const { w } = await list([room('AAA222', [8])])
    expect(w.text()).not.toMatch(/live\.|\{\w+\}/)
    w.unmount()
    const r = await inRoom()
    expect(r.w.text()).not.toMatch(/live\.[a-z]|\{\w+\}/)
    expect(id(r.w, 'live-who').text()).toContain('ana')
  })
})
