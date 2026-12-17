/**
 * Cycle 38 — printable worksheets: the query helpers, the preview (questions in their paper forms,
 * answer key), the answer-key toggle, "New questions" (a call without seed, the new seed in the
 * URL), the count, the teachers' sheet language, the print classes, the entry points (lesson,
 * teacher assignments) and the i18n of the new texts in five languages.
 */
import { readFileSync } from 'node:fs'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { useAuthStore } from '@/stores/auth'
import { paperForm, parseCount, parseLang, parseSeed, worksheetQuery, answerSpace, expressionOnFigure } from '@/utils/worksheet'
import { emojiKey } from '@/utils/emojiNames'
import WorksheetQuestion from '@/components/WorksheetQuestion.vue'
import WorksheetView from '@/views/WorksheetView.vue'
import LessonView from '@/views/LessonView.vue'
import { mockMatchMedia, user, type Call } from './helpers'
import { L, worksheet, worksheetQuestions } from './fixtures/worksheet'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const SRC = {
  view: read('../src/views/WorksheetView.vue'),
  question: read('../src/components/WorksheetQuestion.vue'),
  classView: read('../src/views/ClassView.vue'),
}
const Dummy = defineComponent({ template: '<div />' })
const App = defineComponent({ template: '<RouterView />' })

describe('worksheet query helpers', () => {
  it('count is 10 or 20, anything else 10', () => {
    expect(parseCount('20')).toBe(20)
    expect(parseCount(['20'])).toBe(20)
    for (const v of ['10', '15', '', undefined, null, 'abc', '200']) expect(parseCount(v)).toBe(10)
  })
  it('seed: 1–16 letters or digits, uppercased; junk is ignored', () => {
    expect(parseSeed('k7p2qx')).toBe('K7P2QX')
    expect(parseSeed(' AB12 ')).toBe('AB12')
    for (const v of ['', undefined, 'a-b', 'x'.repeat(17), '<script>', 'ñ']) expect(parseSeed(v)).toBeNull()
  })
  it('lang: one of the five locales or null', () => {
    expect(parseLang('ca')).toBe('ca')
    expect(parseLang('fr')).toBeNull()
    expect(parseLang(undefined)).toBeNull()
  })
  it('query only carries what is set', () => {
    expect(worksheetQuery({ count: 10 })).toEqual({ count: '10' })
    expect(worksheetQuery({ count: 20, seed: 'AB', lang: 'eu' })).toEqual({ count: '20', seed: 'AB', lang: 'eu' })
  })
  it('paper form: the API format, or an answer line when unknown or its data is missing', () => {
    const qs = worksheetQuestions()
    expect(qs.map(paperForm)).toEqual(['write', 'write', 'write', 'choice', 'choice', 'match', 'order', 'number_line', 'matrix', 'write'])
    expect(paperForm({ ...qs[3], choices: [] })).toBe('write')
    expect(paperForm({ ...qs[5], match: null })).toBe('write')
    expect(paperForm({ ...qs[7], number_line: { min: '1', max: '0', step: '1', labels: [] } })).toBe('write')
    expect(paperForm({ ...qs[8], matrix: { rows: 0, cols: 2 } })).toBe('write')
    expect(paperForm({ ...qs[9], format: 'slider' })).toBe('write')
    expect(qs.slice(0, 3).map(answerSpace)).toEqual(['line', 'time', 'point'])
  })
})

