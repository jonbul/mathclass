import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { useBadgesStore } from '@/stores/badges'
import BadgeIcon from '@/components/BadgeIcon.vue'
import NewBadgesDialog from '@/components/NewBadgesDialog.vue'
import BadgesView from '@/views/BadgesView.vue'
import PracticeView from '@/views/PracticeView.vue'
import { badgeArt, badgeNumber, badgeRatio } from '@/utils/badges'
import type { Badge, Locale } from '@/api/types'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const L = (s: string) => ({ en: s, es: `${s} es`, eu: `${s} eu`, ca: `${s} ca`, gl: `${s} gl` })

export function badge(over: Partial<Badge> = {}): Badge {
  return {
    key: 'streak_7',
    icon: 'flame',
    category: 'streak',
    title: L('Week streak'),
    description: L('Play 7 days in a row'),
    earned_at: null,
    progress: { current: 4, target: 7 },
    ...over,
  }
}

const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })

async function mountAt(path: string, routes: Route[]) {
  routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/badges', name: 'badges', component: BadgesView },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: { template: '<div class="lesson-stub" />' } },
      {
        path: '/practice/:skillId(\\d+)',
        name: 'practice',
        component: PracticeView,
        props: (r) => ({ skillId: Number(r.params.skillId) }),
      },
    ],
  })
  router.push(path)
  await router.isReady()
  useAuthStore().setUser(user() as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, router }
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
  document.body.innerHTML = ''
})

describe('badge artwork helpers', () => {
  it('maps every API icon key to its own artwork', () => {
    for (const icon of ['play', 'target', 'sessions', 'flame', 'star', 'globe', 'crown', 'level'])
      expect(badgeArt(icon)).toBe(icon)
  })
  it('tolerates unknown icons: category, then a plain medal', () => {
    expect(badgeArt('rocket', 'worlds')).toBe('globe')
    expect(badgeArt('rocket', 'streak')).toBe('flame')
    expect(badgeArt('rocket', 'brand_new')).toBe('medal')
    expect(badgeArt(undefined)).toBe('medal')
  })
  it('takes the ribbon number from the badge key', () => {
    expect(badgeNumber('sessions_200')).toBe('200')
    expect(badgeNumber('world_complete_3')).toBe('3')
    expect(badgeNumber('first_session')).toBe('')
    expect(badgeNumber('perfect_session')).toBe('')
  })
  it('computes a clamped progress ratio', () => {
    expect(badgeRatio({ progress: { current: 4, target: 7 } })).toBeCloseTo(4 / 7)
    expect(badgeRatio({ progress: { current: 9, target: 7 } })).toBe(1)
    expect(badgeRatio({ progress: { current: 1, target: 0 } })).toBeNull()
    expect(badgeRatio({ progress: null })).toBeNull()
  })
})

