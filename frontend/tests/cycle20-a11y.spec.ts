/// <reference types="node" />
/**
 * Cycle 20 — accessibility (WCAG 2.2 AA): figure descriptions, maths speech, the live region,
 * timer milestones, dialog focus, reduced motion, contrast of focus rings and form fields.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, nextTick, ref } from 'vue'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { applyLocale, i18n } from '@/i18n'
import { LOCALES, type Locale } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { describeFigure } from '@/utils/figureSpeech'
import { speakMath, speakSymbols, symbolSegments, tFor, SYMBOL_WORDS } from '@/utils/speech'
import {
  announce,
  announcement,
  clearAnnouncement,
  crossedMilestone,
  feedbackAnnouncement,
  questionAnnouncement,
  resultsAnnouncement,
  sentences,
  useTimeMilestones,
} from '@/composables/useAnnouncer'
import { focusableIn, trapTab, useModalDialog } from '@/composables/useModalDialog'
import { prefersReducedMotion, reducedMotion, scrollBehavior, watchReducedMotion } from '@/utils/motion'
import LiveAnnouncer from '@/components/LiveAnnouncer.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import ConfettiBurst from '@/components/ConfettiBurst.vue'
import MathText from '@/components/MathText.vue'
import FigureView from '@/components/FigureView.vue'
import PrivacyView from '@/views/PrivacyView.vue'
import PracticeView from '@/views/PracticeView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { routeFetch, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  clearAnnouncement()
})
afterEach(() => {
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

function mockMedia(matches: (q: string) => boolean) {
  vi.stubGlobal(
    'matchMedia',
    vi.fn((q: string) => ({
      matches: matches(q),
      media: q,
      onchange: null,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
      addListener: () => undefined,
      removeListener: () => undefined,
      dispatchEvent: () => false,
    })),
  )
}

// ---------------------------------------------------------------- figures
const FIGS = {
  rect: { type: 'rect', w: 8, h: 5, labels: { w: '8.5 cm', h: '5 cm' }, highlight: 'perimeter' },
  square: { type: 'rect', w: 6, h: 6, equal_sides: true, labels: { w: '6 m' }, highlight: 'area' },
  triangle: { type: 'triangle', points: [[0, 0], [8, 0], [3, 4]], height: true, labels: { AB: '8 cm', h: '4 cm' } },
  rightTriangle: { type: 'triangle', points: [[0, 0], [4, 0], [4, 3]], right_angle: 'B', labels: { AB: '3 cm', BC: '4 cm', CA: '?' } },
  circle: { type: 'circle', r: 5, labels: { r: '2.5 cm' } },
  anglesStraight: { type: 'angles', kind: 'straight', known: [130] },
  anglesPoint: { type: 'angles', kind: 'point', known: [120, 95, 80] },
  anglesTriangle: { type: 'angles', kind: 'triangle', known: [50, 70] },
  anglesVertical: { type: 'angles', kind: 'vertical', known: [40], position: 'opposite' },
  cuboid: { type: 'cuboid', l: 4, w: 3, h: 2, labels: { l: '4 cm', w: '3 cm', h: '2 cm' } },
  cube: { type: 'cuboid', l: 3, w: 3, h: 3, labels: { l: '3 cm' } },
  lshape: { type: 'lshape', w: 10, h: 8, cut_w: 4, cut_h: 3, labels: { bottom: '10 m', right: '5 m', top: '6 m', left: '8 m' } },
  graph: { type: 'graph', x_range: [-2, 6], y_range: [-2, 8], x_step: 1, y_step: 2, poly: [3, -4, 1], points: [{ x: 3, y: 0, label: '(3, 0)' }], tangent_at: 3 },
} as const
/** The figure's shape name key, per example. */
const NAME: Record<keyof typeof FIGS, string> = {
  rect: 'figure.rect',
  square: 'figure.square',
  triangle: 'figure.triangle',
  rightTriangle: 'figure.rightTriangle',
  circle: 'figure.circle',
  anglesStraight: 'figure.angles_straight',
  anglesPoint: 'figure.angles_point',
  anglesTriangle: 'figure.angles_triangle',
  anglesVertical: 'figure.angles_vertical',
  cuboid: 'figure.cuboid',
  cube: 'figure.cube',
  lshape: 'figure.lshape',
  graph: 'figure.graph',
}
/** Measures each description must mention. */
const FACTS: Record<keyof typeof FIGS, string[]> = {
  rect: ['8.5 cm', '5 cm'],
  square: ['6 m'],
  triangle: ['8 cm', '4 cm'],
  rightTriangle: ['3 cm', '4 cm', '?'],
  circle: ['2.5 cm'],
  anglesStraight: ['130°', 'x'],
  anglesPoint: ['120°', '95°', '80°'],
  anglesTriangle: ['50°', '70°'],
  anglesVertical: ['40°'],
  cuboid: ['4 cm', '3 cm', '2 cm'],
  cube: ['3 cm'],
  lshape: ['10 m', '5 m', '6 m', '8 m'],
  graph: ['−2', '6', '8', '(3, 0)'],
}

