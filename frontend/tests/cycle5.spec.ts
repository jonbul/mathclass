import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import AppHeader from '@/components/AppHeader.vue'
import ProfileView from '@/views/ProfileView.vue'
import MathText from '@/components/MathText.vue'
import es from '@/i18n/locales/es'
import { localizePercent, parseMath, spokenMath } from '@/utils/math'
import { scrollTargetSkillId, shouldMoveFocus } from '@/utils/worlds'
import type { Locale } from '@/api/types'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const Dummy = defineComponent({ template: '<div class="dummy" />' })

function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: ['/', '/learn', '/leaderboard', '/badges', '/profile', '/claude', '/change-password', '/login'].map((p) => ({
      path: p,
      component: p === '/profile' ? ProfileView : Dummy,
    })).concat([{ path: '/practice/:id', name: 'practice', component: Dummy } as never, { path: '/lesson/:skillId', name: 'lesson', component: Dummy } as never]),
  })
}

async function mountWith(component: unknown, path: string, routes: Route[], u: Record<string, unknown> = {}) {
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

const stats = { xp: 120, level: 2, streak_days: 1, stars_total: 3, skills_completed: 1, sessions_played: 2, accuracy: 0.8 }
const badgesBody = {
  badges: [
    { key: 'first_session', icon: 'play', category: 'sessions', title: { en: 'First' }, description: { en: 'd' }, earned_at: '2026-12-01T00:00:00Z', progress: null },
    { key: 'streak_3', icon: 'flame', category: 'streak', title: { en: 'Streak' }, description: { en: 'd' }, earned_at: null, progress: { current: 1, target: 3 } },
  ],
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

describe('navigation (bottom tab bar on phones)', () => {
  it('lists Learn, Leaderboard, Badges and Profile with the earned-badges count', async () => {
    const { wrapper } = await mountWith(AppHeader, '/learn', [{ path: '/badges', body: badgesBody }])
    const links = wrapper.findAll('nav .nav-link')
    expect(links.map((l) => l.attributes('href'))).toEqual(['/learn', '/leaderboard', '/badges', '/profile'])
    // each item has an icon and a short label so 4–5 items fit in 390px
    for (const l of links) {
      expect(l.find('svg.nav-icon').exists()).toBe(true)
      expect(l.find('.nav-text').text().length).toBeLessThanOrEqual(12)
    }
    const count = wrapper.find('[data-nav="badges"] .nav-count')
    expect(count.find('[aria-hidden="true"]').text()).toBe('1')
    expect(count.find('.sr-only').text()).toBe('1 badge earned')
    expect(document.body.innerHTML).not.toContain('style=')
    wrapper.unmount()
  })

  it('adds the Claude item for admins (5 items) and hides the bar during practice', async () => {
    const { wrapper, router } = await mountWith(AppHeader, '/learn', [{ path: '/badges', body: badgesBody }], { is_admin: true })
    expect(wrapper.findAll('nav .nav-link')).toHaveLength(5)
    expect(wrapper.find('nav').classes()).not.toContain('in-practice')
    await router.push('/practice/7')
    await flushPromises()
    expect(wrapper.find('nav').classes()).toContain('in-practice')
    wrapper.unmount()
  })

  it.each<Locale>(['en', 'es', 'eu', 'ca', 'gl'])('tab labels stay short (%s)', async (loc) => {
    applyLocale(loc)
    const { wrapper } = await mountWith(AppHeader, '/learn', [{ path: '/badges', body: badgesBody }], { is_admin: true })
    for (const t of wrapper.findAll('.nav-text')) expect(t.text().length, t.text()).toBeLessThanOrEqual(12)
    wrapper.unmount()
  })

  it('no nav while logged out or forced to change the password', async () => {
    const { wrapper, auth } = await mountWith(AppHeader, '/learn', [], { must_change_password: true })
    expect(wrapper.find('nav').exists()).toBe(false)
    auth.setUser(null)
    await flushPromises()
    expect(wrapper.find('nav').exists()).toBe(false)
    wrapper.unmount()
  })
})

describe('Profile: badges summary and leaderboard privacy', () => {
  const routes = (patch: Route): Route[] => [
    { path: '/me/stats', body: stats },
    { path: '/badges', body: badgesBody },
    patch,
  ]

  it('shows the earned count with a link to /badges', async () => {
    const { wrapper } = await mountWith(ProfileView, '/profile', routes({ method: 'PATCH', path: '/me', body: {} }))
    expect(wrapper.find('.badges-count').text()).toBe('1 of 2 badges earned')
    expect(wrapper.find('.badges-card a').attributes('href')).toBe('/badges')
    expect(wrapper.findAll('.recent li')).toHaveLength(1)
    wrapper.unmount()
  })

  it('turns "Show me on leaderboards" off via PATCH /api/me', async () => {
    const { wrapper, calls, auth } = await mountWith(
      ProfileView,
      '/profile',
      routes({ method: 'PATCH', path: '/me', body: { user: user({ show_on_leaderboard: false }) } }),
      { show_on_leaderboard: true },
    )
    const sw = wrapper.find('input[role="switch"]')
    expect((sw.element as HTMLInputElement).checked).toBe(true)
    expect(wrapper.find('.switch-label').text()).toBe('Show me on leaderboards')
    await sw.setValue(false)
    await flushPromises()
    expect(calls.find((c) => c.method === 'PATCH')?.body).toEqual({ show_on_leaderboard: false })
    expect(auth.user?.show_on_leaderboard).toBe(false)
    expect(wrapper.find('.saved').text()).toBe('Saved')
    wrapper.unmount()
  })

  it('reverts the switch when saving fails', async () => {
    const { wrapper, auth } = await mountWith(
      ProfileView,
      '/profile',
      routes({ method: 'PATCH', path: '/me', status: 500, body: { error: 'internal' } }),
      { show_on_leaderboard: true },
    )
    const sw = wrapper.find('input[role="switch"]')
    await sw.setValue(false)
    await flushPromises()
    expect(auth.user?.show_on_leaderboard).toBe(true)
    expect((sw.element as HTMLInputElement).checked).toBe(true)
    expect(wrapper.find('.privacy [role="alert"]').exists()).toBe(true)
    wrapper.unmount()
  })

  it('treats a missing field (older API) as shown', async () => {
    const { wrapper } = await mountWith(ProfileView, '/profile', routes({ method: 'PATCH', path: '/me', body: {} }))
    expect((wrapper.find('input[role="switch"]').element as HTMLInputElement).checked).toBe(true)
    wrapper.unmount()
  })

  it.each<[Locale, string]>([
    ['es', 'Mostrarme en las clasificaciones'],
    ['eu', 'Erakutsi ni sailkapenetan'],
    ['ca', 'Mostra’m a les classificacions'],
    ['gl', 'Amosarme nas clasificacións'],
  ])('is translated (%s)', async (loc, label) => {
    applyLocale(loc)
    const { wrapper } = await mountWith(ProfileView, '/profile', routes({ method: 'PATCH', path: '/me', body: {} }))
    expect(wrapper.find('.switch-label').text()).toBe(label)
    wrapper.unmount()
  })
})

describe('percent in the locale typography (MathText)', () => {
  it.each<[Locale, string, string]>([
    ['en', '10% of 80 = ?', '10% of 80 = ?'],
    ['es', '10% of 80 = ?', '10 % of 80 = ?'],
    ['ca', '220 € + 25 % = ?', '220 € + 25 % = ?'],
    ['gl', '12.5%', '12,5 %'],
    ['eu', '10% of 80 = ?', '% 10 of 80 = ?'],
    ['eu', '12.5%', '% 12,5'],
  ])('%s: %s', (loc, input, out) => {
    const w = mount(MathText, { props: { text: input, locale: loc }, global: { plugins: [i18n] } })
    expect(w.text()).toBe(out)
    w.unmount()
  })
  it('follows the UI language in texts without a locale prop (prompts)', () => {
    applyLocale('eu')
    const w = mount(MathText, { props: { text: 'Zenbat da 80ren 10%?' }, global: { plugins: [i18n] } })
    expect(w.text()).toBe('Zenbat da 80ren % 10?')
    w.unmount()
  })
  it('leaves texts that already use the Basque order alone', () => {
    expect(localizePercent('80 zenbakiaren % 10', 'eu')).toBe('80 zenbakiaren % 10')
    expect(localizePercent('no percent here', 'es')).toBe('no percent here')
  })
})

describe('shaded bars (■/□) are labelled for screen readers', () => {
  it('parses a bar into shaded/total counts', () => {
    expect(parseMath('■■■□□□□□')).toEqual([{ type: 'bar', shaded: 3, total: 8, text: '■■■□□□□□' }])
  })
  it.each<[Locale, string, string]>([
    ['en', 'bar with 8 equal parts, 3 shaded', 'bar with 4 equal parts, 1 shaded'],
    ['es', 'barra de 8 partes iguales, 3 sombreadas', 'barra de 4 partes iguales, 1 sombreada'],
    ['eu', '8 zati berdineko barra, 3 itzalduta', '4 zati berdineko barra, 1 itzalduta'],
    ['ca', 'barra de 8 parts iguals, 3 ombrejades', 'barra de 4 parts iguals, 1 ombrejada'],
    ['gl', 'barra de 8 partes iguais, 3 sombreadas', 'barra de 4 partes iguais, 1 sombreada'],
  ])('%s', (loc, many, one) => {
    applyLocale(loc)
    const w = mount(MathText, { props: { text: '■■■□□□□□ = ?', locale: loc }, global: { plugins: [i18n] }, attachTo: document.body })
    const bar = w.find('.m-bar')
    expect(bar.attributes('role')).toBe('img')
    expect(bar.attributes('aria-label')).toBe(many)
    expect(bar.find('[aria-hidden="true"]').text()).toBe('■■■□□□□□')
    expect(document.body.innerHTML).not.toContain('style=')
    w.unmount()
    expect(spokenMath('■□□□', (k, p) => i18n.global.t(k, p))).toBe(one)
  })
})

describe('text fixes', () => {
  it('es username_taken says "ya está en uso"', () => {
    expect(es.errors.username_taken).toBe('Ese nombre de usuario ya está en uso.')
  })
})

describe('world map scroll target', () => {
  const sk = (id: number, unlocked: boolean, stars: number) => ({ id, unlocked, stars })
  it('nothing played yet → the first skill', () => {
    expect(scrollTargetSkillId([{ skills: [sk(1, true, 0), sk(2, false, 0)] }, { skills: [sk(3, false, 0)] }])).toBe(1)
  })
  it('first unlocked skill with 0 stars, skipping finished ones', () => {
    expect(scrollTargetSkillId([{ skills: [sk(1, true, 3), sk(2, true, 1), sk(3, true, 0), sk(4, false, 0)] }])).toBe(3)
  })
  it('world boundary: first skill of the next world', () => {
    expect(
      scrollTargetSkillId([{ skills: [sk(1, true, 2), sk(2, true, 3)] }, { skills: [sk(3, true, 0), sk(4, false, 0)] }]),
    ).toBe(3)
  })
  it('a replayed skill with 0 stars earlier in the map wins over later ones', () => {
    expect(scrollTargetSkillId([{ skills: [sk(1, true, 1), sk(2, true, 0)] }, { skills: [sk(3, true, 0)] }])).toBe(2)
  })
  it('all unlocked skills have stars → the last unlocked one', () => {
    expect(scrollTargetSkillId([{ skills: [sk(1, true, 3), sk(2, true, 2)] }, { skills: [sk(3, true, 1), sk(4, false, 0)] }])).toBe(3)
  })
  it('everything mastered → the very last skill', () => {
    expect(scrollTargetSkillId([{ skills: [sk(1, true, 3)] }, { skills: [sk(2, true, 3), sk(3, true, 3)] }])).toBe(3)
  })
  it('no worlds / no skills → null', () => {
    expect(scrollTargetSkillId([])).toBeNull()
    expect(scrollTargetSkillId([{ skills: [] }])).toBeNull()
  })
  it('does not steal focus on a fresh load (skip link stays first)', () => {
    const body = document.body
    const skip = document.createElement('a')
    skip.className = 'skip-link'
    const nav = document.createElement('a')
    expect(shouldMoveFocus(body, body)).toBe(false)
    expect(shouldMoveFocus(null, body)).toBe(false)
    expect(shouldMoveFocus(skip, body)).toBe(false)
    expect(shouldMoveFocus(nav, body)).toBe(true)
  })
})
