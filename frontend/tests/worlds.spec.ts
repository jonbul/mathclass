import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { WORLD_THEMES, worldTheme } from '@/utils/worlds'
import LearnView from '@/views/LearnView.vue'
import { useAuthStore } from '@/stores/auth'
import { routeFetch, user } from './helpers'

const KEYS = [
  'numbers',
  'addition_subtraction',
  'multiplication_division',
  'fractions_decimals',
  'percent_ratio',
  'integers_powers',
]

describe('worldTheme', () => {
  it('gives each of the six worlds its own colour and icon', () => {
    const themes = KEYS.map((k, i) => worldTheme(k, i))
    expect(new Set(themes.map((t) => t.name)).size).toBe(6)
    expect(new Set(themes.map((t) => t.icon)).size).toBe(6)
  })
  it('keys win over position; worlds 1–3 keep their colours', () => {
    expect(worldTheme('fractions_decimals', 0).name).toBe('pink')
    expect(worldTheme('percent_ratio', 0).icon).toBe('%')
    expect(worldTheme('integers_powers', 0).icon).toBe('±')
    expect(worldTheme('numbers', 5).name).toBe('violet')
    expect(worldTheme('addition_subtraction', 0).name).toBe('teal')
    expect(worldTheme('multiplication_division', 0).name).toBe('orange')
  })
  it('falls back to the position for unknown worlds (and wraps around)', () => {
    expect(worldTheme('future_world', 1)).toEqual(WORLD_THEMES[1])
    expect(worldTheme('future_world', WORLD_THEMES.length + 1)).toEqual(WORLD_THEMES[1])
  })
})

const l10n = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })

function curriculum() {
  return {
    worlds: KEYS.map((key, wi) => ({
      id: wi + 1,
      key,
      order: wi + 1,
      title: l10n(`World ${key}`),
      description: l10n(''),
      unlocked: wi < 4,
      skills: [0, 1, 2, 3, 4, 5].map((si) => ({
        id: wi * 10 + si + 1,
        key: `${key}_${si}`,
        order: si + 1,
        title: l10n(`S${si}`),
        description: l10n(''),
        unlocked: wi < 4 && si === 0,
        stars: 0,
        best_score: 0,
      })),
    })),
  }
}

describe('LearnView with six worlds', () => {
  beforeEach(() => {
    applyLocale('en')
    routeFetch([{ path: '/curriculum', body: curriculum() }])
  })
  afterEach(() => {
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('renders every world with its theme class and icon, without inline theme styles', async () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/learn', name: 'learn', component: LearnView },
        { path: '/practice/:skillId', name: 'practice', component: defineComponent({ template: '<div />' }) },
        { path: '/lesson/:skillId', name: 'lesson', component: defineComponent({ template: '<div />' }) },
      ],
    })
    router.push('/learn')
    await router.isReady()
    // the long map (cycle 34: four worlds reached would open the planet overview by default)
    useAuthStore().setUser(user({ learn_view: 'map' }) as never)
    const w = mount(defineComponent({ template: '<RouterView />' }), {
      global: { plugins: [pinia, router, i18n] },
    })
    await flushPromises()
    const worlds = w.findAll('section.world')
    expect(worlds).toHaveLength(6)
    const expected = ['violet', 'teal', 'orange', 'pink', 'green', 'blue']
    worlds.forEach((s, i) => {
      expect(s.classes()).toContain(`theme-${expected[i]}`)
      expect(s.attributes('style')).toBeUndefined()
      expect(s.find('.world-head').attributes('data-icon')).toBe(worldTheme(KEYS[i], i).icon)
      expect(s.find('.world-badge').text()).toBe(worldTheme(KEYS[i], i).icon)
      expect(s.find('.world-badge').attributes('aria-hidden')).toBe('true')
    })
    expect(worlds[0].find('.world-badge').classes()).toContain('badge-long')
    expect(worlds[3].find('.world-badge').classes()).not.toContain('badge-long')
    expect(worlds[4].classes()).toContain('locked')
    expect(worlds[3].text()).toContain('World 4')
    expect(worlds[5].text()).toContain('World 6')
    w.unmount()
  })
})