describe('describeFigure: every figure type in every language', () => {
  it('covers all seven figure types', () => {
    expect(new Set(Object.values(FIGS).map((f) => f.type))).toEqual(new Set(['rect', 'triangle', 'circle', 'angles', 'cuboid', 'lshape', 'graph']))
  })

  for (const loc of LOCALES) {
    it.each(Object.keys(FIGS) as (keyof typeof FIGS)[])(`${loc}: %s`, (name) => {
      const text = describeFigure(FIGS[name], loc)
      const t = tFor(loc)
      expect(text.startsWith(t(NAME[name]))).toBe(true)
      for (const fact of FACTS[name]) expect(text).toContain(speakMath(fact, loc))
      for (const sym of ['×', '−', '°', '²']) expect(text).not.toContain(sym)
      expect(text).not.toMatch(/figure\.|\{\w+\}/) // no missing keys or placeholders
      expect(text).toMatchSnapshot()
    })
  }

  it('a right triangle names its legs and hypotenuse (the spec example)', () => {
    expect(describeFigure(FIGS.rightTriangle, 'en')).toBe(
      'Right-angled triangle: side AB 3 cm, side BC 4 cm, side CA ?, right angle at B. The legs are 3 cm and 4 cm; the hypotenuse is marked ?.',
    )
    expect(describeFigure(FIGS.rightTriangle, 'es')).toContain('Los catetos son 3 cm y 4 cm; la hipotenusa es la incógnita ?.')
    expect(describeFigure(FIGS.rightTriangle, 'eu')).toContain('Katetoak 3 cm eta 4 cm dira; hipotenusa ? ezezaguna da.')
    expect(describeFigure(FIGS.rightTriangle, 'ca')).toContain('Els catets són 3 cm i 4 cm; la hipotenusa és la incògnita ?.')
    expect(describeFigure(FIGS.rightTriangle, 'gl')).toContain('Os catetos son 3 cm e 4 cm; a hipotenusa é a incógnita ?.')
    // right angle at A: legs AB and CA, hypotenuse BC (a letter label is an unknown too)
    const atA = { type: 'triangle', points: [[0, 0], [4, 0], [0, 3]], right_angle: 'A', labels: { AB: '4 cm', CA: '3 cm', BC: 'x' } }
    expect(describeFigure(atA, 'en')).toContain('The legs are 4 cm and 3 cm; the hypotenuse is marked x.')
    expect(describeFigure(FIGS.anglesStraight, 'en')).toBe('Angles on a straight line: known angles 130 degrees, unknown angle x.')
    expect(describeFigure(FIGS.graph, 'en')).toContain('a parabola, marked points (3, 0)')
    expect(describeFigure(FIGS.rect, 'es')).toContain('base 8,5 cm')
    // unlabelled sides are named
    expect(describeFigure({ type: 'triangle', points: [[0, 0], [4, 0], [4, 3]], right_angle: 'C' }, 'en')).toContain('The legs are BC and CA; the hypotenuse is AB.')
  })

  it('missing or broken figures describe nothing', () => {
    for (const bad of [null, undefined, {}, { type: 'hexagon' }, { type: 'rect', w: -1, h: 2 }]) expect(describeFigure(bad, 'en')).toBe('')
  })

  it('FigureView uses it as the SVG text alternative, in the figure locale', () => {
    const w = mount(FigureView, { props: { figure: FIGS.rightTriangle, locale: 'ca' }, global: { plugins: [i18n] } })
    expect(w.get('svg').attributes('role')).toBe('img')
    expect(w.get('svg').attributes('aria-label')).toBe(describeFigure(FIGS.rightTriangle, 'ca'))
    expect(w.findAll('text').every((x) => x.attributes('aria-hidden') === 'true')).toBe(true)
    w.unmount()
  })
})