describe('BadgeIcon', () => {
  it('draws an SVG medallion, greyed out when locked, without inline styles', () => {
    const w = mount(BadgeIcon, { props: { icon: 'flame', badgeKey: 'streak_7', earned: false }, attachTo: document.body })
    const svg = w.find('svg')
    expect(svg.classes()).toContain('art-flame')
    expect(svg.classes()).toContain('locked')
    expect(svg.attributes('aria-hidden')).toBe('true')
    expect(w.find('.ribbon text').text()).toBe('7')
    expect(document.body.innerHTML).not.toContain('style=')
    expect(document.body.innerHTML).not.toMatch(/href=|<image|url\(/)
    w.unmount()
  })
  it('earned badges are in colour and have no ribbon without a number', () => {
    const w = mount(BadgeIcon, { props: { icon: 'play', badgeKey: 'first_session', earned: true } })
    expect(w.find('svg').classes()).not.toContain('locked')
    expect(w.find('.ribbon').exists()).toBe(false)
  })
})

describe('badges store', () => {
  it('counts earned badges and applies newly awarded ones', async () => {
    setActivePinia(createPinia())
    routeFetch([{ path: '/badges', body: { badges: [badge(), badge({ key: 'stars_10', icon: 'star', earned_at: '2026-12-01T10:00:00Z', progress: null })] } }])
    const s = useBadgesStore()
    await s.load()
    expect(s.total).toBe(2)
    expect(s.earnedCount).toBe(1)
    s.award([badge({ earned_at: '2026-12-06T10:00:00Z', progress: null })])
    expect(s.earnedCount).toBe(2)
    expect(s.total).toBe(2)
  })
})

describe('BadgesView', () => {
  const list = [
    badge({ key: 'first_session', icon: 'play', category: 'sessions', title: L('First steps'), earned_at: '2026-12-01T10:00:00Z', progress: null }),
    badge(),
  ]

  it('shows earned badges with their date and locked ones with a progress bar', async () => {
    const { wrapper } = await mountAt('/badges', [{ path: '/badges', body: { badges: list } }])
    const cards = wrapper.findAll('li.badge')
    expect(cards).toHaveLength(2)
    expect(cards[0].classes()).toContain('earned')
    expect(cards[0].find('.b-date').text()).toContain('Earned on')
    expect(cards[0].find('progress').exists()).toBe(false)
    expect(cards[1].classes()).toContain('locked')
    expect(cards[1].find('svg').classes()).toContain('locked')
    const bar = cards[1].find('progress')
    expect(bar.attributes('value')).toBe('4')
    expect(bar.attributes('max')).toBe('7')
    expect(bar.attributes('aria-label')).toBe('Week streak: 4 of 7')
    expect(cards[1].find('.b-prog-text').text()).toBe('4 / 7')
    expect(wrapper.find('.count').text()).toContain('1 of 2 badges earned')
    expect(document.body.innerHTML).not.toContain('style=')
    wrapper.unmount()
  })

  it.each<[Locale, string]>([
    ['es', '1 de 2 insignias conseguidas'],
    ['eu', '2 dominatik 1 lortuta'],
    ['ca', '1 de 2 insígnies aconseguides'],
    ['gl', '1 de 2 insignias conseguidas'],
  ])('is translated (%s)', async (loc, count) => {
    applyLocale(loc)
    const { wrapper } = await mountAt('/badges', [{ path: '/badges', body: { badges: list } }])
    expect(wrapper.find('.count').text()).toContain(count)
    expect(wrapper.find('.b-title').text()).toBe(`First steps ${loc}`)
    wrapper.unmount()
  })

  it('shows an error with retry when loading fails', async () => {
    const { wrapper } = await mountAt('/badges', [{ path: '/badges', status: 500, body: { error: 'internal', message: 'x' } }])
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    wrapper.unmount()
  })
})

describe('NewBadgesDialog', () => {
  it('opens as a labelled modal, focuses the button and closes', async () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/:p(.*)*', component: Dummy }] })
    const w = mount(NewBadgesDialog, {
      props: { badges: [badge({ earned_at: '2026-12-06T10:00:00Z', progress: null })], open: true },
      global: { plugins: [pinia, router, i18n] },
      attachTo: document.body,
    })
    await flushPromises()
    const dlg = w.find('dialog')
    expect(dlg.attributes('open')).toBeDefined()
    expect(dlg.attributes('aria-labelledby')).toBe('nb-title')
    expect(w.find('#nb-title').text()).toBe('New badge!')
    expect(document.activeElement?.textContent?.trim()).toBe('Great!')
    await w.find('button.btn-yellow').trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
    await w.setProps({ open: false })
    await flushPromises()
    expect(w.find('dialog').attributes('open')).toBeUndefined()
    w.unmount()
  })
  it('uses the plural title for several badges', async () => {
    const w = mount(NewBadgesDialog, {
      props: { badges: [badge(), badge({ key: 'stars_10' })], open: true },
      global: { plugins: [createPinia(), createRouter({ history: createMemoryHistory(), routes: [{ path: '/:p(.*)*', component: Dummy }] }), i18n] },
    })
    await flushPromises()
    expect(w.find('#nb-title').text()).toBe('New badges!')
    expect(w.findAll('.nb-item')).toHaveLength(2)
    w.unmount()
  })
})

describe('PracticeView celebrates new badges', () => {
  function routes(newBadges: Badge[] | undefined): Route[] {
    const finish: Record<string, unknown> = {
      correct_count: 1, total: 1, stars: 3, xp_gained: 30, total_xp: 30, level: 1, level_up: false,
      streak_days: 1, unlocked_skill_ids: [],
    }
    if (newBadges) finish.new_badges = newBadges
    return [
      { path: '/curriculum', body: { worlds: [{ id: 1, key: 'numbers', order: 1, title: L('W'), description: L(''), unlocked: true,
        skills: [{ id: 7, key: 's', order: 1, title: L('S'), description: L(''), unlocked: true, stars: 0, best_score: 0 }] }] } },
      { method: 'POST', path: '/skills/7/sessions', body: { session_id: 's1', skill_id: 7, total: 1,
        questions: [{ id: 'q0', index: 0, kind: 'numeric', input: 'integer', prompt: L('Solve'), expression: '1 + 1 = ?', choices: null }] } },
      { method: 'POST', path: '/sessions/s1/answer', body: { correct: true, correct_answer: '2', explanation: null, answered: 1, correct_count: 1 } },
      { method: 'POST', path: '/sessions/s1/finish', body: finish },
    ]
  }
  async function play(newBadges: Badge[] | undefined) {
    const r = await mountAt('/practice/7', routes(newBadges))
    await r.wrapper.find('input#answer').setValue('2')
    await r.wrapper.find('form.answer-form').trigger('submit')
    await flushPromises()
    await r.wrapper.find('.feedback button').trigger('click')
    await flushPromises()
    return r
  }

  it('opens the dialog and lists the badge on the results screen', async () => {
    const { wrapper } = await play([badge({ earned_at: '2026-12-06T10:00:00Z', progress: null })])
    expect(wrapper.find('.results').exists()).toBe(true)
    expect(wrapper.find('dialog.nb-dialog').attributes('open')).toBeDefined()
    expect(wrapper.find('.new-badges').text()).toContain('Week streak')
    await wrapper.find('dialog .btn-yellow').trigger('click')
    await flushPromises()
    expect(wrapper.find('dialog.nb-dialog').attributes('open')).toBeUndefined()
    wrapper.unmount()
  })

  it('shows nothing when the finish has no new badges (or an older API omits the field)', async () => {
    for (const nb of [[], undefined]) {
      const { wrapper } = await play(nb)
      expect(wrapper.find('.results').exists()).toBe(true)
      expect(wrapper.find('dialog.nb-dialog').exists()).toBe(false)
      expect(wrapper.find('.new-badges').exists()).toBe(false)
      wrapper.unmount()
      document.body.innerHTML = ''
    }
  })
})
