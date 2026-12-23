/**
 * Cycle 41 QA fixes: logout with unsent offline sessions, the Learn cards after reconnecting, the
 * sticky "You're offline" pill, and a lesson that is not saved for offline.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia, type Pinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, h, type Component } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { announcement, clearAnnouncement } from '@/composables/useAnnouncer'
import { keyFor, memoryKv, setOfflineKv } from '@/offline/db'
import { _resetConnectivity, browserOnline, installConnectivity } from '@/offline/connectivity'
import { storePack, type QueuedResult } from '@/offline/queue'
import { useOfflineStore } from '@/stores/offline'
import { useAuthStore } from '@/stores/auth'
import { useLessonsStore } from '@/stores/lessons'
import AppHeader from '@/components/AppHeader.vue'
import DailyCard from '@/components/DailyCard.vue'
import MistakesCard from '@/components/MistakesCard.vue'
import AssignedStrip from '@/components/AssignedStrip.vue'
import OfflineBanner from '@/components/OfflineBanner.vue'
import OfflinePill from '@/components/OfflinePill.vue'
import LearnView from '@/views/LearnView.vue'
import LessonView from '@/views/LessonView.vue'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const Dummy = defineComponent({ template: '<div />' })
let wrapper: VueWrapper | null = null
let pinia: Pinia

async function mountIt(comp: Component, props: Record<string, unknown> = {}) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'home', component: Dummy },
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/practice/:skillId', name: 'practice', component: Dummy },
      { path: '/daily', name: 'daily', component: Dummy },
      { path: '/practice/:skillId/offline', name: 'offline-practice', component: Dummy },
      { path: '/w/:worldKey', name: 'learn-world', component: Dummy },
      { path: '/exam/:worldKey', name: 'exam', component: Dummy },
      { path: '/mistakes', name: 'mistakes', component: Dummy },
      { path: '/:p(.*)*', component: Dummy },
    ],
  })
  router.push('/learn')
  await router.isReady()
  wrapper = mount(comp, { props, global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return wrapper
}

const DAY = 24 * 60 * 60 * 1000
const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const q = { id: 'q0', index: 0, kind: 'numeric', prompt: L('p'), expression: '1 + 1 = ?', choices: null, input: 'integer' }
const pack = () =>
  storePack(
    {
      pack_id: 'p1',
      issued_at: new Date().toISOString(),
      expires_at: new Date(Date.now() + 7 * DAY).toISOString(),
      min_ms_per_answer: 1000,
      sessions: [{ offline_session_id: 's9', skill_id: 8, total: 1, signature: 'x', questions: [q] }],
    } as never,
    1,
    Date.now(),
    () => ({ title: L('Fractions'), world_key: null }),
  )
const queued = (id: string): QueuedResult => ({
  offline_session_id: id,
  signature: 'x',
  pack_id: 'p1',
  skill_id: 8,
  sync_until: new Date(Date.now() + DAY).toISOString(),
  started_at: new Date().toISOString(),
  finished_at: new Date().toISOString(),
  answers: [{ question_id: 'q0', answer: '2' }],
  questions: [q] as never,
  attempts: 0,
  next_at: 0,
})

async function signIn(queue: QueuedResult[] = []) {
  const kv = memoryKv()
  setOfflineKv(kv)
  await kv.set(keyFor.pack(1), pack())
  await kv.set(keyFor.queue(1), queue)
  useAuthStore(pinia).setUser(user() as never)
  await useOfflineStore(pinia).start(user() as never)
  return kv
}

/** The browser drops / regains the connection (the app's own listeners). */
function network(online: boolean) {
  window.dispatchEvent(new Event(online ? 'online' : 'offline'))
  return flushPromises()
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
  vi.stubGlobal('scrollTo', vi.fn())
  _resetConnectivity()
  clearAnnouncement()
  setOfflineKv(memoryKv())
  pinia = createPinia()
  setActivePinia(pinia)
  installConnectivity()
})
afterEach(async () => {
  wrapper?.unmount()
  wrapper = null
  await useOfflineStore(pinia).forget()
  _resetConnectivity()
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
  await flushPromises()
})

