/**
 * Cycle 17: "Next lesson →" / "← Previous lesson" (suggestion #7) and equations that never break
 * across lines (suggestion #8).
 */
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { readFileSync } from 'node:fs'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { normalizeLesson } from '@/stores/lessons'
import { lessonNav } from '@/utils/lessonNav'
import { groupUnits, layoutExpression, parseMath, widthClass } from '@/utils/math'
import MathText from '@/components/MathText.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import LessonContent from '@/components/LessonContent.vue'
import LessonView from '@/views/LessonView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import type { Curriculum, Lesson, Locale } from '@/api/types'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const L = (s: string) => ({ en: s, es: `${s} (es)`, eu: `${s} (eu)`, ca: `${s} (ca)`, gl: `${s} (gl)` })
const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })
const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')

let mounted: VueWrapper | null = null
beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  mounted?.unmount()
  mounted = null
})

// ------------------------------------------------------------------------------------------------
// Suggestion #7: previous / next lesson
// ------------------------------------------------------------------------------------------------

/** Two worlds: 7, 8, 9 in world 1; 10, 11 in world 2. */
function curriculum(unlocked: Record<number, boolean> = {}): Curriculum {
  const sk = (id: number, order: number) => ({
    id,
    key: `s${id}`,
    order,
    title: L(`Skill ${id}`),
    description: L(''),
    unlocked: unlocked[id] ?? true,
    stars: 0,
    best_score: 0,
    lesson_seen: true,
  })
  const w = (id: number, order: number, skills: ReturnType<typeof sk>[]) => ({
    id,
    key: `w${id}`,
    order,
    title: L(`W${id}`),
    description: L(''),
    unlocked: true,
    skills,
  })
  // deliberately out of order: the curriculum order (by `order`) must be used
  return { worlds: [w(2, 2, [sk(11, 2), sk(10, 1)]), w(1, 1, [sk(7, 1), sk(9, 3), sk(8, 2)])] }
}

function lesson(id: number, over: Partial<Lesson> = {}): Lesson {
  return {
    skill_id: id,
    title: L(`Skill ${id}`),
    intro: L('Intro'),
    steps: [L('Step')],
    example: { prompt: L('Work it out'), expression: '2 + 3 = ?', figure: null, steps: [], answer: '5' },
    tips: [],
    common_mistakes: [],
    ...over,
  }
}

const link = (id: number, unlocked: boolean, world_id?: number) => ({
  skill_id: id,
  title: L(`Skill ${id}`),
  unlocked,
  ...(world_id !== undefined ? { world_id } : {}),
})

async function mountLesson(id: number, body: unknown, cur: Curriculum = curriculum()) {
  const routes: Route[] = [
    { path: '/curriculum', body: cur },
    { path: new RegExp(`^/skills/${id}/lesson$`), body },
    { method: 'POST', path: new RegExp(`^/skills/\\d+/lesson/seen$`), body: { skill_id: id, lesson_seen: true } },
  ]
  routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      {
        path: '/lesson/:skillId(\\d+)',
        name: 'lesson',
        component: LessonView,
        props: (r) => ({ skillId: Number(r.params.skillId) }),
      },
    ],
  })
  router.push(`/lesson/${id}`)
  await router.isReady()
  useAuthStore().setUser(user() as never)
  const w = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  mounted = w
  await flushPromises()
  return { w, router }
}

