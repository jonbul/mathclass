/**
 * Cycle 26 — more skills in existing worlds: the analogue `clock` figure, typed answers for a time
 * (`h:mm`), an amount of euros and a point `(x, y)`, and the "skills" content-update notice.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { clockAngles, CLOCK, COINS, dial, figureModel, inPolygon, toFigure, type Pt } from '@/utils/figure'
import { describeFigure } from '@/utils/figureSpeech'
import { editAnswer, hintExample, inputHintKey, inputMode, keypadLayout, negativesPossible, sanitizeAnswer, TYPED_KEY } from '@/utils/answer'
import { updateTarget } from '@/utils/contentUpdates'
import FigureView from '@/components/FigureView.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import type { Question } from '@/api/types'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'

const ALL = { en, es, eu, ca, gl }
const mountFig = (figure: unknown, locale = 'en') => mount(FigureView, { props: { figure, locale: locale as never }, global: { plugins: [i18n] } })
/** End point of a hand path "M x0 y0 L x1 y1" (the tip). */
const tip = (d: string): [number, number] => {
  const n = d.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
  return [n[2], n[3]]
}
/** Angle of a point clockwise from 12 o'clock, degrees 0–360. */
const clockDeg = ([x, y]: [number, number]) => ((Math.atan2(x, -y) * 180) / Math.PI + 360) % 360

describe('clock figure: parsing', () => {
  it('reads hour and minute; a 24-hour or 0 hour is shown on the 12-hour face', () => {
    expect(toFigure({ type: 'clock', hour: 3, minute: 25 })).toEqual({ type: 'clock', hour: 3, minute: 25 })
    expect(toFigure({ type: 'clock', hour: 15, minute: 0 })).toEqual({ type: 'clock', hour: 3, minute: 0 })
    expect(toFigure({ type: 'clock', hour: 0, minute: 5 })).toEqual({ type: 'clock', hour: 12, minute: 5 })
    expect(toFigure({ type: 'clock', hours: 7, minutes: 40, extra: 1 })).toEqual({ type: 'clock', hour: 7, minute: 40 })
  })
  it('impossible times draw nothing', () => {
    for (const bad of [{ hour: 3, minute: 60 }, { hour: -1, minute: 0 }, { hour: 2.5, minute: 0 }, { minute: 4 }, { hour: '3', minute: 0 }])
      expect(figureModel({ type: 'clock', ...bad }), JSON.stringify(bad)).toBeNull()
  })
})

describe('clock figure: an accurate face', () => {
  it('hour hand moves on between the numbers; minute hand 6° per minute', () => {
    expect(clockAngles({ hour: 3, minute: 0 })).toEqual({ hour: 90, minute: 0 })
    expect(clockAngles({ hour: 3, minute: 30 })).toEqual({ hour: 105, minute: 180 })
    expect(clockAngles({ hour: 12, minute: 45 })).toEqual({ hour: 22.5, minute: 270 })
    expect(clockAngles({ hour: 9, minute: 59 })).toEqual({ hour: 299.5, minute: 354 })
  })
  it('the drawn hands point where they should; the hour hand is shorter and wider', () => {
    for (const [h, m] of [[3, 25], [10, 10], [12, 0], [6, 37], [11, 58]]) {
      const model = figureModel({ type: 'clock', hour: h, minute: m })!
      const hp = model.paths.find((p) => p.cls.includes('hand-hour'))!
      const mp = model.paths.find((p) => p.cls.includes('hand-minute'))!
      const a = clockAngles({ hour: h, minute: m })
      const dh = Math.abs(((clockDeg(tip(hp.d)) - a.hour + 540) % 360) - 180)
      const dm = Math.abs(((clockDeg(tip(mp.d)) - a.minute + 540) % 360) - 180)
      expect(dh, `${h}:${m} hour`).toBeLessThan(0.6)
      expect(dm, `${h}:${m} minute`).toBeLessThan(0.6)
      expect(Math.hypot(...tip(hp.d))).toBeLessThan(Math.hypot(...tip(mp.d)) * 0.7)
    }
  })
  it('12 numbers in place (12 at the top, 3 on the right, 6 at the bottom) and 60 minute marks', () => {
    const model = figureModel({ type: 'clock', hour: 4, minute: 0 })!
    const nums = model.labels.filter((l) => l.cls.includes('lbl-clock'))
    expect(nums.map((l) => l.text)).toEqual(['1', '2', '3', '4', '5', '6', '7', '8', '9', '10', '11', '12'])
    const at = (n: string) => nums.find((l) => l.text === n)!
    expect(at('12').y).toBeLessThan(-50)
    expect(Math.abs(at('12').x)).toBeLessThan(0.5)
    expect(at('3').x).toBeGreaterThan(50)
    expect(at('6').y).toBeGreaterThan(50)
    const ticks = model.paths.filter((p) => p.cls.includes('clock-tick'))
    expect(ticks.map((p) => p.d.split('M').length - 1).reduce((a, b) => a + b, 0)).toBe(60)
    expect(dial(90, 10).map((v) => Math.round(v) + 0)).toEqual([10, 0])
  })
  it('fits a 390px screen and keeps every number inside the face', () => {
    const model = figureModel({ type: 'clock', hour: 8, minute: 20 })!
    expect(model.width).toBeLessThanOrEqual(340)
    expect(model.width).toBeGreaterThanOrEqual(150)
    for (const l of model.labels) expect(Math.hypot(l.x, l.y)).toBeLessThan(CLOCK.R - 12)
  })
  it('renders as one labelled image; the numbers are hidden from screen readers; theme colours via classes', () => {
    const w = mountFig({ type: 'clock', hour: 3, minute: 25 })
    const svg = w.get('svg')
    expect(svg.attributes('role')).toBe('img')
    expect(svg.attributes('aria-label')).toContain('Clock')
    expect(w.findAll('text').every((x) => x.attributes('aria-hidden') === 'true')).toBe(true)
    expect(w.get('[data-testid="figure"]').attributes('data-type')).toBe('clock')
    expect(w.html()).not.toMatch(/style=/)
    w.unmount()
  })
})