// ---------------------------------------------------------------- maths speech
describe('speakMath: maths read aloud', () => {
  it.each([
    ['3 × 4 = ?', '3 times 4 equals ?'],
    ['12 ÷ 3 = 4', '12 divided by 3 equals 4'],
    ['5² = 25', '5 squared equals 25'],
    ['2^5', '2 to the power of 5'],
    ['√49 = 7', 'square root of 49 equals 7'],
    ['3/4 + 1/2', '3 over 4 plus 1 over 2'],
    ['x ≤ 5', 'x is less than or equal to 5'],
    ['x ≥ 2', 'x is greater than or equal to 2'],
    ['3 ≠ 4', '3 is not equal to 4'],
    ['A = π × r^2', 'A equals pi times r squared'],
    ['sin 30° = 1/2', 'sine 30 degrees equals 1 over 2'],
    ['-4 + 2', 'minus 4 plus 2'],
    ['(−2)^3', '(minus 2) cubed'],
    ['x = −3 → 2x', 'x equals minus 3 then 2 x'],
    ['π ≈ 3.14', 'pi is approximately 3.14'],
  ])('en: %s → %s', (expr, spoken) => {
    expect(speakMath(expr, 'en')).toBe(spoken)
  })

  it('limits and integrals', () => {
    expect(speakMath('lim x→3 (x^2 − 9)/(x − 3)', 'en')).toBe('limit as x approaches 3 of the fraction with numerator x squared minus 9 and denominator x minus 3')
    expect(speakMath('∫_−1^2 3x dx', 'en')).toBe('integral from minus 1 to 2 of 3 x d x')
  })

  it.each([
    ['es', '3 por 4 igual a 12', '12 entre 3', '0,5 más 1,25', 'x menor o igual que 5', 'raíz cuadrada de 49'],
    ['eu', '3 bider 4 berdin 12', '12 zati 3', '0,5 gehi 1,25', 'x txikiagoa edo berdina 5', ''],
    ['ca', '3 per 4 igual a 12', '12 entre 3', '0,5 més 1,25', 'x menor o igual que 5', 'arrel quadrada de 49'],
    ['gl', '3 por 4 igual a 12', '12 entre 3', '0,5 máis 1,25', 'x menor ou igual que 5', ''],
  ] as [Locale, string, string, string, string, string][])('%s: words in the language, decimals in its notation', (loc, times, div, decimals, le, root) => {
    expect(speakMath('3 × 4 = 12', loc)).toBe(times)
    expect(speakMath('12 ÷ 3', loc)).toBe(div)
    expect(speakMath('0.5 + 1.25', loc)).toBe(decimals)
    expect(speakMath('x ≤ 5', loc)).toBe(le)
    if (root) expect(speakMath('√49', loc)).toBe(root)
  })

  it('no language leaves a symbol unspoken', () => {
    const all = Object.keys(SYMBOL_WORDS).join(' 1 ')
    for (const loc of LOCALES) {
      const s = speakSymbols(all, tFor(loc))
      // the Catalan l·l (paral·lela, cycle 27) is a letter, not the multiplication dot
      for (const sym of Object.keys(SYMBOL_WORDS)) expect(s.replace(/l·l/g, 'll'), `${loc} ${sym}`).not.toContain(sym)
      expect(s).not.toContain('math.')
    }
  })

  it('a hyphen inside a word is not a minus', () => {
    expect(speakSymbols('L-shape', tFor('en'))).toBe('L-shape')
  })

  it('symbolSegments labels only the symbols screen readers stumble on', () => {
    const segs = symbolSegments('7 × 8 = 56 + 1', tFor('en'))
    expect(segs).toEqual([{ text: '7 ' }, { text: '×', word: 'times' }, { text: ' 8 = 56 + 1' }])
  })

  it('MathText labels operators in the UI language and keeps the text', async () => {
    applyLocale('es')
    const w = mount(MathText, { props: { text: '12 ÷ 4 − 1 ≤ π' }, global: { plugins: [i18n] } })
    expect(w.text()).toBe('12 ÷ 4 − 1 ≤ π')
    expect(w.findAll('.m-sym').map((x) => [x.attributes('role'), x.attributes('aria-label')])).toEqual([
      ['img', 'entre'],
      ['img', 'menos'],
      ['img', 'menor o igual que'],
      ['img', 'pi'],
    ])
    const f = mount(MathText, { props: { text: '(x − 1)/(x + 1)' }, global: { plugins: [i18n] } })
    expect(f.get('.m-frac').attributes('aria-label')).toBe('la fracción con numerador x menos 1 y denominador x más 1')
    w.unmount()
    f.unmount()
  })
})

