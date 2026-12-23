import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, type Component } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { useOfflineStore } from '@/stores/offline'
import { ANDROID_APK_URL, isOldApp } from '@/utils/native'
import ClaudeResetPassword from '@/components/claude/ClaudeResetPassword.vue'
import ChangePasswordView from '@/views/ChangePasswordView.vue'
import MoveAppNotice from '@/components/MoveAppNotice.vue'
import { routeFetch, user, type Route } from './helpers'

/** Cycle 47: an administrator resets a password; the old Android app asks to move to the new one. */
const Dummy = defineComponent({ template: '<div />' })
let wrapper: VueWrapper | undefined

async function mountIt(comp: Component, routes: Route[] = [], opts: { path?: string; props?: Record<string, unknown>; me?: Record<string, unknown> } = {}) {
  const calls = routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  const names = { '/': 'home', '/login': 'login', '/learn': 'learn', '/profile': 'profile', '/practice': 'practice', '/exam': 'exam', '/daily': 'daily' }
  const router = createRouter({
    history: createMemoryHistory(),
    routes: Object.entries(names).map(([path, name]) => ({ path, name, component: Dummy })),
  })
  router.push(opts.path ?? '/')
  await router.isReady()
  useAuthStore().setUser(user(opts.me ?? {}) as never)
  wrapper = mount(comp, { props: opts.props, global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { w: wrapper, calls, router }
}

beforeEach(() => applyLocale('en'))
afterEach(() => {
  wrapper?.unmount()
  vi.unstubAllGlobals()
  Reflect.deleteProperty(navigator, 'clipboard')
  document.body.innerHTML = ''
})

describe('/claude → Users: reset a password', () => {
  const PASSWORD = 'abcde-fghjk-23456'
  const ROUTES: Route[] = [
    { method: 'POST', path: '/admin/users/find', body: { username: 'Bob' } },
    { method: 'POST', path: '/admin/users/reset-password', body: { username: 'Bob', temporary_password: PASSWORD, expires_at: '2026-12-26T10:00:00Z' } },
  ]
  async function ask(routes: Route[], login = ' bob@example.com ') {
    const r = await mountIt(ClaudeResetPassword, routes, { props: { active: true }, me: { is_admin: true } })
    await r.w.find('[data-testid="reset-login"]').setValue(login)
    await r.w.find('form').trigger('submit')
    await flushPromises()
    return r
  }

  it('confirms with the username only, then shows the password once, with a copy button', async () => {
    const writeText = vi.fn(async () => undefined)
    Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true })
    const { w, calls } = await ask(ROUTES)
    expect(calls).toEqual([{ method: 'POST', path: '/admin/users/find', body: { login: 'bob@example.com' } }])
    expect(w.find('dialog').text()).toContain("Reset Bob's password?")
    expect(w.find('dialog').text()).not.toContain('example.com')
    expect(w.find('[data-testid="reset-result"]').exists()).toBe(false)

    await w.find('[data-testid="dialog-confirm"]').trigger('click')
    await flushPromises()
    expect(calls[1]).toEqual({ method: 'POST', path: '/admin/users/reset-password', body: { login: 'Bob' } })
    expect(w.find('[data-testid="temporary-password"]').text()).toBe(PASSWORD)
    expect(w.find('[data-testid="reset-result"]').text()).toContain('72 hours')
    expect(document.activeElement).toBe(w.find('[data-testid="reset-result"]').element)
    await w.find('[data-testid="reset-copy"]').trigger('click')
    await flushPromises()
    expect(writeText).toHaveBeenCalledWith(PASSWORD)
    expect(w.text()).toContain('Password copied')

    // Leaving the tab forgets it.
    await w.setProps({ active: false })
    await w.setProps({ active: true })
    expect(w.html()).not.toContain(PASSWORD)
  })

  it('cancel resets nothing', async () => {
    const { w, calls } = await ask(ROUTES)
    await w.find('dialog .btn-ghost').trigger('click')
    await flushPromises()
    expect(calls).toHaveLength(1)
    expect(w.find('[data-testid="reset-result"]').exists()).toBe(false)
  })

  it('says so for an unknown user, an administrator and too many tries', async () => {
    for (const [status, error, text] of [
      [404, 'not_found', 'There is no user with that email or username.'],
      [403, 'admin_cannot_reset', "Administrators' passwords can't be reset here."],
      [429, 'rate_limited', i18n.global.t('errors.rate_limited')],
    ] as const) {
      const { w } = await ask([{ method: 'POST', path: '/admin/users/find', status, body: { error } }])
      expect(w.text()).toContain(text)
      w.unmount()
    }
  })
})

describe('forced password change', () => {
  it('explains the temporary password only when the change is forced', async () => {
    const hint = i18n.global.t('auth.changeTempHint')
    expect((await mountIt(ChangePasswordView, [], { me: { must_change_password: true } })).w.text()).toContain(hint)
    wrapper?.unmount()
    expect((await mountIt(ChangePasswordView)).w.text()).not.toContain(hint)
  })
})

describe('the old Android app asks to move', () => {
  const win = (hostname: string, userAgent: string) => ({ location: { hostname }, navigator: { userAgent } }) as unknown as Window
  const APP = 'Mozilla/5.0 (Linux; Android 14) MathClassApp'
  it('only the app at the old address is the old app', () => {
    expect(isOldApp(win('jonbul.ddns.net', APP))).toBe(true)
    expect(isOldApp(win('mathclass.jaes.app', APP))).toBe(false)
    expect(isOldApp(win('jonbul.ddns.net', 'Mozilla/5.0 (Linux; Android 14)'))).toBe(false)
    expect(isOldApp(undefined)).toBe(false)
  })

  function inOldApp() {
    vi.stubGlobal('window', new Proxy(window, { get: (o, k) => (k === 'location' ? { hostname: 'jonbul.ddns.net' } : k === 'navigator' ? { userAgent: APP } : Reflect.get(o, k)) }))
  }
  it('never shows on the website', async () => {
    expect((await mountIt(MoveAppNotice)).w.find('section').exists()).toBe(false)
  })

  it('shows on the main pages, never where questions are; unsent play first; closes', async () => {
    inOldApp()
    const { w, router } = await mountIt(MoveAppNotice)
    const notice = () => w.find('[data-testid="move-app-notice"]')
    for (const [path, shown] of [['/', true], ['/login', true], ['/learn', true], ['/practice', false], ['/exam', false], ['/daily', false], ['/profile', true]] as const) {
      await router.push(path)
      expect(notice().exists(), path).toBe(shown)
    }
    expect(w.find('[data-testid="move-app-download"]').attributes('href')).toBe(ANDROID_APK_URL)
    expect(w.findAll('li')).toHaveLength(4)
    expect(w.find('[data-testid="move-app-pending"]').exists()).toBe(false)
    useOfflineStore().queue = [{}, {}] as never
    await flushPromises()
    expect(w.findAll('p')[0].text()).toContain('2 sessions you played offline')
    await w.find('[data-testid="move-app-close"]').trigger('click')
    expect(notice().exists()).toBe(false)
    await router.push('/learn')
    expect(notice().exists()).toBe(false)
    // Closing is not stored: the next visit shows it again.
    expect(JSON.stringify({ ...localStorage })).not.toContain('move')
  })
})