describe('clock figure: description says where the hands point, never the time', () => {
  it('on a number, between numbers, small marks past a number', () => {
    expect(describeFigure({ type: 'clock', hour: 3, minute: 25 }, 'en')).toBe(
      'Clock: numbers 1 to 12 and minute marks, the short hour hand is between 3 and 4, the long minute hand points at 5.',
    )
    expect(describeFigure({ type: 'clock', hour: 12, minute: 0 }, 'en')).toContain('the short hour hand points at 12, the long minute hand points at 12')
    expect(describeFigure({ type: 'clock', hour: 12, minute: 58 }, 'en')).toContain('between 12 and 1, the long minute hand is 3 small marks past 11')
    expect(describeFigure({ type: 'clock', hour: 7, minute: 1 }, 'en')).toContain('is 1 small mark past 12')
  })
  it('no digital time in any language (reading it is the task)', () => {
    for (const loc of LOCALES) {
      const d = describeFigure({ type: 'clock', hour: 3, minute: 25 }, loc)
      expect(d, loc).not.toMatch(/3:25|25 min|figure\.|\{/)
      expect(d, loc).toMatch(/\b5\b/)
    }
  })
  it('messages in five languages; Catalan with ’', () => {
    for (const [name, l] of Object.entries(ALL))
      for (const k of ['clock', 'clockFace', 'hourHandAt', 'hourHandBetween', 'minuteHandAt', 'minuteHandPast1', 'minuteHandPast'] as const)
        expect((l.figure as Record<string, string>)[k], `${name} ${k}`).toBeTruthy()
    expect(JSON.stringify(ca.figure) + JSON.stringify(ca.practice)).not.toMatch(/\w'\w/)
  })
})

describe('coins figure', () => {
  const FIG = { type: 'coins', items: [500, 200, 50, 20, 20, 5] }
  it('valid euro values only (cents), 1 to 12 items', () => {
    expect(toFigure(FIG)).toEqual({ type: 'coins', items: [500, 200, 50, 20, 20, 5] })
    for (const bad of [[], [3], [25], [10000], ['50'], Array(13).fill(1)]) expect(figureModel({ type: 'coins', items: bad }), JSON.stringify(bad)).toBeNull()
  })
  it('each item prints its own value, never the total; notes are rectangles, coins circles, bigger coins bigger', () => {
    const m = figureModel(FIG)!
    expect(m.labels.map((l) => l.text)).toEqual(['5 €', '2 €', '50 c', '20 c', '20 c', '5 c'])
    expect(m.labels.some((l) => /7[.,]95|795/.test(l.text))).toBe(false)
    expect(m.paths.filter((p) => p.cls.startsWith('note ')).length).toBe(1)
    expect(m.paths.filter((p) => p.cls.startsWith('coin ')).length).toBe(5)
    expect(COINS.R[200]).toBeGreaterThan(COINS.R[1])
    expect(COINS.R[50]).toBeGreaterThan(COINS.R[10])
    // 1 € / 2 € coins are two-coloured
    expect(m.paths.filter((p) => p.cls === 'coin-core').length).toBe(1)
  })
  it('wraps into rows so it fits a 390px screen; labels localized (decimal comma never needed)', () => {
    const many = figureModel({ type: 'coins', items: [5000, 2000, 1000, 500, 200, 100, 50, 20, 10, 5] }, 'es')!
    expect(many.width).toBeLessThanOrEqual(COINS.ROW_W + 10)
    expect(many.height).toBeGreaterThan(2 * COINS.NOTE_H)
    // items never overlap
    const boxes = many.labels.map((l) => [l.x, l.y])
    for (let i = 0; i < boxes.length; i++) for (let j = i + 1; j < boxes.length; j++) expect(Math.hypot(boxes[i][0] - boxes[j][0], boxes[i][1] - boxes[j][1])).toBeGreaterThan(20)
  })
  it('description lists the items grouped, never the total, in five languages', () => {
    expect(describeFigure(FIG, 'en')).toBe('Coins and notes: 1 note of 5 euros, 1 coin of 2 euros, 1 coin of 50 cents, 2 coins of 20 cents, 1 coin of 5 cents.')
    expect(describeFigure({ type: 'coins', items: [100, 1] }, 'es')).toBe('Monedas y billetes: 1 moneda de 1 euro, 1 moneda de 1 céntimo.')
    for (const loc of LOCALES) {
      const d = describeFigure(FIG, loc)
      expect(d, loc).not.toMatch(/7[.,]95|795|figure\.|\{/)
    }
  })
  it('renders without inline styles, one labelled image', () => {
    const w = mountFig(FIG, 'ca')
    expect(w.get('svg').attributes('aria-label')).toContain('Monedes i bitllets')
    expect(w.html()).not.toMatch(/style=/)
    w.unmount()
  })
})

describe('transformations grid (graph with polygons and lines)', () => {
  const TRI = {
    type: 'graph', x_range: [-6, 6], y_range: [-6, 6], x_step: 1, y_step: 1, points: [],
    polygons: [{ points: [{ x: 1, y: 1, label: 'A' }, { x: 4, y: 1, label: 'B' }, { x: 1, y: 3, label: 'C' }] }],
    lines: [{ kind: 'vertical', at: -2, label: 'x = −2' }],
  }
  const PT = { type: 'graph', x_range: [-5, 5], y_range: [-4, 6], x_step: 1, y_step: 1, points: [{ x: 2, y: -3, label: 'A' }], lines: [{ kind: 'horizontal', at: 1, label: 'y = 1' }] }
  it('parses polygons and lines; bad entries are skipped, not fatal', () => {
    const f = toFigure({ ...TRI, lines: [...TRI.lines, { kind: 'diagonal', at: 1 }, { kind: 'horizontal', at: 99 }], polygons: [...TRI.polygons, { points: [{ x: 1 }] }] }) as never as { shapes: unknown[]; lines: unknown[] }
    expect(f.shapes).toEqual([{ points: [[1, 1], [4, 1], [1, 3]], labels: ['A', 'B', 'C'] }])
    expect(f.lines).toEqual([{ x: -2, label: 'x = −2' }])
  })
  it('square cells; the triangle and the mirror line where they belong', () => {
    const m = figureModel(TRI)!
    const { x0, y0, kx, ky } = m.frame!
    expect(kx).toBeCloseTo(ky, 6)
    const tri = m.paths.find((p) => p.cls === 'shape')!
    const nums = tri.d.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
    const data = [0, 2, 4].map((i) => [Math.round(((nums[i] - x0) / kx) * 10) / 10, Math.round(((y0 - nums[i + 1]) / ky) * 10) / 10])
    expect(data).toEqual([[1, 1], [4, 1], [1, 3]])
    const mirror = m.paths.find((p) => p.cls === 'mirror')!
    const mx = mirror.d.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
    expect(Math.round((mx[0] - x0) / kx)).toBe(-2)
    expect(mx[0]).toBe(mx[2])
    expect(m.width).toBeLessThanOrEqual(340)
  })
  it('corner names are written outside the triangle, next to their corner; the line is labelled', () => {
    const m = figureModel(TRI)!
    const { x0, y0, kx, ky } = m.frame!
    const S = (x: number, y: number): Pt => [x0 + kx * x, y0 - ky * y]
    const outline = [S(1, 1), S(4, 1), S(1, 3)]
    for (const [name, x, y] of [['A', 1, 1], ['B', 4, 1], ['C', 1, 3]] as const) {
      const l = m.labels.find((q) => q.text === name)!
      expect(l, name).toBeTruthy()
      const c = S(x, y)
      expect(Math.hypot(l.x - c[0], l.y - c[1]), name).toBeLessThan(45)
      expect(inPolygon(outline, [l.x, l.y]), name).toBe(false)
    }
    expect(m.labels.some((q) => q.text === 'x = −2' && q.cls.includes('lbl-line'))).toBe(true)
  })
  it('a single named point A with a mirror line y = 1', () => {
    const m = figureModel(PT)!
    expect(m.labels.some((q) => q.text === 'A')).toBe(true)
    expect(m.paths.filter((p) => p.cls === 'mirror').length).toBe(1)
    expect(m.frame!.kx).toBeCloseTo(m.frame!.ky, 6)
  })
  it('description: the window, named points with their coordinates, the triangle corners, the line; never an image', () => {
    expect(describeFigure(PT, 'en')).toBe('Coordinate graph: x from minus 5 to 5, y from minus 4 to 6, marked points A (2, minus 3), a dashed line y equals 1.')
    const d = describeFigure(TRI, 'en')
    expect(d).toContain('a triangle with corners A (1, 1), B (4, 1), C (1, 3)')
    expect(d).toContain('a dashed line x equals minus 2')
    expect(d).not.toMatch(/′/)
    for (const loc of LOCALES) expect(describeFigure(TRI, loc), loc).not.toMatch(/figure\.|\{/)
  })
  it('older graphs are unchanged: no square cells forced, no mirror or shape paths', () => {
    const old = figureModel({ type: 'graph', x_range: [-2, 6], y_range: [-2, 8], x_step: 1, y_step: 2, poly: [3, -4, 1], points: [{ x: 3, y: 0, label: '(3, 0)' }] })!
    expect(old.paths.some((p) => p.cls === 'mirror' || p.cls === 'shape')).toBe(false)
    expect(old.frame!.kx).not.toBeCloseTo(old.frame!.ky, 3)
  })
})

describe('typed answers: time, euro amounts, points', () => {
  it('time h:mm: digits and the colon', () => {
    const { keys, backSpan } = keypadLayout({ input: 'time', decimal: ',', negatives: true })
    expect(keys).toContain(':')
    for (const k of ['-', ',', '.', '/']) expect(keys).not.toContain(k)
    expect((keys.length + backSpan) % 3).toBe(0)
    expect(inputHintKey('time', false)).toBe('practice.hintTime')
    expect(inputMode('time', false)).toBe('numeric')
    expect(sanitizeAnswer('3:05')).toBe('3:05')
  })
  it('euro amounts are decimals: the locale separator, both typed, a hint with 2 decimals', () => {
    const es = keypadLayout({ input: 'decimal', decimal: ',', negatives: negativesPossible('addition_subtraction', '5 € − 3,50 € = ?', 'money_change') })
    expect(es.keys).toContain(',')
    expect(es.keys).not.toContain('-')
    expect(sanitizeAnswer('3,50')).toBe('3,50')
    expect(sanitizeAnswer('3.50 €')).toBe('3.50 ')
    expect(hintExample('decimal', ',', 'money_change')).toBe('3,50')
    expect(hintExample('decimal', '.', 'measurement_units')).toBe('3.5')
    expect(inputHintKey('decimal', false, 'money_change')).toBe('practice.hintMoney')
    expect(inputHintKey('decimal', false, 'measurement_units')).toBe('practice.hintDecimal')
  })
  it('sequences may be negative: minus on the keypad', () => {
    expect(negativesPossible('algebra_1', '2, 5, 8, 11, ?', 'sequences')).toBe(true)
    expect(negativesPossible('multiplication_division', '?', 'time_clock')).toBe(false)
  })
  it('point (x, y): brackets, comma and minus on the keypad and the keyboard', () => {
    const { keys, backSpan } = keypadLayout({ input: 'point', decimal: ',', negatives: false })
    for (const k of ['(', ')', ',', '-']) expect(keys).toContain(k)
    expect((keys.length + backSpan) % 3).toBe(0)
    expect(sanitizeAnswer('(3, −2)')).toBe('(3, -2)')
    expect(sanitizeAnswer('(1; 4)')).toBe('(1; 4)')
    for (const k of ['(', ')', ';']) expect(TYPED_KEY.test(k)).toBe(true)
    let v = { value: '', caret: 0 }
    for (const k of ['(', '3', ',', '-', '2', ')']) v = editAnswer(v.value, v.caret, v.caret, k)
    expect(v.value).toBe('(3,-2)')
    expect(inputHintKey('point', false)).toBe('practice.hintPoint')
    expect(inputMode('point', false)).toBe('text')
  })
  it('hints in five languages', () => {
    for (const [name, l] of Object.entries(ALL)) {
      for (const k of ['hintTime', 'hintMoney', 'hintPoint'] as const) expect((l.practice as unknown as Record<string, string>)[k], `${name} ${k}`).toBeTruthy()
      expect(l.practice.hintMoney, name).toContain('{example}')
      expect(l.practice.hintTime, name).toContain('h:mm')
      expect(l.practice.hintPoint, name).toContain('(x, y)')
    }
  })
})

describe('QuestionCard (exam, daily, duel) with the new inputs', () => {
  const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
  const q = (input: string, expression: string): Question =>
    ({ id: 'q', index: 0, kind: 'numeric', prompt: L('p'), expression, choices: null, input, figure: null }) as unknown as Question
  const card = (question: Question, skillKey?: string) =>
    mount(QuestionCard, { props: { question, feedback: null, submitting: false, negatives: false, active: true, skillKey }, global: { plugins: [i18n] }, attachTo: document.body })
  it('a point is typed with brackets, comma and minus from the keyboard and sent as typed', async () => {
    const w = card(q('point', 'A(2, 3) → A′ = ?'))
    expect(w.get('.hint').text()).toBe('Write the point as (x, y), e.g. (3, −2)')
    for (const key of ['(', '3', ',', '-', '2', ')']) window.dispatchEvent(new KeyboardEvent('keydown', { key }))
    await w.vm.$nextTick()
    expect((w.get('input.answer-input').element as HTMLInputElement).value).toBe('(3,-2)')
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' }))
    expect(w.emitted('submit')![0]).toEqual(['(3,-2)'])
    w.unmount()
  })
  it('a time h:mm; a euro amount gets its own hint with 2 decimals', () => {
    const t = card(q('time', '3:40 + 25 min = ?'))
    expect(t.get('.hint').text()).toBe('Write the time as h:mm, e.g. 3:05')
    t.unmount()
    const m = card(q('decimal', '5.00 € − 3.65 € = ?'), 'money_change')
    expect(m.get('.hint').text()).toBe('Write the amount in euros, e.g. 3.50')
    m.unmount()
  })
})

describe('"skills" content update over several worlds', () => {
  const worlds = [
    { id: 2, key: 'addition_subtraction', skills: [{ id: 10, key: 'add_within_100' }, { id: 90, key: 'time_clock' }, { id: 91, key: 'money_change' }] },
    { id: 4, key: 'fractions_decimals', skills: [{ id: 20, key: 'x' }, { id: 92, key: 'measurement_units' }] },
    { id: 7, key: 'algebra_1', skills: [{ id: 30, key: 'y' }, { id: 94, key: 'sequences' }] },
    { id: 8, key: 'geometry', skills: [{ id: 40, key: 'z' }, { id: 93, key: 'transformations' }] },
  ]
  const keys = ['time_clock', 'money_change', 'measurement_units', 'transformations', 'sequences']
  const upd = (o: object) => ({ id: '2026-12-extra-skills', date: '2026-12-20', kind: 'skills' as const, world_key: null, skill_keys: keys, title: 't', body: 'b', ...o })
  it('"Take me there" goes to the first new skill on the map, whatever world_key says', () => {
    expect(updateTarget(upd({}), worlds)).toEqual({ worldId: 2, skillId: 90 })
    expect(updateTarget(upd({ world_key: 'geometry' }), worlds)).toEqual({ worldId: 2, skillId: 90 })
    expect(updateTarget(upd({ skill_keys: ['sequences', 'transformations'] }), worlds)).toEqual({ worldId: 7, skillId: 94 })
    // skills not on the map (older build): the world, if any
    expect(updateTarget(upd({ world_key: 'geometry', skill_keys: ['future'] }), worlds)).toEqual({ worldId: 8, skillId: null })
  })
})