// ---------------------------------------------------------------- live region
describe('live announcements', () => {
  it('announce fills the polite region on the next tick, and repeats are spoken again', async () => {
    const w = mount(LiveAnnouncer)
    const region = w.get('[data-testid="live-announcer"]')
    expect(region.attributes('role')).toBe('status')
    expect(region.attributes('aria-live')).toBe('polite')
    expect(region.classes()).toContain('sr-only')
    const p = announce('  Correct!   +10 XP ')
    expect(announcement.value).toBe('')
    await p
    await nextTick()
    expect(region.text()).toBe('Correct! +10 XP')
    const again = announce('Correct! +10 XP')
    expect(announcement.value).toBe('')
    await again
    expect(announcement.value).toBe('Correct! +10 XP')
    w.unmount()
  })

  it('a newer announcement wins over one still pending', async () => {
    const a = announce('first')
    const b = announce('second')
    await Promise.all([a, b])
    expect(announcement.value).toBe('second')
  })

  it('sentences adds full stops only where needed', () => {
    expect(sentences(['Perfect!', '3 / 3 correct', null, '', '+30 XP'])).toBe('Perfect! 3 / 3 correct. +30 XP.')
  })

  it('feedback, question and results sentences', () => {
    const t = (k: string, p?: Record<string, unknown>) => i18n.global.t(k, (p ?? {}) as never)
    expect(feedbackAnnouncement(t, 'en', { correct: true }, { praise: 'Awesome!', xp: 10 })).toBe('Awesome! +10 XP.')
    expect(feedbackAnnouncement(t, 'en', { correct: false, correct_answer: '3/4' })).toBe('Not quite. The correct answer is 3 over 4.')
    expect(questionAnnouncement(t, 3, 10)).toBe('Question 3 of 10.')
    expect(resultsAnnouncement(t, { correct: 8, total: 10, stars: 2, xp: 40 })).toBe('8 / 10 correct. 2 of 3 stars. +40 XP.')
    applyLocale('es')
    expect(feedbackAnnouncement(t, 'es', { correct: false, correct_answer: '2 × 3' })).toContain('2 por 3')
  })

  it('timers: only the 5-minute and 1-minute crossings', () => {
    expect(crossedMilestone(300_500, 299_500)).toBe(300_000)
    expect(crossedMilestone(60_400, 59_400)).toBe(60_000)
    expect(crossedMilestone(299_000, 298_000)).toBeNull() // every other second: silent
    expect(crossedMilestone(1_000, 0)).toBeNull() // time up is handled by the screen itself
    expect(crossedMilestone(400_000, 30_000)).toBe(60_000) // jumped over both (sleeping tab)
  })

  it('useTimeMilestones announces while active only', async () => {
    const left = ref(301_000)
    const active = ref(true)
    const Host = defineComponent({
      setup() {
        useTimeMilestones(left, active, (m) => (m === 300_000 ? 'five' : 'one'))
        return () => null
      },
    })
    const w = mount(Host)
    for (let ms = 301_000; ms >= 299_000; ms -= 1000) {
      left.value = ms
      await nextTick()
    }
    await nextTick()
    expect(announcement.value).toBe('five')
    clearAnnouncement()
    active.value = false
    left.value = 59_000
    await nextTick()
    await nextTick()
    expect(announcement.value).toBe('')
    w.unmount()
  })
})