describe('lesson page: previous / next lesson', () => {
  it('next unlocked: a link to the next lesson; "Practise now" stays the primary action', async () => {
    const { w } = await mountLesson(8, lesson(8, { prev: link(7, true, 1), next: link(9, true, 1) }))
    const next = w.find('[data-testid="lesson-next"]')
    expect(next.element.tagName).toBe('A')
    expect(next.attributes('href')).toBe('/lesson/9')
    expect(next.text()).toContain('Next lesson')
    expect(next.text()).toContain('Skill 9')
    const prev = w.find('[data-testid="lesson-prev"]')
    expect(prev.attributes('href')).toBe('/lesson/7')
    expect(prev.text()).toContain('Previous lesson')
    expect(w.find('[data-testid="lesson-next-hint"]').exists()).toBe(false)
    // the primary button is still "Practise now", and it comes before the lesson links
    const practise = w.find('a.practise-now')
    expect(practise.classes()).toContain('btn-green')
    expect(practise.attributes('href')).toBe('/practice/8')
    expect(practise.element.compareDocumentPosition(next.element) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(w.find('nav.lesson-nav').attributes('aria-label')).toBe('Other lessons')
  })

  it('following the link opens the next lesson', async () => {
    const routes: Route[] = [
      { path: '/curriculum', body: curriculum() },
      { path: '/skills/8/lesson', body: lesson(8, { prev: link(7, true, 1), next: link(9, true, 1) }) },
      { path: '/skills/9/lesson', body: lesson(9, { prev: link(8, true, 1), next: link(10, false, 2) }) },
      { method: 'POST', path: /^\/skills\/\d+\/lesson\/seen$/, body: {} },
    ]
    routeFetch(routes)
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: Dummy },
        { path: '/learn', name: 'learn', component: Dummy },
        { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
        { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: LessonView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
      ],
    })
    router.push('/lesson/8')
    await router.isReady()
    useAuthStore().setUser(user() as never)
    const w = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
    mounted = w
    await flushPromises()
    await w.find('[data-testid="lesson-next"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe('/lesson/9')
    expect(w.find('h1').text()).toBe('Skill 9')
    expect(w.find('a.practise-now').attributes('href')).toBe('/practice/9')
  })

  it('next locked in the same world: disabled, with the 2-stars hint', async () => {
    const { w } = await mountLesson(8, lesson(8, { prev: link(7, true, 1), next: link(9, false, 1) }))
    const next = w.find('[data-testid="lesson-next"]')
    expect(next.element.tagName).toBe('BUTTON')
    expect(next.attributes('disabled')).toBeDefined()
    expect(next.attributes('aria-describedby')).toBe('lesson-next-hint')
    expect(next.text()).toContain('locked')
    expect(w.find('a[href="/lesson/9"]').exists()).toBe(false)
    expect(w.find('#lesson-next-hint').text()).toBe(en.lesson.nextLockedStars)
  })

  it('next locked in the next world: disabled, with the world / exam hint', async () => {
    const { w } = await mountLesson(9, lesson(9, { prev: link(8, true, 1), next: link(10, false, 2) }))
    expect(w.find('[data-testid="lesson-next"]').attributes('disabled')).toBeDefined()
    expect(w.find('#lesson-next-hint').text()).toBe(en.lesson.nextLockedWorld)
  })

  it('last skill of the curriculum: no next button (prev still there)', async () => {
    const { w } = await mountLesson(11, lesson(11, { prev: link(10, true, 2), next: null }))
    expect(w.find('[data-testid="lesson-next"]').exists()).toBe(false)
    expect(w.find('[data-testid="lesson-next-hint"]').exists()).toBe(false)
    expect(w.find('[data-testid="lesson-prev"]').attributes('href')).toBe('/lesson/10')
  })

  it('first skill: no previous button; a locked previous lesson is not offered either', async () => {
    const first = await mountLesson(7, lesson(7, { prev: null, next: link(8, true, 1) }))
    expect(first.w.find('[data-testid="lesson-prev"]').exists()).toBe(false)
    expect(first.w.find('[data-testid="lesson-next"]').attributes('href')).toBe('/lesson/8')
    first.w.unmount()
    mounted = null
    const exam = await mountLesson(10, lesson(10, { prev: link(9, false, 1), next: link(11, true, 2) }))
    expect(exam.w.find('[data-testid="lesson-prev"]').exists()).toBe(false)
  })

  it('older API without next / prev: derived from the curriculum order and unlock flags', async () => {
    const { w } = await mountLesson(9, lesson(9), curriculum({ 10: false }))
    expect(w.find('[data-testid="lesson-prev"]').attributes('href')).toBe('/lesson/8')
    const next = w.find('[data-testid="lesson-next"]')
    expect(next.attributes('disabled')).toBeDefined()
    expect(next.text()).toContain('Skill 10')
    expect(w.find('#lesson-next-hint').text()).toBe(en.lesson.nextLockedWorld)
  })

  it('older API and no curriculum: no lesson links at all (never a wrong guess)', async () => {
    routeFetch([])
    const { w } = await mountLesson(9, lesson(9), { worlds: [] })
    expect(w.find('[data-testid="lesson-nav"]').exists()).toBe(false)
    expect(w.find('a.practise-now').exists()).toBe(true)
  })

  it('lessonNav: API values win over the curriculum; missing ones fall back to it', () => {
    const cur = curriculum()
    expect(lessonNav(8, { next: link(9, false, 1), prev: undefined }, cur)).toMatchObject({
      prev: { skill_id: 7, unlocked: true },
      next: { skill_id: 9, unlocked: false, reason: 'stars' },
    })
    expect(lessonNav(9, {}, cur).next).toMatchObject({ skill_id: 10, unlocked: true, world_id: 2 })
    expect(lessonNav(11, {}, cur).next).toBeNull()
    expect(lessonNav(7, {}, cur).prev).toBeNull()
    expect(lessonNav(99, {}, cur)).toEqual({ prev: null, next: null })
    expect(lessonNav(9, { next: link(10, false) }, cur).next?.reason).toBe('world')
  })

  it('normalizeLesson keeps next / prev, null for none, undefined when absent or broken', () => {
    const n = normalizeLesson({ ...lesson(8), next: link(9, true, 1), prev: null } as never, 8)
    expect(n.next).toEqual(link(9, true, 1))
    expect(n.prev).toBeNull()
    const old = normalizeLesson(lesson(8), 8)
    expect(old.next).toBeUndefined()
    expect(old.prev).toBeUndefined()
    const broken = normalizeLesson({ ...lesson(8), next: { title: 'x' } } as never, 8)
    expect(broken.next).toBeUndefined()
  })

  it.each<[Locale, typeof en]>([
    ['es', es],
    ['eu', eu],
    ['ca', ca],
    ['gl', gl],
  ])('new lesson strings are translated (%s)', (_loc, msgs) => {
    for (const k of ['nav', 'next', 'prev', 'nextLockedStars', 'nextLockedWorld', 'locked'] as const) {
      expect(msgs.lesson[k]).toBeTruthy()
      expect(msgs.lesson[k]).not.toBe(en.lesson[k])
    }
  })

  it('hint is shown in the UI language', async () => {
    applyLocale('es')
    const { w } = await mountLesson(8, lesson(8, { next: link(9, false, 1) }))
    expect(w.find('#lesson-next-hint').text()).toBe(es.lesson.nextLockedStars)
    expect(w.find('[data-testid="lesson-next"]').text()).toContain(es.lesson.next)
  })
})

