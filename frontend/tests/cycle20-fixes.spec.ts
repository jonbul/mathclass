/// <reference types="node" />
/**
 * Cycle 20 QA fixes (deep audit on dedfa75): focus ring, figure descriptions that gave the answer
 * away, maths speech grouping, comparison answers, Shift+Tab in dialogs, focus after accepting a
 * duel, typed questions announced with their text, Basque "graduko".
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, ref } from 'vue'
import { readFileSync, readdirSync } from 'node:fs'
import { resolve } from 'node:path'
import { applyLocale, i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { describeFigure } from '@/utils/figureSpeech'
import { speakAnswer, speakMath } from '@/utils/speech'
import { figureModel } from '@/utils/figure'
import { localizeDecimals, prettyMinus } from '@/utils/math'
import { announcement, clearAnnouncement, feedbackAnnouncement, questionAnnouncement } from '@/composables/useAnnouncer'
import { trapTab, useModalDialog } from '@/composables/useModalDialog'
import MathText from '@/components/MathText.vue'
import DuelView from '@/views/DuelView.vue'
import PracticeView from '@/views/PracticeView.vue'
import { mockMatchMedia, routeFetch, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const src = (p: string) => readFileSync(resolve(process.cwd(), p), 'utf8')
const tt = (k: string, p?: Record<string, unknown>) => i18n.global.t(k, (p ?? {}) as never)

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  clearAnnouncement()
})
afterEach(() => {
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- 1. focus ring
const css = src('src/styles/main.css')
function tokens(selector: string): Record<string, string> {
  const start = css.indexOf(`${selector} {`)
  const body = css.slice(css.indexOf('{', start) + 1, css.indexOf('}', start))
  const out: Record<string, string> = {}
  for (const m of body.matchAll(/--([\w-]+):\s*([^;]+);/g)) out[m[1]] = m[2].trim()
  return out
}
const LIGHT = tokens(':root')
const DARK = { ...LIGHT, ...tokens(":root[data-theme='dark']") }
const hex = (t: Record<string, string>, name: string): string => {
  const v = t[name]
  const ref = v?.match(/^var\(--([\w-]+)\)$/)
  return ref ? hex(t, ref[1]) : v
}
function lum(h: string): number {
  const c = [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255)
  const f = (x: number) => (x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4)
  return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}
const ratio = (a: string, b: string) => {
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p)
  return (x + 0.05) / (y + 0.05)
}

describe('1. focus ring: an outline nothing can override', () => {
  it('the global :focus-visible rule draws an !important outline in --c-focus', () => {
    expect(css).toMatch(/\n:focus-visible \{\s*outline: 3px solid var\(--c-focus\) !important;\s*outline-offset: 2px !important;\s*\}/)
    // the old box-shadow ring was hidden by .btn / .choice / .node / .tab box-shadows
    expect(LIGHT.focus).toBe('0 0 0 0 transparent')
  })

  it('no component removes the outline with !important', () => {
    const dirs = ['src/components', 'src/views']
    for (const d of dirs)
      for (const f of readdirSync(resolve(process.cwd(), d))) {
        if (!f.endsWith('.vue')) continue
        expect(src(`${d}/${f}`), f).not.toMatch(/outline:\s*(none|0)\s*!important/)
      }
  })

  for (const [name, t] of [['light', LIGHT], ['dark', DARK]] as const) {
    it.each(['c-bg', 'c-card', 'c-surface-2', 'c-nav-bg', 'c-input', 'c-primary-soft', 'c-green-soft', 'c-red-soft', 'c-yellow-soft'])(
      `${name}: --c-focus on --%s ≥ 3:1`,
      (bg) => expect(ratio(hex(t, 'c-focus'), hex(t, bg))).toBeGreaterThanOrEqual(3),
    )
    it.each(['c-header-a', 'c-header-b', 'c-header-c'])(`${name}: header ring (--c-on-header) on --%s ≥ 3:1`, (bg) =>
      expect(ratio(hex(t, 'c-on-header'), hex(t, bg))).toBeGreaterThanOrEqual(3),
    )
  }

  it('the header switches the ring to white, its menus and the phone tab bar back to ink', () => {
    expect(css).toMatch(/\.header \{\s*--c-focus: var\(--c-on-header\);/)
    expect(css).toMatch(/\.header \.nav,\s*\.header \.lang-menu,\s*\.header \.theme-menu \{\s*--c-focus: var\(--c-ink\);/)
  })
})

// ---------------------------------------------------------------- 2. figures never give the answer
type Sample = { skill: string; prompt: string; expression: string; answer: string; figure: unknown }
const SAMPLES: Sample[] = JSON.parse(src('tests/fixtures/figure-questions.json'))
const esc = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
const hasToken = (text: string, token: string) => new RegExp(`(?<![\\p{L}\\p{N}.,])${esc(token)}(?![\\p{N}]|[.,]\\p{N})`, 'u').test(text)

describe('2. figure descriptions never contain the answer', () => {
  it('fixtures cover every figure-bearing skill of the backend generators', () => {
    expect(new Set(SAMPLES.map((s) => s.skill))).toEqual(
      new Set(['angles', 'area_circle_circumference', 'area_rect_triangle', 'find_angle', 'find_side', 'linear_functions', 'perimeter', 'pythagoras',
        'sine_cosine_rule', 'tangent_slope', 'triangle_angle_sum', 'trig_ratios_right_triangle', 'volume_cuboid']),
    )
    expect(SAMPLES.some((s) => s.skill === 'linear_functions' && s.expression.startsWith('m'))).toBe(true)
    expect(SAMPLES.some((s) => s.skill === 'linear_functions' && s.expression.startsWith('b'))).toBe(true)
  })

  for (const loc of LOCALES) {
    it(`${loc}: no description says the answer (unless the drawing itself shows it)`, () => {
      let checked = 0
      for (const s of SAMPLES) {
        const desc = describeFigure(s.figure, loc)
        expect(desc, s.skill).not.toBe('')
        const forms = [prettyMinus(localizeDecimals(s.answer, loc)).replace(/^-/, '−'), speakMath(s.answer, loc)]
        // parity: a value printed in the drawing (e.g. the angle opposite a labelled 125°) may be described
        const visible = figureModel(s.figure, loc)!.labels.map((l) => l.text).join(' | ')
        if (forms.some((f) => hasToken(visible, f) || hasToken(visible, f.replace('−', '')))) continue
        checked++
        for (const f of forms) expect(hasToken(desc, f), `${loc} ${s.skill} ${s.expression}: "${desc}" contains ${f}`).toBe(false)
      }
      expect(checked).toBeGreaterThan(100)
    })
  }

  it('graphs: the window and the points, never the equation', () => {
    const lin = { type: 'graph', x_range: [-3, 1], y_range: [-1, 11], x_step: 1, y_step: 1, poly: [4, -3], points: [{ x: -2, y: 10, label: '(−2, 10)' }] }
    expect(describeFigure(lin, 'en')).toBe('Coordinate graph: x from minus 3 to 1, y from minus 1 to 11, a straight line, marked points (minus 2, 10).')
    for (const loc of LOCALES) expect(describeFigure(lin, loc)).not.toMatch(/y =|3x|3 x/)
  })

  it('eu: "120 graduko angelu bat"', () => {
    expect(describeFigure({ type: 'angles', kind: 'vertical', known: [120], position: 'opposite' }, 'eu')).toContain('120 graduko angelu bat')
  })
})

// ---------------------------------------------------------------- 3. maths speech keeps grouping
describe('3. maths speech: grouping of fractions, roots and powers', () => {
  it.each([
    ['en', 'limit as x approaches 2 of the fraction with numerator x squared minus 4 and denominator x minus 2'],
    ['es', 'límite cuando x tiende a 2 de la fracción con numerador x al cuadrado menos 4 y denominador x menos 2'],
    ['eu', 'x ber bi ken 4 zenbakitzailea eta x ken 2 izendatzailea dituen zatikia'],
    ['ca', 'la fracció amb numerador x al quadrat menys 4 i denominador x menys 2'],
    ['gl', 'a fracción con numerador x ao cadrado menos 4 e denominador x menos 2'],
  ] as const)('%s: lim x→2 (x^2 − 4)/(x − 2)', (loc, expected) => {
    expect(speakMath('lim x→2 (x^2 − 4)/(x − 2)', loc)).toContain(expected)
  })

  it('eu: (x^2 − 25)/(x + 5) is grouped, never "x ber 2 ken 25 zati x gehi 5"', () => {
    const s = speakMath('(x^2 − 25)/(x + 5)', 'eu')
    expect(s).toBe('x ber bi ken 25 zenbakitzailea eta x gehi 5 izendatzailea dituen zatikia')
    expect(s).not.toContain('25 zati x')
  })

  it('multi-term numerator or denominator in every language says where each starts and ends', () => {
    for (const loc of LOCALES) {
      const s = speakMath('(2x + 1)/(x − 3) = ?', loc)
      const t = (k: string) => i18n.global.t(k, {}, { locale: loc } as never) as string
      expect(s, loc).not.toContain(t('math.over').replace(/\{[ab]\}/g, '').trim() + ' x')
      expect(s, loc).toMatch(loc === 'eu' ? /zenbakitzailea.*izendatzailea/ : /numera.*denomina/)
    }
    // a simple fraction stays short
    expect(speakMath('3/4', 'en')).toBe('3 over 4')
  })

  it('√3/2 is "square root of 3, over 2"; −2x² is "minus 2 x squared"', () => {
    expect(speakMath('√3/2', 'en')).toBe('square root of 3, over 2')
    expect(speakMath('sin 60° = √3/2', 'es')).toContain('raíz cuadrada de 3, sobre 2')
    expect(speakMath('−2x²', 'en')).toBe('minus 2 x squared')
    expect(speakMath('y = −2x^2 + 3', 'en')).toBe('y equals minus 2 x squared plus 3')
    expect(speakMath('x³', 'ca')).toBe('x al cub')
  })

  it('MathText labels keep the grouping too', () => {
    applyLocale('es')
    const w = mount(MathText, { props: { text: '(x^2 − 4)/(x − 2)' }, global: { plugins: [i18n] } })
    expect(w.get('.m-frac').attributes('aria-label')).toBe('la fracción con numerador x al cuadrado menos 4 y denominador x menos 2')
    w.unmount()
  })
})

// ---------------------------------------------------------------- 4. comparison answers
describe('4. comparison answers are spoken naturally', () => {
  it.each(['en', 'es', 'eu', 'ca', 'gl'] as const)('%s', (loc) => {
    applyLocale(loc)
    for (const sym of ['<', '>', '=']) {
      const s = feedbackAnnouncement(tt, loc, { correct: false, correct_answer: sym })
      expect(s).toContain(`${sym}, `)
      expect(s).not.toMatch(/\b(is is|es es|da da|és és|é é)\b/)
    }
  })
  it('en wording', () => {
    expect(feedbackAnnouncement(tt, 'en', { correct: false, correct_answer: '>' })).toBe('Not quite. The correct answer is >, greater than.')
    expect(speakAnswer('<', 'es')).toBe('<, menor que')
    expect(speakAnswer('3/4', 'en')).toBe('3 over 4')
  })
})

// ---------------------------------------------------------------- 5. Shift+Tab from the initial focus
describe('5. dialogs: Shift+Tab right after opening stays inside', () => {
  it('from a tabindex=-1 title, Shift+Tab goes to the last control and Tab to the first', async () => {
    let api: ReturnType<typeof useModalDialog> | null = null
    const Host = defineComponent({
      setup() {
        const dlg = ref<HTMLDialogElement | null>(null)
        api = useModalDialog(dlg)
        return { dlg }
      },
      template: '<div><button id="outside">x</button><dialog ref="dlg"><h2 id="t" tabindex="-1">Title</h2><button id="a">A</button><button id="b">B</button></dialog></div>',
    })
    const w = mount(Host, { attachTo: document.body })
    api!.open()
    const dlg = w.get('dialog').element as HTMLElement
    const title = w.get('#t').element as HTMLElement
    title.focus()
    const back = new KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true, cancelable: true })
    dlg.dispatchEvent(back)
    expect(back.defaultPrevented).toBe(true)
    expect(document.activeElement?.id).toBe('b')
    title.focus()
    expect(trapTab(dlg, new KeyboardEvent('keydown', { key: 'Tab', cancelable: true }))).toBe(true)
    expect(document.activeElement?.id).toBe('a')
    w.unmount()
  })
})

// ---------------------------------------------------------------- 6. after accepting a duel
const DUEL = {
  id: 'aa01', status: 'active', role: 'challenged', friend: { username: 'bob', level: 3 },
  skill: { id: 8, key: 'add', world_key: 'w', title: L('Add within 100') }, total: 10, created_at: '2026-12-06T10:00:00Z',
  accepted_at: '2026-12-06T10:05:00Z', expires_at: new Date(Date.now() + 3600_000 * 40).toISOString(), ended_at: null, action: 'play',
  me: { state: 'not_started', correct_count: null, duration_ms: null, deadline: null },
  friend_side: { state: 'not_started', correct_count: null, duration_ms: null, deadline: null },
  outcome: null, forfeit: false, end_reason: null, reactions: { me: null, friend: null }, rematch_of: null,
}

describe('6. the duel screen takes focus and announces its heading', () => {
  it('focus on the heading, heading in the live region', async () => {
    mockMatchMedia(false)
    vi.stubGlobal('scrollTo', vi.fn())
    routeFetch([{ path: '/duels/aa01', body: { duel: DUEL } }, { path: '/curriculum', body: { worlds: [] } }])
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/:p(.*)*', component: { template: '<div />' } },
        { path: '/duels/:id', name: 'duel', component: DuelView, props: (r) => ({ id: String(r.params.id) }) },
      ],
    })
    router.push('/duels/aa01')
    await router.isReady()
    useAuthStore().setUser(user() as never)
    const App = defineComponent({ template: '<RouterView />' })
    const w = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
    await flushPromises()
    await flushPromises()
    expect(document.activeElement?.id).toBe('duel-title')
    expect(announcement.value).toBe((document.activeElement?.textContent ?? '').trim())
    expect(announcement.value).toContain('bob')
    w.unmount()
  })
})

// ---------------------------------------------------------------- 7. typed questions announced with their text
describe('7. typed questions: the question is announced and described', () => {
  it('questionAnnouncement reads the prompt and the spoken expression', () => {
    expect(questionAnnouncement(tt, 2, 10, { prompt: 'Work it out', expression: '3 + 4 × 5 = ?', locale: 'en' })).toBe(
      'Question 2 of 10. Work it out: 3 plus 4 times 5 equals ?',
    )
    expect(questionAnnouncement(tt, 2, 10, null)).toBe('Question 2 of 10.')
  })

  it('practice: next typed question is announced with its text; the answer box describes it', async () => {
    mockMatchMedia(false)
    routeFetch([
      { path: '/curriculum', body: { worlds: [{ id: 1, key: 'n', order: 1, title: L('W'), description: L(''), unlocked: true,
        skills: [{ id: 7, key: 's', order: 1, title: L('S'), description: L(''), unlocked: true, stars: 0, best_score: 0, lesson_seen: true }] }] } },
      { method: 'POST', path: '/skills/7/sessions', body: { session_id: 's1', skill_id: 7, total: 2, questions: [
        { id: 'q0', index: 0, kind: 'numeric', input: 'integer', prompt: L('Add'), expression: '1 + 1 = ?', choices: null },
        { id: 'q1', index: 1, kind: 'numeric', input: 'integer', prompt: L('Work it out'), expression: '3 × 4 = ?', choices: null },
      ] } },
      { method: 'POST', path: '/sessions/s1/answer', body: { correct: true, correct_answer: '2', explanation: null, diagnosis: null } },
    ])
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/:p(.*)*', component: { template: '<div />' } },
        { path: '/practice/:skillId(\\d+)', name: 'practice', component: PracticeView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
      ],
    })
    router.push('/practice/7')
    await router.isReady()
    useAuthStore().setUser(user() as never)
    const App = defineComponent({ template: '<RouterView />' })
    const w = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
    await flushPromises()
    const input = w.get('input#answer')
    expect(input.attributes('aria-describedby')).toBe('answer-prompt answer-expr answer-hint')
    expect(w.find('#answer-prompt').exists() && w.find('#answer-expr').exists()).toBe(true)
    await input.setValue('2')
    await w.get('form.answer-form').trigger('submit')
    await flushPromises()
    await w.findAll('button').find((b) => b.text() === 'Next')!.trigger('click')
    await flushPromises()
    expect(announcement.value).toBe('Question 2 of 2. Work it out: 3 times 4 equals ?')
    w.unmount()
  })
})
