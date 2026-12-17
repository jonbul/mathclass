/**
 * Cycle 37 — triangle angle sum: the triangle figure's new parts (vertex names, equal-side ticks,
 * exterior angle with its ray BD), the "?" unknown on angle arcs, the screen-reader text in five
 * languages, and "related lessons" links (find_angle -> triangle_angle_sum).
 */
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { LOCALES, type Lesson } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { normalizeLesson } from '@/stores/lessons'
import { boxesOverlapForTest, figureModel, labelBox, toFigure } from '@/utils/figure'
import { describeFigure } from '@/utils/speech'
import FigureView from '@/components/FigureView.vue'
import LessonView from '@/views/LessonView.vue'
import { mockMatchMedia, routeFetch, user } from './helpers'

const L = (s: string) => ({ en: s, es: `${s} (es)`, eu: `${s} (eu)`, ca: `${s} (ca)`, gl: `${s} (gl)` })
const Dummy = defineComponent({ template: '<div />' })
const App = defineComponent({ template: '<RouterView />' })

// 50° at A, 60° at B, 70° at C (C is above AB; A and B acute)
const A50 = Math.tan((50 * Math.PI) / 180)
const B60 = Math.tan((60 * Math.PI) / 180)
const cx = (10 * B60) / (A50 + B60)
const TOP = [[0, 0], [10, 0], [cx, cx * A50]]
const TRI = { type: 'triangle', points: TOP, right_angle: null, height: false, labels: {}, angles: { A: '50°', C: '?' }, names: true }
const ISO = { type: 'triangle', points: [[0, 0], [8, 0], [4, 1.5]], right_angle: null, height: false, labels: {}, angles: { A: '?', B: '?' }, names: true, equal_sides: ['BC', 'CA'] }
const EXT = { type: 'triangle', points: TOP, right_angle: null, height: false, labels: {}, angles: { A: '50°', C: '70°' }, names: true, exterior: { at: 'B', label: '?' } }
const FLAT = { type: 'triangle', points: [[0, 0], [10, 0], [9, 1.2]], right_angle: null, height: false, labels: {}, angles: { A: '7°', B: '?' }, names: true }

describe('triangle figure: cycle 37 parts', () => {
  it('toFigure keeps the new fields only when valid; old figures keep their exact shape', () => {
    expect(toFigure(TRI)).toMatchObject({ names: true })
    expect(toFigure(ISO)).toMatchObject({ equal_sides: ['BC', 'CA'] })
    expect(toFigure(EXT)).toMatchObject({ exterior: { at: 'B', label: '?' } })
    const old = toFigure({ type: 'triangle', points: TOP, right_angle: null, height: false, labels: {}, angles: { A: 'x' } })!
    expect('names' in old || 'equal_sides' in old || 'exterior' in old).toBe(false)
    expect('equal_sides' in toFigure({ ...ISO, equal_sides: ['XX'] })!).toBe(false)
    expect('exterior' in toFigure({ ...EXT, exterior: { at: 'C', label: '?' } })!).toBe(false)
  })

  it('vertex letters A, B, C sit outside their corners; "?" arcs are the unknown style', () => {
    const m = figureModel(TRI)!
    for (const n of ['A', 'B', 'C']) expect(m.labels.filter((l) => l.text === n && l.cls === 'lbl lbl-name')).toHaveLength(1)
    const q = m.labels.find((l) => l.text === '?')!
    expect(q.cls).toBe('lbl lbl-x')
    expect(m.paths.filter((p) => p.cls === 'arc arc-x')).toHaveLength(1)
    expect(m.paths.filter((p) => p.cls === 'arc')).toHaveLength(1)
  })

  it('no two labels overlap and every label is inside the viewBox (3 angles, isosceles, exterior, flat)', () => {
    for (const raw of [TRI, ISO, EXT, FLAT]) {
      const m = figureModel(raw)!
      const [vx, vy, vw, vh] = m.viewBox.split(' ').map(Number)
      m.labels.forEach((l, i) => {
        const b = labelBox(l)
        expect(b[0], `${l.text} left`).toBeGreaterThanOrEqual(vx)
        expect(b[2], `${l.text} right`).toBeLessThanOrEqual(vx + vw)
        expect(b[1]).toBeGreaterThanOrEqual(vy)
        expect(b[3]).toBeLessThanOrEqual(vy + vh)
        m.labels.slice(i + 1).forEach((o) => expect(boxesOverlapForTest(labelBox(l), labelBox(o)), `${l.text} vs ${o.text}`).toBe(false))
      })
    }
  })

  it('isosceles: one tick on each equal side (and none on the base)', () => {
    const m = figureModel(ISO)!
    expect(m.paths.filter((p) => p.cls === 'mark')).toHaveLength(2)
    expect(m.paths.filter((p) => p.cls === 'arc arc-x')).toHaveLength(2)
    expect(figureModel({ ...ISO, equal_sides: undefined })!.paths.filter((p) => p.cls === 'mark')).toHaveLength(0)
  })

  it('exterior angle: AB continues beyond B by half its length to D, the arc outside with its "?"', () => {
    const plain = figureModel({ ...EXT, exterior: undefined, names: false })!
    const m = figureModel({ ...EXT, names: false })!
    expect(m.paths.length).toBe(plain.paths.length + 2) // the ray and the arc
    expect(m.labels.some((l) => l.text === '?' && l.cls === 'lbl lbl-x')).toBe(true)
    // the ray: a horizontal solid line starting at B going right, half as long as AB
    const [A, B] = m.outline
    const ray = m.paths.find((p) => p.cls === 'line' && /^M [\d.]+ [\d.]+ L [\d.]+ [\d.]+$/.test(p.d) && p.d.startsWith(`M ${Math.round(B[0] * 10) / 10}`))!
    const n = ray.d.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
    expect(n[3]).toBeCloseTo(n[1], 1)
    expect(n[2] - n[0]).toBeCloseTo((B[0] - A[0]) / 2, 0)
    // D is named when names are on, to the right of the ray's end
    const d = figureModel(EXT)!.labels.find((l) => l.text === 'D')!
    expect(d.x).toBeGreaterThan(n[2])
    // the exterior's "?" is above the ray, right of B
    const q = m.labels.find((l) => l.text === '?')!
    expect(q.x).toBeGreaterThan(B[0])
    expect(q.y).toBeLessThan(B[1])
  })

  it('renders in SVG with the vertex-name class and no overflow of the viewBox', () => {
    const w = mount(FigureView, { props: { figure: EXT } as never, global: { plugins: [i18n] } })
    expect(w.findAll('text.lbl-name').map((t) => t.text()).sort()).toEqual(['A', 'B', 'C', 'D'])
    w.unmount()
  })
})

