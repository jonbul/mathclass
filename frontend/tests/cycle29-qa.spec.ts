/**
 * Cycle 29 QA — QA of world 15: long optimisation expressions break after the ", " before the domain
 * (never clipped at 360/390), scenery clears node labels by the sprite's real reach and is wholly in or
 * wholly out of a phone map at EVERY width from 340 to 430px, and `1/√(2x + 1)` / `√(2x + 1)/2` are
 * drawn and read as fractions.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import { layoutExpression, parseMath, spokenMath } from '@/utils/math'
import { MAP_SCENES } from '@/utils/worlds'
import { croppedOnPhone, DECOR_CLEAR, PHONE_WIDTHS, protectedBoxes, sceneLayout, SPRITE_REACH } from '@/utils/scenery'
import MathText from '@/components/MathText.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')

describe('Cycle 29 QA: long expressions break at top-level commas', () => {
  it('P(x) = …, 0 < x < 10 → x = ? has the domain on its own piece', () => {
    const L = layoutExpression('P(x) = −x^3 + 15x^2 − 48x + 10, 0 < x < 10 → x = ?')
    expect(L.stacked).toBe(false)
    expect(L.lines.map((l) => l.text)).toEqual(['P(x) = −x^3 + 15x^2 − 48x + 10,', '0 < x < 10', '→ x = ?'])
  })
  it('V(x) = x(24 − 2x)(9 − 2x), 0 < x < 4.5 → V = ?', () => {
    const L = layoutExpression('V(x) = x(24 − 2x)(9 − 2x), 0 < x < 4.5 → V = ?')
    expect(L.lines).toHaveLength(3)
    expect(L.lines[1].text).toBe('0 < x < 4.5')
  })
  it('commas inside brackets stay put; the width is that of the widest piece', () => {
    expect(layoutExpression('A(1, 2) → B = ?').lines.map((l) => l.text)).toEqual(['A(1, 2)', '→ B = ?'])
    const L = layoutExpression('f(x) = x^2 + 3x + 10, 0 < x < 10')
    expect(L.width).toBeLessThan(32)
  })
  it('renders every piece as a wrapping unit, with a scroll-cue background', () => {
    const w = mount(MathText, { props: { text: 'P(x) = −x^3 + 15x^2 − 48x + 10, 0 < x < 10 → x = ?', display: true }, global: { plugins: [i18n] } })
    expect(w.findAll('.m-line')).toHaveLength(3)
    expect(w.text()).toContain('0 < x < 10')
    expect(read('../src/components/MathText.vue')).toMatch(/\.m-expr-box \{[^}]*local[^}]*scroll/s)
  })
  it('both question copies show the expression through MathText display', () => {
    for (const f of ['../src/components/QuestionCard.vue', '../src/views/PracticeView.vue']) expect(read(f), f).toMatch(/<MathText[^>]*display/)
  })
})

describe('Cycle 29 QA: scenery', () => {
  it('sprites clear nodes, buttons and labels by their real reach', () => {
    for (const scene of MAP_SCENES) {
      for (const count of [4, 5, 6, 8]) {
        const boxes = protectedBoxes(count)
        for (const d of sceneLayout(scene, count).decor) {
          for (const b of boxes) {
            const hit = d.x + DECOR_CLEAR > b[0] && d.x - DECOR_CLEAR < b[2] && d.y + DECOR_CLEAR > b[1] && d.y - DECOR_CLEAR < b[3]
            expect(hit, `${scene}/${count} ${d.kind} @${d.x},${d.y}`).toBe(false)
          }
        }
      }
    }
  })
  it('wholly in or wholly out of the map at every viewport width 340–430, both edges', () => {
    const bad: string[] = []
    for (const scene of MAP_SCENES) {
      for (const count of [4, 5, 6, 8]) {
        for (const d of sceneLayout(scene, count).decor) {
          for (let w = PHONE_WIDTHS[0]; w <= PHONE_WIDTHS[1]; w += 2) {
            const half = (w - 38) / 2
            const [a, b] = [300 - half, 300 + half]
            const l = d.x - SPRITE_REACH
            const r = d.x + SPRITE_REACH
            if (!((l >= a && r <= b) || r <= a || l >= b)) bad.push(`${scene}/${count} ${d.kind} @${d.x} at ${w}px`)
          }
        }
      }
    }
    expect(bad).toEqual([])
    expect(croppedOnPhone(130)).toBe(true)
    expect(croppedOnPhone(470)).toBe(true)
  }, 30000)
  it('a phone still sees scenery', () => {
    for (const scene of ['city', 'harbour', 'summit', 'delta'] as const) {
      const vis = sceneLayout(scene, 5).decor.filter((d) => d.x - SPRITE_REACH >= 149 && d.x + SPRITE_REACH <= 451)
      expect(vis.length, scene).toBeGreaterThanOrEqual(5)
    }
  })
})

describe('Cycle 29 QA: roots over / under a number are fractions', () => {
  it('parses 1/√(2x + 1) and √(2x + 1)/2', () => {
    expect(parseMath('1/√(2x + 1)')).toEqual([{ type: 'frac', num: '1', den: '√(2x + 1)' }])
    expect(parseMath('√(2x + 1)/2')).toEqual([{ type: 'frac', num: '√(2x + 1)', den: '2' }])
    expect(parseMath('3/√x')).toEqual([{ type: 'frac', num: '3', den: '√x' }])
  })
  it('is read as "over", not "slash"', () => {
    const t = (k: string, p?: Record<string, unknown>) => (i18n.global as any).t(k, p ?? {})
    for (const s of ['1/√(2x + 1)', '√(2x + 1)/2']) expect(spokenMath(s, t)).not.toMatch(/slash|\//)
  })
})