// ---------------------------------------------------------------- practice session wiring
async function mountPractice() {
  mockMedia(() => false)
  routeFetch([
    { path: '/curriculum', body: { worlds: [{ id: 1, key: 'numbers', order: 1, title: L('W'), description: L(''), unlocked: true,
      skills: [{ id: 7, key: 's', order: 1, title: L('S'), description: L(''), unlocked: true, stars: 0, best_score: 0, lesson_seen: true }] }] } },
    { method: 'POST', path: '/skills/7/sessions', body: { session_id: 's1', skill_id: 7, total: 2, questions: [
      { id: 'q0', index: 0, kind: 'numeric', input: 'fraction', prompt: L('Add'), expression: '1/4 + 2/4 = ?', choices: null },
      { id: 'q1', index: 1, kind: 'numeric', input: 'integer', prompt: L('Add'), expression: '1 + 1 = ?', choices: null },
    ] } },
    { method: 'POST', path: '/sessions/s1/answer', body: { correct: false, correct_answer: '3/4', explanation: null, diagnosis: null } },
    { method: 'POST', path: '/sessions/s1/finish', body: { correct_count: 1, total: 2, stars: 1, xp_gained: 10, total_xp: 10, level: 1, level_up: false,
      streak_days: 1, unlocked_skill_ids: [], new_badges: [], duration_ms: 1000, new_record: false } },
    { path: '/sessions/s1/review', body: { questions: [] } },
  ])
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', component: { template: '<div />' } },
      { path: '/lesson/:skillId', name: 'lesson', component: { template: '<div />' } },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: PracticeView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
    ],
  })
  router.push('/practice/7')
  await router.isReady()
  useAuthStore().setUser(user() as never)
  const App = defineComponent({ template: '<RouterView />' })
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return wrapper
}

describe('practice session announcements', () => {
  it('wrong answer, next question and results are announced politely', async () => {
    const w = await mountPractice()
    await w.get('input#answer').setValue('1/2')
    await w.get('form.answer-form').trigger('submit')
    await flushPromises()
    expect(announcement.value).toBe('Not quite. The correct answer is 3 over 4.')
    // no second, assertive live region repeating the whole card
    expect(w.find('.feedback-slot').attributes('aria-live')).toBeUndefined()
    const nextBtn = w.findAll('button').find((b) => b.text() === 'Next')!
    await nextBtn.trigger('click')
    await flushPromises()
    expect(announcement.value).toBe('Question 2 of 2. Add: 1 plus 1 equals ?')
    await w.get('input#answer').setValue('2')
    await w.get('form.answer-form').trigger('submit')
    await flushPromises()
    await w.findAll('button').find((b) => b.text() === 'See results')!.trigger('click')
    await flushPromises()
    expect(announcement.value).toBe('1 / 2 correct. 1 of 3 stars. +10 XP.')
    // the results title takes focus (keyboard users start from the results, not the top of the page)
    expect(document.activeElement?.id).toBe('res-title')
    w.unmount()
  })
})