// ------------------------------------------------------------------------------------------------
// Suggestion #8: equations never break across lines
// ------------------------------------------------------------------------------------------------

const units = (text: string) =>
  groupUnits(parseMath(text))
    .filter((g) => g.unit)
    .map((g) => g.tokens.map((t) => (t.type === 'text' ? t.text : `[${t.type}]`)).join(''))

const mt = (props: Record<string, unknown>) => {
  const w = mount(MathText, { props: props as never, global: { plugins: [i18n] } })
  mounted = w
  return w
}

describe('MathText: each equation inside a sentence is one unbreakable unit', () => {
  it('wraps an equation in a nowrap unit (fails without the cycle 17 fix)', () => {
    const w = mt({ text: 'Solve 2x + 3 = 11 for x.', locale: 'en' })
    const u = w.findAll('.m-unit')
    expect(u).toHaveLength(1)
    expect(u[0].text()).toBe('2x + 3 = 11')
    // the words around it stay breakable text
    expect(w.text()).toBe('Solve 2x + 3 = 11 for x.')
  })

  it('the unit class is white-space: nowrap (CSS)', () => {
    const css = read('../src/components/MathText.vue')
    expect(css).toMatch(/\.m-unit \{\s*white-space: nowrap;/)
    expect(css).toMatch(/\.m-line \{\s*white-space: nowrap;/)
    // too wide: scroll inside its own box, never the page
    expect(css).toMatch(/\.m-expr-box \{[^}]*overflow-x: auto;/)
    // a unit wider than its line breaks at its spaces (cycle 32)
    expect(css).toMatch(/\.m-unit-wrap \{\s*white-space: normal;/)
  })

  it.each([
    ['x = 2, y = 3', ['x = 2,', 'y = 3']],
    ['Comprueba: x = 3 y x = 5', ['x = 3', 'x = 5']],
    ['F(x) = x^3 + x, F(2) − F(−1) = 10 − (−2) = 12', ['F(x) = [pow] + x,', 'F(2) − F(−1) = 10 − (−2) = 12']],
    ['Set f′(x) = 0: f′(x) = 6x − 4.', ['[prime] = 0:', '[prime] = 6x − 4.']],
    ['so sin θ = 3/5 here', ['[fn] θ = [frac]']],
    ['A = 12 × 10 − 4 × 3 = 108 cm²', ['A = 12 × 10 − 4 × 3 = 108 cm²']],
    ['Integrate each term (x^n → x^(n + 1) ÷ (n + 1)), then', ['([pow] → [pow] ÷ (n + 1)),']],
    ['∫_0^2 (3x^2) dx = 2^3 − 0^3 = 8', ['[int] (3[pow]) dx = [pow] − [pow] = 8']],
    ['lim x→3 (x^2 − 9)/(x − 3) = 6', ['[lim] [frac] = 6']],
    ['the points (1, 3) and (3, 7)', ['(1, 3)', '(3, 7)']],
    ['220 € + 25% = 275 €', ['220 € + 25% = 275 €']],
  ])('units in %j', (text, expected) => {
    expect(units(text)).toEqual(expected)
  })

  it('plain prose and single numbers get no units', () => {
    expect(units('Add the ones first, then the tens.')).toEqual([])
    expect(units('What is 7?')).toEqual([])
    expect(units('Y luego x')).toEqual([])
  })

  it('a long equation in a sentence may break at its spaces (never scrolls or is cut)', () => {
    const w = mt({ text: 'So f′(x) = 12x^3 − 6x^2 + 4x − 5, f′(−2) = 12 × (−2)^3 − 6 × (−2)^2 + 4 × (−2) − 5 = −125', locale: 'en' })
    const long = w.findAll('.m-unit-wrap')
    expect(long.length).toBeGreaterThan(0)
    expect(long.at(-1)!.text()).toContain('= −125')
  })

  it('the Basque percent stays glued to its number (no-break space is not a break)', () => {
    const w = mt({ text: '10% of 80 = ?', locale: 'eu' })
    expect(w.text()).toBe('%\u00a010 of 80 = ?')
    expect(w.find('.m-unit').text()).toBe('80 = ?')
    expect(units('%\u00a010 + 5 = ?')).toEqual(['%\u00a010 + 5 = ?'])
  })
})

describe('MathText display: expressions as units, two equations stacked', () => {
  it('a single expression is one nowrap line', () => {
    const w = mt({ text: '(x + 3)(x − 5) = x^2 + ?x − 15', locale: 'en', display: true })
    expect(w.find('.m-expr-box .m-expr.m-flow').exists()).toBe(true)
    const lines = w.findAll('.m-line')
    expect(lines).toHaveLength(1)
    expect(lines[0].classes()).toContain('m-unit')
  })

  it('simultaneous equations: stacked one per line, aligned on "="', () => {
    const w = mt({ text: '3x + 2y = 16, 5x − 4y = 1 → y = ?', locale: 'en', display: true })
    expect(w.find('.m-expr').classes()).toContain('m-stack')
    const lines = w.findAll('.m-line')
    expect(lines).toHaveLength(3)
    expect(lines.map((l) => l.find('.m-lhs').text())).toEqual(['3x + 2y', '5x − 4y', '→ y'])
    expect(lines.map((l) => l.find('.m-rhs').text())).toEqual(['16', '1', '?'])
    expect(lines.every((l) => l.find('.m-eq').text() === '=')).toBe(true)
    // every cell is an unbreakable unit
    expect(w.findAll('.m-lhs, .m-rhs').every((c) => c.classes().includes('m-unit'))).toBe(true)
  })

  it('function definitions and geometry givens stack too', () => {
    expect(layoutExpression('f(x) = 2x + 1, g(x) = x^2 − 3 → f(g(2)) = ?').lines.map((l) => l.text)).toEqual([
      'f(x) = 2x + 1',
      'g(x) = x^2 − 3',
      '→ f(g(2)) = ?',
    ])
    expect(layoutExpression('P = 36 cm, x = ?')).toMatchObject({ stacked: true, lines: [{ lhs: 'P', rhs: '36 cm' }, { lhs: 'x', rhs: '?' }] })
    expect(layoutExpression('f(x) = x^2 − 4x + 3, x = 3 → m = ?').lines).toHaveLength(3)
  })

  it('one given + the question: two units that may sit side by side (break only between them)', () => {
    const l = layoutExpression('f(x) = x^2 − 3x → f(−2) = ?')
    expect(l.stacked).toBe(false)
    expect(l.lines.map((x) => x.text)).toEqual(['f(x) = x^2 − 3x', '→ f(−2) = ?'])
    const pts = layoutExpression('(1, 3), (3, 7) → m = ?')
    expect(pts.stacked).toBe(false)
    expect(pts.lines.map((x) => x.text)).toEqual(['(1, 3), (3, 7)', '→ m = ?'])
  })

  it('sets, limits and integrals are never split', () => {
    for (const t of ['{−1/2, 2}', 'lim x→−1 (x^2 − 1)/(x^2 + x) = ?', '∫_−1^2 (4x^3 − 6x^2 + 2x − 5) dx = ?', 'x = −3 → 2x^2 − 3x + 5 = ?'.split(' → ')[1]]) {
      expect(layoutExpression(t)).toMatchObject({ stacked: false, lines: [{ text: t }] })
    }
  })

  it('long expressions get a width class so they shrink a little to fit their box', () => {
    expect(widthClass(layoutExpression('7 + 5 = ?').width)).toBe('m-w-8')
    expect(widthClass(1)).toBe('m-w-6')
    const long = layoutExpression('f(x) = 3x^4 − 6x^3 + 5x^2 − 4x + 2 → f′(−3) = ?')
    expect(Number(widthClass(long.width).slice(4))).toBeGreaterThanOrEqual(18)
    expect(widthClass(500)).toBe('m-w-48')
  })

  it('practice cards render the expression and choices in display mode', () => {
    const w = mount(QuestionCard, {
      props: {
        question: {
          id: 'q',
          index: 0,
          kind: 'choice',
          input: 'choice',
          prompt: L('Solve'),
          expression: 'x + y = 10, x − y = 4 → x = ?',
          choices: ['(x + 2)(x + 3)', '{2, 3}'],
        },
        feedback: null,
        submitting: false,
        negatives: true,
        active: false,
      },
      global: { plugins: [i18n] },
    })
    mounted = w
    expect(w.find('.expression .m-expr.m-stack').exists()).toBe(true)
    expect(w.findAll('.expression .m-line')).toHaveLength(3)
    expect(w.findAll('.choice-val .m-expr-box')).toHaveLength(2)
  })

  it('lessons: example and step expressions in display mode, prose with units', async () => {
    const w = mount(LessonContent, {
      props: {
        lesson: lesson(1, {
          steps: [L('Write 2x + 3 = 11 first.')],
          example: {
            prompt: L('Solve'),
            expression: 'x + y = 10, x − y = 4 → x = ?',
            figure: null,
            steps: [{ text: L('Add them: 2x = 14.'), expression: '2x = 14, x = 7' }],
            answer: '7',
          },
        }),
      },
      global: { plugins: [i18n] },
    })
    mounted = w
    expect(w.find('.lc-ex-expr .m-stack').exists()).toBe(true)
    expect(w.find('.lc-step-text .m-unit').text()).toBe('2x + 3 = 11')
    await w.find('.lc-next').trigger('click')
    expect(w.findAll('.lc-ex-math .m-line')).toHaveLength(2)
    expect(w.find('.lc-ex-text .m-unit').text()).toBe('2x = 14.')
  })

  it('review / exam / duel / daily screens use display mode for the expression', () => {
    // cycle 42: one review list for all of them
    for (const f of ['PracticeView', 'ExamView', 'DuelView', 'DailyView']) expect(read(`../src/views/${f}.vue`)).toMatch(/<Review(Section|Items) /)
    for (const f of ['ReviewItems']) {
      const src = read(`../src/components/play/${f}.vue`)
      expect(src).toContain('<p class="ri-expr"><MathText :text="m.expression" :locale="locale" display /></p>')
    }
    expect(read('../src/components/QuestionCard.vue')).toContain('<MathText :text="question.expression" :locale="locale" display />')
  })
})