describe('worksheet paper fixes (cycle 38 QA)', () => {
  const tri = { type: 'triangle', points: [[0, 0], [10, 0], [4, 5]], right_angle: 'C', labels: {}, angles: { A: '50°', B: '?' } }
  it('an expression that only repeats the figure is left out; anything else stays', () => {
    const on = (expression: string, figure: unknown) => expressionOnFigure({ expression, figure: figure as never })
    expect(on('?', { type: 'clock', hour: 2, minute: 35 })).toBe(true)
    expect(on('∠A = 50°, ∠C = 90°, ∠B = ?', tri)).toBe(true)
    expect(on('∠A = 2x, ∠B = x, ∠C = 6x, x = ?', { type: 'triangle', angles: { A: '2x', B: 'x', C: '6x' } })).toBe(true)
    expect(on('BC = CA, ∠B = 27°, ∠C = ?', { type: 'triangle', angles: { B: '27°', C: '?' }, equal_sides: ['BC', 'CA'] })).toBe(true)
    expect(on('∠A = 23°, ∠C = 126°, ∠CBD = ?', { type: 'triangle', angles: { A: '23°', C: '126°' }, exterior: { at: 'B', label: '?' } })).toBe(true)
    expect(on('x = ?', { type: 'angles', kind: 'vertical', known: [80], unknown: 'x' })).toBe(true)
    expect(on('x = ?', { type: 'triangle', labels: { AB: '12 cm', BC: 'x' } })).toBe(true)
    // not carried: a value the drawing does not show, the perimeter, coordinates, chart sums, no figure
    expect(on('∠A = 60°, ∠C = 90°, ∠B = ?', tri)).toBe(false)
    expect(on('P = ?', { type: 'rect', w: 3, h: 4 })).toBe(false)
    expect(on('A(2, 4), B(6, 7) → AB = ?', { type: 'graph' })).toBe(false)
    expect(on('🐱 − 🐶 = ?', { type: 'bar_chart' })).toBe(false)
    expect(on('?', null)).toBe(false)
  })
  it('emoji key: names in the sheet language, the figure names first, in order of appearance', () => {
    expect(emojiKey(['1 🔴, 2 🟦 → P(🟦) = ?'], 'es')).toEqual([{ emoji: '🔴', name: 'círculo rojo' }, { emoji: '🟦', name: 'cuadrado azul' }])
    expect(emojiKey(['🐱 − 🐶 = ?'], 'ca', { '🐶': { ca: 'gos petit' } })).toEqual([{ emoji: '🐱', name: 'gat' }, { emoji: '🐶', name: 'gos petit' }])
    expect(emojiKey(['3 + 4 = ?'], 'en')).toEqual([])
  })
  it('a question with emoji prints the key; a redundant expression is not printed', () => {
    const base = worksheetQuestions()[9]
    const w = mount(WorksheetQuestion, {
      props: { locale: 'en', question: { ...base, prompt: L('What is the probability that it is 🟦?'), expression: '1 🔴, 2 🟦 → P(🟦) = ?' } },
      global: { plugins: [i18n] },
    })
    expect(w.find('[data-testid="ws-legend"]').text()).toMatch(/🔴\s*red circle\s*🟦\s*blue square/)
    expect(w.find('.ws-expr').exists()).toBe(true)
    w.unmount()
    const t = mount(WorksheetQuestion, {
      props: { locale: 'en', question: { ...base, expression: '∠A = 50°, ∠C = 90°, ∠B = ?', figure: tri as never } },
      global: { plugins: [i18n] },
    })
    expect(t.find('.ws-expr').exists()).toBe(false)
    expect(t.find('.ws-prompt').text()).toBe('Work it out')
    expect(t.classes()).toContain('ws-has-fig')
    expect(t.find('[data-testid="ws-legend"]').exists()).toBe(false)
    t.unmount()
  })
})

// ---------------------------------------------------------------- the preview
let mounted: VueWrapper | null = null
let router: Router
let calls: Call[] = []
beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  mounted?.unmount()
  mounted = null
  vi.unstubAllGlobals()
  document.documentElement.classList.remove('ws-print-page')
})

/** The fake API: no seed → a fresh one per call (S1, S2, …); with a seed → that sheet. */
async function open(path: string, opts: { teacher?: boolean; status?: number } = {}) {
  let n = 0
  calls = []
  const fetchMock = vi.fn(async (url: string) => {
    const path = url.replace(/^\/api/, '')
    calls.push({ method: 'GET', path, body: undefined })
    if (/^\/skills\/5\/lesson$/.test(path)) return new Response(JSON.stringify({ skill_id: 5, title: L('Lesson'), intro: L('i'), steps: [], example: { prompt: L('Work it out'), expression: 'x = ?', figure: null, steps: [], answer: '5' }, tips: [], common_mistakes: [] }))
    if (path === '/curriculum') return new Response(JSON.stringify({ worlds: [] }))
    const m = /^\/skills\/(\d+)\/worksheet\?(.*)$/.exec(path)
    if (!m) return new Response('{}', { status: 200 })
    if (opts.status) return new Response(JSON.stringify({ error: 'forbidden', message: 'locked' }), { status: opts.status })
    const q = new URLSearchParams(m[2])
    const count = Number(q.get('count'))
    const seed = q.get('seed') || `S${++n}`
    const qs = worksheetQuestions()
    const questions = count === 20 ? [...qs, ...qs.map((x) => ({ ...x, number: x.number + 10 }))] : qs
    return new Response(JSON.stringify(worksheet({ seed, count, questions })))
  })
  vi.stubGlobal('fetch', fetchMock)
  const pinia = createPinia()
  setActivePinia(pinia)
  router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: LessonView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
      { path: '/worksheet/:skillId(\\d+)', name: 'worksheet', component: WorksheetView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
    ],
  })
  router.push(path)
  await router.isReady()
  useAuthStore().setUser(user({ is_teacher: !!opts.teacher }) as never)
  mounted = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  await flushPromises()
  return mounted
}
const sheetCalls = () => calls.filter((c) => c.path.includes('/worksheet'))