// ---------------------------------------------------------------- dialogs
describe('dialogs: focus trap and focus return', () => {
  it('ConfirmDialog focuses Cancel on open and returns focus to the trigger on close', async () => {
    const trigger = document.createElement('button')
    trigger.textContent = 'Quit'
    document.body.appendChild(trigger)
    trigger.focus()
    const w = mount(ConfirmDialog, { props: { open: false, title: 'Leave?', message: 'Sure?' }, global: { plugins: [i18n] }, attachTo: document.body })
    await w.setProps({ open: true })
    await flushPromises()
    const dlg = w.get('dialog').element as HTMLDialogElement
    expect(dlg.open).toBe(true)
    expect(document.activeElement?.textContent?.trim()).toBe('Cancel')
    await w.setProps({ open: false })
    await flushPromises()
    expect(dlg.open).toBe(false)
    expect(document.activeElement).toBe(trigger)
    w.unmount()
  })

  it('Esc asks the parent to close (cancel)', async () => {
    const w = mount(ConfirmDialog, { props: { open: true, title: 'Leave?', message: 'Sure?' }, global: { plugins: [i18n] }, attachTo: document.body })
    await flushPromises()
    w.get('dialog').element.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
    expect(w.emitted('cancel')).toHaveLength(1)
    w.unmount()
  })

  it('Tab and Shift+Tab wrap inside the dialog', async () => {
    const w = mount(ConfirmDialog, { props: { open: true, title: 'Leave?', message: 'Sure?' }, global: { plugins: [i18n] }, attachTo: document.body })
    await flushPromises()
    const dlg = w.get('dialog').element as HTMLElement
    const [first, last] = focusableIn(dlg)
    expect(focusableIn(dlg)).toHaveLength(2)
    last.focus()
    const tab = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true })
    dlg.dispatchEvent(tab)
    expect(tab.defaultPrevented).toBe(true)
    expect(document.activeElement).toBe(first)
    const back = new KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true, cancelable: true })
    dlg.dispatchEvent(back)
    expect(document.activeElement).toBe(last)
    // in the middle Tab is left to the browser
    first.focus()
    const mid = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true })
    expect(trapTab(dlg, mid)).toBe(false)
    w.unmount()
  })

  it('useModalDialog falls back to fallbackFocus when the opener has left the page', async () => {
    const opener = document.createElement('button')
    const fallback = document.createElement('h1')
    fallback.tabIndex = -1
    document.body.append(opener, fallback)
    let api: ReturnType<typeof useModalDialog> | null = null
    const Host = defineComponent({
      setup() {
        const dlg = ref<HTMLDialogElement | null>(null)
        api = useModalDialog(dlg, { fallbackFocus: () => fallback })
        return { dlg }
      },
      template: '<dialog ref="dlg"><button>OK</button></dialog>',
    })
    const w = mount(Host, { attachTo: document.body })
    opener.focus()
    expect(api!.open()).toBe(true)
    expect(api!.open()).toBe(false) // already open
    opener.remove()
    expect(api!.close()).toBe(true)
    expect(document.activeElement).toBe(fallback)
    w.unmount()
  })

  it('every dialog component uses the shared composable', () => {
    for (const f of ['ConfirmDialog', 'ChallengeDialog', 'LessonDialog', 'NewBadgesDialog']) {
      const src = readFileSync(resolve(process.cwd(), `src/components/${f}.vue`), 'utf8')
      expect(src, f).toContain('useModalDialog(')
      expect(src, f).not.toMatch(/showModal\(\)/)
    }
  })
})

// ---------------------------------------------------------------- reduced motion
describe('prefers-reduced-motion', () => {
  it('switches: query, scroll behaviour and the reactive flag', () => {
    mockMedia((q) => q.includes('prefers-reduced-motion'))
    expect(prefersReducedMotion()).toBe(true)
    expect(scrollBehavior()).toBe('auto')
    watchReducedMotion()
    expect(reducedMotion.value).toBe(true)
    mockMedia(() => false)
    expect(prefersReducedMotion()).toBe(false)
    expect(scrollBehavior()).toBe('smooth')
    watchReducedMotion()
    expect(reducedMotion.value).toBe(false)
  })

  it('confetti is not rendered at all under reduced motion', async () => {
    reducedMotion.value = false
    const on = mount(ConfettiBurst)
    expect(on.find('[data-testid="confetti"]').exists()).toBe(true)
    reducedMotion.value = true
    await nextTick()
    expect(on.find('[data-testid="confetti"]').exists()).toBe(false)
    on.unmount()
    reducedMotion.value = false
  })

  it('CSS stops animations, transitions and smooth scrolling', () => {
    const css = readFileSync(resolve(process.cwd(), 'src/styles/main.css'), 'utf8')
    const block = css.slice(css.indexOf('@media (prefers-reduced-motion: reduce)'))
    expect(block).toMatch(/animation-duration: 0\.001ms !important/)
    expect(block).toMatch(/transition-duration: 0\.001ms !important/)
    expect(block).toMatch(/scroll-behavior: auto !important/)
  })
})

