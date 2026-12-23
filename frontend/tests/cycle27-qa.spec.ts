/// <reference types="node" />
/**
 * Cycle 27 QA fixes (world 13): long equation choices are never clipped (grid drops to wider cells /
 * one per row), circles touching the window edge keep their stroke, tick numbers have a halo.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { i18n } from '@/i18n'
import { charCells, choicesLayout, layoutExpression, textWidth } from '@/utils/math'
import { circleRuns, figureModel } from '@/utils/figure'
import QuestionCard from '@/components/QuestionCard.vue'

const read = (p: string) => readFileSync(resolve(__dirname, '..', p), 'utf8')
const EQ = '(x + 4)² + (y − 2)² = 16'

describe('equation choices are never clipped', () => {
  // measured in Chromium (weight 900 number font): the whole choice is 10.0em wide
  it('the width estimate is not below the measured width (cell 0.64em)', () => {
    const css = read('src/components/MathText.vue')
    const cell = Number(css.match(/var\(--m-w\) \* ([\d.]+)\)/)![1])
    const w = layoutExpression(EQ).width
    expect(Math.ceil(w / 2) * 2 * cell).toBeGreaterThanOrEqual(10.0)
    expect(charCells(' ')).toBeLessThanOrEqual(0.5)
    expect(textWidth(EQ)).toBeGreaterThan(15)
  })
  it('short choices keep the normal grid, long equations get wide cells or a row each', () => {
    expect(choicesLayout(['12', '7', '0,75', '−3'])).toBe('short')
    expect(choicesLayout(['x² + y² = 9', 'y = 2x + 1'])).toBe('wide')
    expect(choicesLayout([EQ, '(x − 4)² + (y + 2)² = 16'])).toBe('long')
  })
  it('QuestionCard puts the layout class on the choices', () => {
    const q = (choices: string[]) => ({ kind: 'choice', prompt: { en: 'p', es: 'p', eu: 'p', ca: 'p', gl: 'p' }, expression: '', choices }) as never
    const m = (choices: string[]) => mount(QuestionCard, { props: { question: q(choices), feedback: null, submitting: false } as never, global: { plugins: [i18n] } })
    expect(m([EQ, '(x − 4)² + (y + 2)² = 16']).find('.choices').classes()).toContain('choices-long')
    expect(m(['1', '2', '3']).find('.choices').classes()).toContain('choices-short')
    const css = read('src/components/QuestionCard.vue')
    expect(css).toMatch(/\.choices\.choices-long \{[^}]*grid-template-columns: 1fr/)
    expect(css).toMatch(/\.choices\.choices-wide \{[^}]*minmax\(min\(100%, 210px\)/)
  })
  // the practice screen had its own choices markup until cycle 42 (QA re-check: it was still clipped there)
  it('the practice screen uses the same wide/long choices layout', () => {
    expect(read('src/views/PracticeView.vue')).toMatch(/<QuestionCard\s/)
    const src = read('src/components/QuestionCard.vue')
    expect(src).toMatch(/class="choices" :class="choicesClass"/)
    expect(src).toMatch(/choicesLayout\(choices\.value/)
    expect(src).toMatch(/\.choices\.choices-long \{[^}]*grid-template-columns: 1fr/)
    expect(src).toMatch(/\.choices\.choices-wide \{[^}]*minmax\(min\(100%, 210px\)/)
  })
})

describe('graph polish', () => {
  it('the circle clip window is padded: a circle touching the edge keeps its stroke', () => {
    const f = { type: 'graph', x_range: [-5, 5], y_range: [-5, 5], x_step: 1, y_step: 1, points: [], circles: [{ cx: 0, cy: 0, r: 5 }] }
    const m = figureModel(f)!
    const d = m.paths.find((p) => p.cls === 'gcircle')!.d
    expect(d).toMatch(/Z/) // whole circle, one closed run
    // an arc cut by the edge extends past it by the pad
    const runs = circleRuns({ cx: 0, cy: 0, r: 5 }, [-3, 8], [-8, 8], 0.1)
    expect(Math.min(...runs.flat().map((p) => p[0]))).toBeCloseTo(-3.1, 6)
    const mm = figureModel({ ...f, x_range: [-3, 8], y_range: [-8, 8] })!
    const { x0, kx } = mm.frame!
    const xs = (mm.paths.find((p) => p.cls === 'gcircle')!.d.match(/-?\d+(\.\d+)?/g) ?? []).map(Number).filter((_, i) => i % 2 === 0)
    expect(Math.min(...xs)).toBeLessThan(x0 - 1)
    expect(kx).toBeGreaterThan(0)
  })
  it('tick numbers have a halo painted under the glyphs', () => {
    const css = read('src/components/FigureView.vue')
    expect(css).toMatch(/\.lbl-tick \{[^}]*stroke-width: 5px/)
    expect(css).toMatch(/\.lbl-tick \{[^}]*paint-order: stroke/)
  })
})