describe('logout with offline sessions not sent yet', () => {
  const dialog = () => document.querySelector<HTMLDialogElement>('header dialog')!
  const button = (label: string) => [...dialog().querySelectorAll('button')].find((b) => b.textContent!.trim() === label)!
  const logoutRoutes: Route[] = [{ method: 'POST', path: '/auth/logout', status: 204 }]

  it('offline: asks first, says how many, "Stay logged in" has the focus and keeps everything', async () => {
    const kv = await signIn([queued('s1'), queued('s2')])
    const calls = routeFetch(logoutRoutes)
    const w = await mountIt(AppHeader)
    browserOnline.value = false
    await w.find('[data-testid="logout"]').trigger('click')
    await flushPromises()
    expect(dialog().open).toBe(true)
    expect(dialog().textContent).toContain('2 offline sessions haven’t been sent')
    expect(document.activeElement).toBe(button('Stay logged in'))
    dialog().dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await flushPromises()
    expect(dialog().open).toBe(false)
    expect(useAuthStore(pinia).user).not.toBeNull()
    expect(await kv.get(keyFor.queue(1))).toHaveLength(2)
    expect(calls.filter((c) => c.method === 'POST')).toHaveLength(0)
  })

  it('a server error keeps them waiting: asks; "Log out anyway" wipes the device', async () => {
    const kv = await signIn([queued('s1')])
    const calls = routeFetch([{ method: 'POST', path: '/offline/sync', status: 500 }, ...logoutRoutes])
    const w = await mountIt(AppHeader)
    await w.find('[data-testid="logout"]').trigger('click')
    await flushPromises()
    expect(dialog().textContent).toContain('1 offline session hasn’t been sent')
    button('Log out anyway').click()
    await flushPromises()
    expect(useAuthStore(pinia).user).toBeNull()
    expect(await kv.keys()).toEqual([])
    expect(calls.map((c) => c.path)).toContain('/auth/logout')
  })

  it('nothing waiting, or everything sent now: logs out with no dialog', async () => {
    for (const queue of [[], [queued('s1')]]) {
      await signIn(queue)
      routeFetch([
        { method: 'POST', path: '/offline/sync', body: { results: [{ offline_session_id: 's1', status: 'credited' }] } },
        { path: '/auth/me', body: { user: user() } },
        ...logoutRoutes,
      ])
      const w = await mountIt(AppHeader)
      await w.find('[data-testid="logout"]').trigger('click')
      await flushPromises()
      expect(dialog()?.open ?? false).toBe(false)
      expect(useAuthStore(pinia).user).toBeNull()
      w.unmount()
      wrapper = null
    }
  })
})

describe('Learn cards loaded with no connection', () => {
  it.each([
    ['daily', DailyCard, '/daily-challenge'],
    ['mistakes', MistakesCard, '/mistakes'],
    ['assigned', AssignedStrip, '/classes/assignments'],
  ])('%s: loads again on reconnect', async (_name, card, path) => {
    useAuthStore(pinia).setUser(user() as never)
    const fetch = vi.fn(async () => Promise.reject(new TypeError('Failed to fetch')))
    vi.stubGlobal('fetch', fetch)
    await network(false)
    await mountIt(card as Component)
    const calls = routeFetch([])
    await network(true)
    expect(calls.filter((c) => c.path.startsWith(path as string))).toHaveLength(1)
  })
  it('the daily card stops saying it could not load', async () => {
    useAuthStore(pinia).setUser(user() as never)
    vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('Failed to fetch'))))
    await network(false)
    const w = await mountIt(DailyCard)
    expect(w.find('[data-testid="daily-card"]').attributes('data-state')).toBe('error')
    routeFetch([{ path: /daily/, body: { state: 'new', streak: { current: 4, best: 4 } } }])
    await network(true)
    expect(w.find('[data-testid="daily-card"]').attributes('data-state')).toBe('new')
  })
})

describe('the "You’re offline" sign on Learn', () => {
  const Page = defineComponent({ render: () => h('div', [h(OfflinePill), h(OfflineBanner)]) })

  it('appears when the connection drops, announced once, without scrolling; tapping goes to the banner; gone on reconnect', async () => {
    await signIn()
    routeFetch([])
    const scroll = vi.mocked(window.scrollTo)
    const w = await mountIt(Page)
    const pill = () => w.find('[data-testid="offline-sticky-pill"]')
    expect(pill().exists()).toBe(false)
    await network(false)
    expect(pill().text()).toBe('You’re offline')
    expect(announcement.value).toBe('You’re offline')
    expect(scroll).not.toHaveBeenCalled()
    await pill().trigger('click')
    expect(scroll).toHaveBeenCalledTimes(1)
    expect(document.activeElement?.id).toBe('offline-banner')
    // re-mounted (another Learn view) during the same time offline: not said again
    w.unmount()
    clearAnnouncement()
    await mountIt(Page)
    await flushPromises()
    expect(announcement.value).toBe('')
    await network(true)
    expect(wrapper!.find('[data-testid="offline-sticky-pill"]').exists()).toBe(false)
  })

  it('is part of the Learn page', async () => {
    await signIn()
    vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('Failed to fetch'))))
    await network(false)
    const w = await mountIt(LearnView)
    expect(w.find('[data-testid="offline-sticky-pill"]').exists()).toBe(true)
  })
})

describe('a lesson that is not saved, opened offline', () => {
  beforeEach(() => vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('Failed to fetch')))))

  it('explains why, offers the map and no "Practise now", and does not count the lesson as seen', async () => {
    await signIn()
    await network(false)
    const w = await mountIt(LessonView, { skillId: 5 })
    expect(w.text()).toContain('This skill isn’t saved for offline.')
    expect(w.text()).not.toContain('Practise now')
    expect(w.find('a[href="/learn"]').exists()).toBe(true)
    expect(useLessonsStore(pinia).wasSeen(5)).toBe(false)
    // back online: the lesson loads by itself
    routeFetch([{ path: '/skills/5/lesson', body: { lesson: { skill_id: 5, title: L('Angles') } } }])
    await network(true)
    expect(w.text()).not.toContain('saved for offline')
    expect(w.text()).toContain('Angles')
  })

  it('a skill with saved sessions keeps "Practise now"', async () => {
    await signIn()
    await network(false)
    const w = await mountIt(LessonView, { skillId: 8 })
    expect(w.text()).not.toContain('isn’t saved')
    expect(w.text()).toContain('Practise now')
  })
})