describe('worksheet preview', () => {
  it('loads 10 questions without a seed, then writes the server seed into the URL (no second call)', async () => {
    const w = await open('/worksheet/5')
    expect(sheetCalls().map((c) => c.path)).toEqual(['/skills/5/worksheet?count=10'])
    expect(router.currentRoute.value.query).toEqual({ count: '10', seed: 'S1' })
    expect(w.find('[data-testid="ws-seed"]').text()).toBe('S1')
    expect(w.find('h1').text()).toBe('Worksheet: Mixed practice')
    expect(w.find('#ws-title').text()).toBe('Mixed practice')
    expect(w.findAll('[data-testid="ws-question"]')).toHaveLength(10)
    // the footer carries the seed code
    expect(w.findAll('.ws-foot').map((f) => f.text())).toEqual(['MathClass · seed code S1', 'MathClass · seed code S1'])
    // name, date and class lines; the API's instructions
    expect(w.find('.ws-fields').text()).toMatch(/Name:.*Date:.*Class:/)
    expect(w.find('.ws-instructions').text()).toContain('Show your working')
  })

  it('a link with a seed and count reprints that sheet', async () => {
    await open('/worksheet/5?count=20&seed=ab12')
    expect(sheetCalls().map((c) => c.path)).toEqual(['/skills/5/worksheet?count=20&seed=AB12'])
    expect(mounted!.findAll('[data-testid="ws-question"]')).toHaveLength(20)
  })

  it('draws every paper form: figure in black and white, lettered choices, match boxes, order slots, number line, matrix grid, answer lines', async () => {
    const w = await open('/worksheet/5?seed=X1')
    const q = w.findAll('[data-testid="ws-question"]')
    expect(q[0].find('[data-testid="figure"]').classes()).toContain('fig-paper')
    expect(q[0].find('.ws-answer').exists()).toBe(true)
    expect(q[1].find('.ws-answer').attributes('data-space')).toBe('time')
    expect(q[2].find('.ws-answer').attributes('data-space')).toBe('point')
    // labelled choice: the label (True / False), lettered A, B
    const tf = q[3].findAll('.ws-choice')
    expect(tf.map((c) => c.find('.ws-letter').text())).toEqual(['A', 'B'])
    expect(tf[0].text()).toContain('True')
    expect(q[3].find('.ws-instr').text()).toBe('Circle the letter of the right answer.')
    expect(q[4].findAll('.ws-choice')).toHaveLength(3)
    expect(q[5].findAll('.ws-match-left li').map((li) => li.find('.ws-num').text())).toEqual(['1', '2', '3'])
    expect(q[5].findAll('.ws-match-left .ws-box')).toHaveLength(3)
    expect(q[5].findAll('.ws-match-right .ws-letter').map((x) => x.text())).toEqual(['A', 'B', 'C'])
    expect(q[6].findAll('.ws-order-slots .ws-box')).toHaveLength(3)
    expect(q[6].findAll('.ws-rel').map((x) => x.text())).toEqual(['<', '<'])
    expect(q[7].find('.nl-track').exists()).toBe(true)
    expect(q[7].find('.sr-only').text()).toBe('Number line from 0 to 1')
    expect(q[8].findAll('.ws-cell')).toHaveLength(4)
    // only `write` questions get an answer line: the others are answered on their own form
    expect(q.map((x) => x.find('.ws-answer').exists())).toEqual([true, true, true, false, false, false, false, false, false, true])
    // nothing on the sheet is a control: it is paper
    expect(w.find('[data-testid="ws-paper"]').findAll('input, button, select, textarea')).toHaveLength(0)
    // an ordered list of questions, numbered from the API
    const list = w.find('[data-testid="ws-questions"]')
    expect(list.element.tagName).toBe('OL')
    expect(q.map((x) => x.attributes('value'))).toEqual(['1', '2', '3', '4', '5', '6', '7', '8', '9', '10'])
  })

  it('answer key: letters for choice / match / order, the answer otherwise, and the working', async () => {
    const w = await open('/worksheet/5?seed=X1')
    const items = w.findAll('[data-testid="ws-key-item"]')
    expect(items).toHaveLength(10)
    expect(items[0].text()).toContain('70')
    expect(items[0].find('.ws-working').text()).toContain('180')
    expect(items[1].text()).toContain('3:05')
    expect(items[3].find('.ws-key-letters').text()).toBe('A')
    expect(items[3].text()).toContain('True')
    expect(items[4].find('.ws-key-letters').text()).toBe('A')
    expect(items[5].find('.ws-key-letters').text()).toBe('1 → C, 2 → A, 3 → B')
    expect(items[6].find('.ws-key-letters').text()).toBe('C < B < A')
    expect(items[7].text()).toContain('3')
  })

  it('the key is one column when the working is long or has a matrix, two otherwise', async () => {
    const w = await open('/worksheet/5?seed=X1')
    // the fixture's matrix question (9) answers with a matrix
    expect(w.find('[data-testid="ws-key-list"]').classes()).toContain('one-col')
  })

  it('"Include answer key" is on by default and hides the key when off', async () => {
    const w = await open('/worksheet/5?seed=X1')
    const box = w.find<HTMLInputElement>('[data-testid="ws-key-toggle"]')
    expect(box.element.checked).toBe(true)
    expect(w.find('[data-testid="ws-key"]').exists()).toBe(true)
    await box.setValue(false)
    expect(w.find('[data-testid="ws-key"]').exists()).toBe(false)
    expect(w.findAll('[data-testid="ws-question"]')).toHaveLength(10)
    await box.setValue(true)
    expect(w.find('[data-testid="ws-key"]').exists()).toBe(true)
  })

  it('"New questions" asks without a seed and puts the new seed in the URL', async () => {
    const w = await open('/worksheet/5?count=10&seed=OLD1')
    expect(w.find('[data-testid="ws-seed"]').text()).toBe('OLD1')
    await w.find('[data-testid="ws-new"]').trigger('click')
    await flushPromises()
    await flushPromises()
    expect(sheetCalls().map((c) => c.path)).toEqual(['/skills/5/worksheet?count=10&seed=OLD1', '/skills/5/worksheet?count=10'])
    expect(router.currentRoute.value.query.seed).toBe('S1')
    expect(w.find('[data-testid="ws-seed"]').text()).toBe('S1')
    expect(w.find('.ws-foot').text()).toContain('S1')
  })

  it('the count select reloads with 20 questions (same seed)', async () => {
    const w = await open('/worksheet/5?seed=AB')
    await w.find('[data-testid="ws-count"]').setValue('20')
    await flushPromises()
    await flushPromises()
    expect(sheetCalls().at(-1)!.path).toBe('/skills/5/worksheet?count=20&seed=AB')
    expect(w.findAll('[data-testid="ws-question"]')).toHaveLength(20)
  })

  it('Print calls window.print()', async () => {
    const print = vi.fn()
    vi.stubGlobal('print', print)
    const w = await open('/worksheet/5?seed=AB')
    await w.find('[data-testid="ws-print"]').trigger('click')
    expect(print).toHaveBeenCalledTimes(1)
  })

  it('print classes: the page marks <html>, the options are screen-only, the key starts its own page', async () => {
    const w = await open('/worksheet/5?seed=AB')
    expect(document.documentElement.classList.contains('ws-print-page')).toBe(true)
    expect(w.find('[data-testid="ws-controls"]').classes()).toContain('ws-no-print')
    expect(w.find('[data-testid="ws-key"]').classes()).toContain('ws-key')
    expect(w.findAll('[data-testid="ws-question"]').every((q) => q.classes().includes('ws-q'))).toBe(true)
    // the print stylesheet hides the app chrome and breaks before the key
    const css = SRC.view + SRC.question
    expect(css).toMatch(/@media print/)
    expect(css).toMatch(/html\.ws-print-page \.header/)
    expect(css).toMatch(/\.ws-key\s*\{[^}]*break-before:\s*page/)
    expect(css).toMatch(/html\.ws-print-page \.ws-no-print/)
    expect(css).toMatch(/background:\s*#fff !important/)
    expect(css).toMatch(/\.ws-q[^{]*\{[^}]*break-inside:\s*avoid/)
    mounted!.unmount()
    mounted = null
    expect(document.documentElement.classList.contains('ws-print-page')).toBe(false)
  })

  it('a locked skill shows the locked message (no sheet)', async () => {
    const w = await open('/worksheet/5', { status: 403 })
    expect(w.find('[data-testid="ws-locked"]').text()).toContain('still locked')
    expect(w.find('[data-testid="ws-paper"]').exists()).toBe(false)
  })

  it('the sheet follows the UI language; only teachers get the sheet-language picker', async () => {
    applyLocale('es')
    let w = await open('/worksheet/5?seed=AB&lang=en')
    expect(w.find('[data-testid="ws-lang"]').exists()).toBe(false)
    expect(w.find('#ws-title').text()).toBe('Práctica mixta')
    expect(w.find('.ws-fields').text()).toContain('Nombre')
    mounted!.unmount()
    w = await open('/worksheet/5?seed=AB', { teacher: true })
    const pick = w.find('[data-testid="ws-lang"]')
    expect(pick.exists()).toBe(true)
    await pick.setValue('en')
    await flushPromises()
    expect(router.currentRoute.value.query.lang).toBe('en')
    expect(w.find('#ws-title').text()).toBe('Mixed practice')
    expect(w.find('.ws-fields').text()).toContain('Name')
    expect(w.find('[data-testid="ws-paper"]').attributes('lang')).toBe('en')
    // the controls stay in the app's language
    expect(w.find('h1').text()).toBe('Ficha: Práctica mixta')
    // no new request: every language is in the payload
    expect(sheetCalls()).toHaveLength(1)
  })
})

describe('worksheet entry points', () => {
  it('the lesson page links to the worksheet', async () => {
    const w = await open('/lesson/5')
    const a = w.find('[data-testid="lesson-worksheet"]')
    expect(a.attributes('href')).toBe('/worksheet/5')
    expect(a.text()).toContain('Print worksheet')
  })

  it('teachers print from each assignment of a skill in the class view', () => {
    const src = SRC.classView
    expect(src).toMatch(/v-if="a\.skill_id"[\s\S]{0,80}\/worksheet\/\$\{a\.skill_id\}/)
    expect(src).toContain("t('worksheet.openFor'")
  })
})

describe('worksheet i18n', () => {
  const ALL = { en, es, eu, ca, gl }
  it('every worksheet text exists, non-empty, in all five languages', () => {
    const keys = Object.keys(en.worksheet).sort()
    expect(keys.length).toBeGreaterThan(20)
    for (const [name, loc] of Object.entries(ALL)) {
      expect(Object.keys(loc.worksheet).sort(), name).toEqual(keys)
      for (const k of keys) expect(String((loc.worksheet as Record<string, string>)[k]).trim(), `${name}.${k}`).not.toBe('')
    }
  })
  it('placeholders match English; Catalan uses ’, never a straight apostrophe', () => {
    const ph = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort().join()
    for (const loc of [es, eu, ca, gl]) {
      for (const [k, v] of Object.entries(en.worksheet)) expect(ph((loc.worksheet as Record<string, string>)[k]), k).toBe(ph(v))
    }
    for (const v of Object.values(ca.worksheet)) expect(v).not.toContain("'")
    expect(ca.worksheet.loading).toContain('’')
  })
  it('ca and gl are translations, not Spanish copies', () => {
    const same = (loc: Record<string, string>) => Object.entries(loc).filter(([k, v]) => (es.worksheet as Record<string, string>)[k] === v).length
    expect(same(ca.worksheet)).toBeLessThanOrEqual(2)
    expect(same(gl.worksheet)).toBeLessThan(Object.keys(es.worksheet).length / 2)
  })
})