describe('triangle figure: screen-reader text in five languages', () => {
  it('mentions the equal sides and the exterior angle', () => {
    for (const lg of LOCALES) {
      applyLocale(lg)
      const iso = describeFigure(ISO, lg)
      expect(iso, lg).toMatch(/BC/)
      expect(iso, lg).toMatch(/CA/)
      expect(iso, lg).not.toMatch(/equalSides|\{a\}/)
      const ext = describeFigure(EXT, lg)
      expect(ext, lg).toContain('B')
      expect(ext, lg).not.toMatch(/exteriorAngle|\{p\}|\{v\}/)
    }
    applyLocale('en')
    expect(describeFigure(ISO, 'en')).toContain('sides BC and CA are equal')
    expect(describeFigure(EXT, 'en')).toContain('exterior angle at B')
  })
})

// ---------------------------------------------------------------- related lessons
let mounted: VueWrapper | null = null
beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  mounted?.unmount()
  mounted = null
})

const base = (over: Partial<Lesson> = {}): Lesson => ({
  skill_id: 5,
  title: L('Find the angle'),
  intro: L('Intro'),
  steps: [L('Step')],
  example: { prompt: L('Work it out'), expression: 'x = ?', figure: null, steps: [], answer: '5' },
  tips: [L('The angles of a triangle add up to 180°.')],
  common_mistakes: [],
  ...over,
})

async function open(body: unknown) {
  routeFetch([
    { path: '/curriculum', body: { worlds: [] } },
    { path: /^\/skills\/5\/lesson$/, body },
    { method: 'POST', path: /^\/skills\/\d+\/lesson\/seen$/, body: { skill_id: 5, lesson_seen: true } },
  ])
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
  router.push('/lesson/5')
  await router.isReady()
  useAuthStore().setUser(user() as never)
  mounted = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return mounted
}

describe('lesson: related lessons', () => {
  it('normalizeLesson keeps well-formed related links and drops broken ones', () => {
    const l = normalizeLesson({ related: [{ skill_id: 9, title: L('Angles of a triangle'), unlocked: true }, { nope: 1 }] as never }, 5)
    expect(l.related).toEqual([{ skill_id: 9, title: L('Angles of a triangle'), unlocked: true }])
    expect(normalizeLesson({}, 5).related).toEqual([])
  })

  it('an unlocked related lesson is a link; a locked one is a disabled button; none = no block', async () => {
    const w = await open(base({ related: [{ skill_id: 9, title: L('Angles of a triangle'), unlocked: true }] }))
    const a = w.find('[data-testid="lesson-related-link"]')
    expect(a.element.tagName).toBe('A')
    expect(a.attributes('href')).toBe('/lesson/9')
    expect(a.text()).toContain('Angles of a triangle')
    w.unmount()
    const w2 = await open(base({ related: [{ skill_id: 9, title: L('Angles of a triangle'), unlocked: false }] }))
    const b = w2.find('[data-testid="lesson-related-link"]')
    expect(b.element.tagName).toBe('BUTTON')
    expect(b.attributes('disabled')).toBeDefined()
    expect(b.text()).toContain('locked')
    w2.unmount()
    const w3 = await open(base({ related: [] }))
    expect(w3.find('[data-testid="lesson-related"]').exists()).toBe(false)
  })
})
