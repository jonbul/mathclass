/**
 * Cycle 39 — "In real life": the card on the lesson page, its "Show answer" disclosure, older
 * lessons without `real_life` (no card), the five languages, and the global (non-skill) notice.
 */
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { mount, type VueWrapper } from '@vue/test-utils'
import { applyLocale, i18n } from '@/i18n'
import { LOCALES, type Lesson } from '@/api/types'
import { normalizeLesson } from '@/stores/lessons'
import LessonContent from '@/components/LessonContent.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { mockMatchMedia } from './helpers'

const L = (s: string) => ({ en: s, es: `${s} (es)`, eu: `${s} (eu)`, ca: `${s} (ca)`, gl: `${s} (gl)` })
const base = (over: Partial<Lesson> = {}): Lesson => ({
  skill_id: 5,
  title: L('Fractions'),
  intro: L('Intro'),
  steps: [L('Step')],
  example: { prompt: null, expression: '1/2 + 1/4', figure: null, steps: [], answer: '3/4' },
  tips: [],
  common_mistakes: [],
  ...over,
})
const RL = [
  { text: L('A recipe for 4 people needs 300 g of flour.'), example: { question: L('How much flour for 6 people?'), answer: L('450 g') } },
  { text: L('Sharing a pizza in 8 slices.') },
]

let w: VueWrapper | null = null
beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  w?.unmount()
  w = null
})
const show = (lesson: Lesson) => (w = mount(LessonContent, { props: { lesson }, global: { plugins: [i18n] } }))

describe('normalizeLesson: real_life', () => {
  it('older lessons: no real_life, no icon', () => {
    const l = normalizeLesson({}, 5)
    expect(l.real_life).toEqual([])
    expect(l.real_life_icon).toBeNull()
  })
  it('keeps entries with a text, drops broken ones and half examples', () => {
    const l = normalizeLesson(
      { real_life: [RL[0], { text: { en: '', es: ' ' } }, { nope: 1 }, { text: L('Only a question'), example: { question: L('q?') } }] as never, real_life_icon: ' cooking ' },
      5,
    )
    expect(l.real_life).toHaveLength(2)
    expect(l.real_life![0].example).toBeTruthy()
    expect(l.real_life![1].example).toBeNull()
    expect(l.real_life_icon).toBe('cooking')
  })
  it('accepts texts already resolved to a string', () => {
    const l = normalizeLesson({ real_life: [{ text: 'Plain', example: { question: 'q', answer: 'a' } }] as never }, 5)
    expect(l.real_life![0].text).toBe('Plain')
  })
})

describe('the "In real life" card', () => {
  it('shows the heading, the icon and every entry', () => {
    show(base({ real_life: RL, real_life_icon: 'cooking' }))
    const card = w!.find('[data-testid="real-life"]')
    expect(card.exists()).toBe(true)
    expect(card.find('h2').text()).toContain('In real life')
    expect(w!.find('[data-testid="real-life-icon"]').text()).toBe('🍳')
    expect(w!.find('[data-testid="real-life-icon"]').attributes('aria-hidden')).toBe('true')
    expect(w!.findAll('[data-testid="real-life-item"]')).toHaveLength(2)
    expect(card.text()).toContain('A recipe for 4 people')
  })
  it('every key of the fixed set has its icon; an unknown key or none shows 💡', () => {
    const set: Record<string, string> = { shopping: '🛒', cooking: '🍳', sport: '⚽', travel: '🧭', time: '⏰', building: '🏗️', games: '🎲', tech: '💻', science: '🔬', nature: '🌱', music: '🎵', health: '🩺', jobs: '👷', weather: '🌦️', money: '💶', space: '🚀' }
    for (const [k, e] of Object.entries(set)) {
      show(base({ real_life: RL, real_life_icon: k as never }))
      expect(w!.find('[data-testid="real-life-icon"]').text(), k).toBe(e)
      w!.unmount()
    }
    show(base({ real_life: RL, real_life_icon: 'zzz' as never }))
    expect(w!.find('[data-testid="real-life-icon"]').text()).toBe('💡')
    w!.unmount()
    show(base({ real_life: RL }))
    expect(w!.find('[data-testid="real-life-icon"]').text()).toBe('💡')
  })
  it('older lessons (no real_life) and empty lists show no card', () => {
    show(base())
    expect(w!.find('[data-testid="real-life"]').exists()).toBe(false)
    w!.unmount()
    show(base({ real_life: [] }))
    expect(w!.find('[data-testid="real-life"]').exists()).toBe(false)
  })
  it('follows the language', () => {
    applyLocale('es')
    show(base({ real_life: RL }))
    expect(w!.find('[data-testid="real-life"]').text()).toContain('En la vida real')
    expect(w!.find('[data-testid="real-life"]').text()).toContain('(es)')
  })
  it('the example answer is hidden until "Show answer": aria-expanded + aria-controls, toggles back', async () => {
    show(base({ real_life: RL }))
    const btn = w!.find('[data-testid="real-life-toggle"]')
    expect(w!.findAll('[data-testid="real-life-toggle"]')).toHaveLength(1) // only the entry with an example
    const ans = w!.find('[data-testid="real-life-answer"]')
    expect(btn.element.tagName).toBe('BUTTON')
    expect(btn.text()).toBe('Show answer')
    expect(btn.attributes('aria-expanded')).toBe('false')
    expect(btn.attributes('aria-controls')).toBe(ans.attributes('id'))
    expect(ans.attributes('hidden')).toBeDefined()
    await btn.trigger('click')
    expect(btn.attributes('aria-expanded')).toBe('true')
    expect(btn.text()).toBe('Hide answer')
    expect(ans.attributes('hidden')).toBeUndefined()
    expect(ans.text()).toContain('450 g')
    await btn.trigger('click')
    expect(btn.attributes('aria-expanded')).toBe('false')
    expect(ans.attributes('hidden')).toBeDefined()
  })
})

describe('i18n: the new strings', () => {
  const ALL = { en, es, eu, ca, gl } as const
  it('exist in all five languages and differ per language', () => {
    for (const k of ['realLife', 'realLifeTry', 'realLifeShow', 'realLifeHide'] as const) {
      const values = Object.values(ALL).map((loc) => loc.lesson[k])
      for (const v of values) expect(v, k).toBeTruthy()
      expect(new Set(values).size, k).toBe(5)
    }
  })
  it('use the Catalan apostrophe ’ (never a straight one)', () => {
    for (const k of ['realLife', 'realLifeTry', 'realLifeShow', 'realLifeHide'] as const) expect(ca.lesson[k]).not.toContain("'")
  })
  it('render in every locale', () => {
    for (const l of LOCALES) {
      applyLocale(l)
      expect(i18n.global.t('lesson.realLife')).toBe(ALL[l].lesson.realLife)
    }
    applyLocale('en')
  })
})

