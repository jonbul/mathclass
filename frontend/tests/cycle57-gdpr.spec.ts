import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { i18n } from '@/i18n'
import { guardDecision } from '@/router'
import { useAuthStore } from '@/stores/auth'
import { api } from '@/api/client'
import type { User } from '@/api/types'
import AgeView from '@/views/AgeView.vue'
import PrivacyView from '@/views/PrivacyView.vue'
import RegisterView from '@/views/RegisterView.vue'

const user = { id: 1, username: 'ana', email: 'a@b.co', locale: 'en', needs_age: true, show_on_leaderboard: true } as User
const page = { template: '<div />' }

async function open(view: object, path: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', name: 'learn', component: page },
      { path: '/login', name: 'login', component: page },
      { path: '/:p(.*)*', component: page },
    ],
  })
  await router.push(path)
  const w = mount(view, { global: { plugins: [i18n, router] }, attachTo: document.body })
  return { w, router }
}

beforeEach(() => {
  setActivePinia(createPinia())
  i18n.global.locale.value = 'en'
})
afterEach(() => {
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

describe('guard: the age question', () => {
  const state = { loggedIn: true, admin: false, mustChange: false, needsAge: true }
  const to = (name: string, meta = {}) => ({ name, meta, fullPath: `/${name}?x=1` })

  it('comes before anything else, and goes back to the page asked for', () => {
    expect(guardDecision(to('learn', { auth: true }), state)).toEqual({ name: 'age', query: { redirect: '/learn?x=1' } })
    expect(guardDecision(to('live-room'), state)).toEqual({ name: 'age', query: { redirect: '/live-room?x=1' } })
    expect(guardDecision(to('login', { guest: true }), state)).toEqual({ name: 'age', query: undefined })
  })
  it('leaves one’s own data and the privacy note open', () => {
    for (const n of ['age', 'privacy', 'profile', 'goodbye']) expect(guardDecision(to(n), state)).toBe(true)
  })
  it('waits for the password change, and asks nobody else', () => {
    expect(guardDecision(to('learn'), { ...state, mustChange: true })).toEqual({ name: 'change-password' })
    expect(guardDecision(to('learn'), { ...state, needsAge: false })).toBe(true)
    expect(guardDecision(to('home'), { ...state, loggedIn: false, needsAge: false })).toBe(true)
  })
})

describe('/age', () => {
  it('needs an answer, and a parent under 14; off the leaderboards unless chosen', async () => {
    const auth = useAuthStore()
    auth.setUser(user)
    const save = vi.spyOn(api, 'updateMe').mockResolvedValue({ ...user, needs_age: false })
    const { w, router } = await open(AgeView, '/age?redirect=/duels')
    await w.find('form').trigger('submit')
    expect(w.find('[role=alert]').text()).toContain('Choose one')
    await w.find('[data-testid=age-under14]').setValue()
    await w.find('form').trigger('submit')
    expect(w.find('[role=alert]').text()).toContain('has to give permission')
    expect(save).not.toHaveBeenCalled()
    await w.find('[data-testid=age-parent]').setValue(true)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(save).toHaveBeenCalledWith({ age: { group: 'under14', parent_consent: true }, show_on_leaderboard: false })
    expect(auth.needsAge).toBe(false)
    expect(router.currentRoute.value.path).toBe('/duels')
  })
})

describe('sign-up', () => {
  async function fill(w: Awaited<ReturnType<typeof open>>['w']) {
    await w.find('#email').setValue('a@b.co')
    await w.find('#username').setValue('ana')
    for (const p of w.findAll('input[autocomplete="new-password"]')) await p.setValue('secret123')
  }
  it('sends nothing without the age, or under 14 without a parent', async () => {
    const reg = vi.spyOn(api, 'register').mockResolvedValue({ ...user, needs_age: false })
    const { w } = await open(RegisterView, '/register')
    await fill(w)
    await w.find('form').trigger('submit')
    await w.find('[data-testid=age-under14]').setValue()
    expect(w.find('label[for=email]').text()).toContain('parent')
    await w.find('form').trigger('submit')
    expect(reg).not.toHaveBeenCalled()
    await w.find('[data-testid=age-parent]').setValue(true)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(reg).toHaveBeenCalledWith(expect.objectContaining({ age: { group: 'under14', parent_consent: true } }))
  })
  it('a ticked box does not count once they say 14 or older', async () => {
    const reg = vi.spyOn(api, 'register').mockResolvedValue({ ...user, needs_age: false })
    const { w } = await open(RegisterView, '/register')
    await fill(w)
    await w.find('[data-testid=age-under14]').setValue()
    await w.find('[data-testid=age-parent]').setValue(true)
    await w.find('[data-testid=age-14plus]').setValue()
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(reg).toHaveBeenCalledWith(expect.objectContaining({ age: { group: '14plus', parent_consent: false } }))
  })
})

describe('privacy note', () => {
  it.each(['en', 'es', 'eu', 'ca', 'gl'] as const)('says who, why, how long and the rights (%s)', async (l) => {
    i18n.global.locale.value = l
    const { w } = await open(PrivacyView, '/privacy')
    expect(w.find('[data-testid=privacy-who]').text()).toContain('Jon Ander Echeverría')
    expect(w.find('[data-testid=privacy-who] a').attributes('href')).toMatch(/^mailto:.+@.+/)
    expect(w.find('[data-testid=privacy-why]').findAll('li')).toHaveLength(3)
    expect(w.find('[data-testid=privacy-keep]').text()).toMatch(/2[^0-9]+30[^0-9]+15/s)
    expect(w.find('[data-testid=privacy-rights] a').attributes('href')).toBe('https://www.aepd.es')
    expect(w.text()).not.toMatch(/gdpr\.|privacy\.[a-z]/)
  })
})