// ---------------------------------------------------------------- page shell
describe('page shell', () => {
  it('lang follows the UI language', () => {
    for (const l of LOCALES) {
      applyLocale(l)
      expect(document.documentElement.lang).toBe(l)
    }
    applyLocale('en')
  })

  it('App has a skip link to #main, the live region and a focus-visible ring', () => {
    const app = readFileSync(resolve(process.cwd(), 'src/App.vue'), 'utf8')
    expect(app).toMatch(/class="skip-link" href="#main"/)
    expect(app).toContain('<LiveAnnouncer />')
    const css = readFileSync(resolve(process.cwd(), 'src/styles/main.css'), 'utf8')
    expect(css).toMatch(/:focus-visible \{[^}]*outline: 3px solid var\(--c-focus\) !important/)
  })

  it('accessibility statement on the privacy page, in all five languages', async () => {
    for (const loc of [en, es, eu, ca, gl]) {
      for (const k of ['a11yTitle', 'a11yIntro', 'a11yKeyboard', 'a11yReader', 'a11yMotion', 'a11yZoom', 'a11yContact'] as const) {
        expect(loc.privacy[k].trim().length).toBeGreaterThan(3)
      }
      expect(loc.privacy.a11yIntro).toContain('WCAG 2.2')
    }
    expect(ca.privacy.a11yContact).toContain('Explica’ns-ho')
    setActivePinia(createPinia())
    const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/:p(.*)*', component: PrivacyView }] })
    router.push('/privacy')
    await router.isReady()
    const w = mount(PrivacyView, { global: { plugins: [i18n, router] } })
    const sec = w.get('[data-testid="a11y-statement"]')
    expect(sec.get('h2').text()).toBe('Accessibility')
    expect(sec.text()).toContain('Tab, Shift+Tab, Enter, Space and Esc')
    w.unmount()
  })
})

// ---------------------------------------------------------------- contrast: focus ring and fields
const css = readFileSync(resolve(process.cwd(), 'src/styles/main.css'), 'utf8')
function tokens(selector: string): Record<string, string> {
  const start = css.indexOf(`${selector} {`)
  const body = css.slice(css.indexOf('{', start) + 1, css.indexOf('}', start))
  const out: Record<string, string> = {}
  for (const m of body.matchAll(/--([\w-]+):\s*([^;]+);/g)) out[m[1]] = m[2].trim()
  return out
}
const LIGHT = tokens(':root')
const DARK = { ...LIGHT, ...tokens(":root[data-theme='dark']") }
function rgb(hex: string): number[] {
  const h = hex.replace('#', '')
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16))
}
function lum(c: number[]): number {
  const f = (v: number) => {
    const x = v / 255
    return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4
  }
  return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}
function ratio(a: string, b: string): number {
  const [x, y] = [lum(rgb(a)), lum(rgb(b))].sort((p, q) => q - p)
  return (x + 0.05) / (y + 0.05)
}

describe('contrast pairs (WCAG 1.4.3 / 1.4.11)', () => {
  // [foreground token, background token, minimum, where]
  const PAIRS: [string, string, number, string][] = [
    ['ink', 'card', 3, 'focus ring (outer) on cards'],
    ['ink', 'bg', 3, 'focus ring (outer) on the page'],
    ['ink', 'surface-2', 3, 'focus ring on rows'],
    ['primary', 'input', 3, 'focused field border'],
    ['field-line', 'input', 3, 'field borders (identify the control)'],
    ['field-line', 'card', 3, 'field borders on cards'],
    ['muted', 'card', 4.5, 'field hints'],
    ['danger', 'input', 4.5, 'field errors next to inputs'],
    ['on-header', 'header-a', 4.5, 'header buttons'],
  ]
  for (const [name, t] of [['light', LIGHT], ['dark', DARK]] as const) {
    it.each(PAIRS)(`${name}: --c-%s on --c-%s ≥ %s (%s)`, (fg, bg, min) => {
      expect(t[`c-${fg}`], `--c-${fg}`).toMatch(/^#[0-9a-f]{6}$/i)
      expect(ratio(t[`c-${fg}`], t[`c-${bg}`])).toBeGreaterThanOrEqual(min)
    })
  }

  it('the focus ring is an outline in --c-focus (ink; white on the header)', () => {
    expect(LIGHT['c-focus']).toBe('var(--c-ink)')
  })

  it('inputs use the field border token', () => {
    expect(css).toMatch(/\.input \{[^}]*border: 2px solid var\(--c-field-line\)/)
  })
})
