/**
 * Cycle 30 — the Venn figure (docs/API.md "Figures" → `venn`): 2 or 3 circles in the universal
 * rectangle, region texts where the API keys them (set names concatenated, "" = outside), the asked
 * region as "?", shaded regions clipped to exactly that region and hatched (never colour alone),
 * light/dark palettes, and a description with parity (what is drawn, never the answer) in five
 * languages; the optional wall of the fence rect.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { figureModel, toFigure, VENN, VENN_REGIONS, vennLines, vennRegionKey } from '@/utils/figure'
import { describeFigure } from '@/utils/figureSpeech'
import FigureView from '@/components/FigureView.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const TWO = { type: 'venn', sets: ['A', 'B'], regions: { A: '7', AB: '3', B: '?', '': '5' }, shaded: [] }
const THREE = { type: 'venn', sets: ['A', 'B', 'C'], regions: { A: '?', AB: '4', AC: '2', ABC: '1', B: '6', BC: '3', C: '5', '': '8' } }
const SHADED = { type: 'venn', sets: ['A', 'B'], regions: {}, shaded: ['A', 'AB'] }

describe('venn: data', () => {
  it('API region keys (set names in sets order, "" outside) become our keys', () => {
    expect(vennRegionKey('A', ['A', 'B'])).toBe('a')
    expect(vennRegionKey('AB', ['A', 'B'])).toBe('ab')
    expect(vennRegionKey('', ['A', 'B'])).toBe('none')
    expect(vennRegionKey('BC', ['A', 'B', 'C'])).toBe('bc')
    expect(vennRegionKey('ABC', ['A', 'B', 'C'])).toBe('abc')
    expect(vennRegionKey('AA', ['A', 'B'])).toBeNull()
    expect(vennRegionKey('C', ['A', 'B'])).toBeNull()
    const f = toFigure(TWO)!
    expect(f).toEqual({ type: 'venn', sets: ['A', 'B'], universe: 'U', regions: { a: '7', ab: '3', b: '?', none: '5' }, shaded: [] })
    expect(toFigure(SHADED)).toMatchObject({ shaded: ['a', 'ab'] })
    expect(toFigure({ type: 'venn', sets: ['A'] })).toBeNull()
    expect(toFigure({ type: 'venn', sets: ['A', 'A'] })).toBeNull()
  })

  it('every region text sits inside its own region and no other (2 and 3 sets)', () => {
    for (const n of [2, 3] as const) {
      const G = VENN[n]
      for (const key of VENN_REGIONS[n]) {
        const [x, y] = G.spots[key]!
        const inside = G.centres.map(([cx, cy]) => Math.hypot(x - cx, y - cy) < G.R - 8)
        const outside = G.centres.map(([cx, cy]) => Math.hypot(x - cx, y - cy) > G.R + 8)
        const want = key === 'none' ? [] : [...key].map((c) => 'abc'.indexOf(c))
        G.centres.forEach((_, i) => expect(want.includes(i) ? inside[i] : outside[i], `${n} ${key} circle ${i}`).toBe(true))
        expect(Math.abs(x) < G.box.hw && y > G.box.top && y < G.box.bottom).toBe(true)
      }
      // the names are outside every circle, inside the rectangle
      for (const [x, y] of G.names) {
        for (const [cx, cy] of G.centres) expect(Math.hypot(x - cx, y - cy)).toBeGreaterThan(G.R + 6)
        expect(Math.abs(x) < G.box.hw && y > G.box.top && y < G.box.bottom).toBe(true)
      }
    }
  })

  it('model: the rectangle labelled U, the circles, names, texts; "?" marked as the unknown; nothing cut off', () => {
    const m = figureModel(TWO)!
    expect(m.type).toBe('venn')
    expect(m.paths.filter((p) => p.cls.startsWith('venn-c'))).toHaveLength(2)
    expect(m.labels.map((l) => l.text)).toEqual(['U', 'A', 'B', '7', '3', '?', '5'])
    expect(m.labels.find((l) => l.text === '?')!.cls).toContain('lbl-x')
    expect(m.venn!.outlines).toHaveLength(3)
    const [vx, vy, vw, vh] = m.viewBox.split(' ').map(Number)
    for (const l of m.labels) expect(l.x > vx && l.x < vx + vw && l.y > vy && l.y < vy + vh).toBe(true)
    expect(figureModel(THREE)!.labels.filter((l) => l.cls === 'lbl')).toHaveLength(7)
    // a long list of elements breaks after its commas
    expect(vennLines('1, 3, 5, 7, 9')).toEqual(['1, 3,', '5, 7,', '9'])
    expect(vennLines('12')).toEqual(['12'])
  })
})

describe('venn: drawing', () => {
  it('shaded regions: clipped to their circles, masked out of the others, filled and hatched', () => {
    const w = mount(FigureView, { props: { figure: SHADED, locale: 'en' }, global: { plugins: [i18n] } })
    const groups = w.findAll('g.venn-shaded')
    expect(groups.map((g) => g.attributes('data-region'))).toEqual(['a', 'ab'])
    // only A: inside circle 0, masked out of circle 1
    const onlyA = groups[0]
    expect(onlyA.findAll('[clip-path]')).toHaveLength(1)
    const maskId = onlyA.get('[mask]').attributes('mask')!.match(/#([^)]+)/)![1]
    const mask = w.get(`mask#${maskId}`)
    expect(mask.findAll('circle')).toHaveLength(1)
    // A and B: inside both circles, nothing masked out
    expect(groups[1].findAll('[clip-path]')).toHaveLength(2)
    expect(groups[1].find('.venn-shade').exists()).toBe(true)
    expect(groups[1].find('rect[fill^="url(#"]').exists()).toBe(true)
    expect(w.html()).not.toContain('style=')
    w.unmount()
  })

  it('light and dark palettes', () => {
    const css = read('../src/components/FigureView.vue')
    expect(css).toMatch(/--fig-venn-0:[^;]+;[\s\S]*:root\[data-theme='dark'\] \.fig \{[\s\S]*--fig-venn-0/)
    expect(css).toContain('.venn-hatch {')
  })
})

describe('venn: description (parity: as drawn, never the answer)', () => {
  it('names the sets, every written region and the asked one, in five languages', () => {
    expect(describeFigure(TWO, 'en')).toBe(
      'Venn diagram of A and B: the rectangle is the universal set U, only A: 7, A and B: 3, only B: question mark, outside both: 5.',
    )
    expect(describeFigure(THREE, 'en')).toContain('only A: question mark, only B: 6, only C: 5, A and B only: 4, A and C only: 2, B and C only: 3, all three: 1, outside all three: 8')
    expect(describeFigure(SHADED, 'en')).toBe('Venn diagram of A and B: the rectangle is the universal set U, shaded: only A, A and B.')
    expect(describeFigure(THREE, 'en')).toContain('Venn diagram of A, B and C')
    for (const l of LOCALES) {
      const d = describeFigure(TWO, l)
      expect(d.length, l).toBeGreaterThan(40)
      expect(d, l).not.toContain('{')
      expect(d, l).not.toContain('?')
    }
    expect(describeFigure(TWO, 'es')).toContain('solo A: 7')
  })
})

describe('fence rect with a wall (cycle 29 carry-over)', () => {
  const RECT = { type: 'rect', w: 40, h: 20, labels: { w: '40 − 2x', h: 'x' }, wall: 'top' }
  it('the wall side is a thick line with hatching outside the field; labels stay clear', () => {
    const m = figureModel(RECT)!
    const wall = m.paths.find((p) => p.cls === 'wall')!
    expect(wall).toBeDefined()
    // top side: y = 0 from x = 0 to the width
    expect(wall.d).toMatch(/^M 0 0 L [\d.]+ 0$/)
    const hatch = m.paths.find((p) => p.cls === 'wall-hatch')!
    const ys = hatch.d.match(/-?\d+(?:\.\d+)?/g)!.map(Number).filter((_, i) => i % 2 === 1)
    expect(Math.min(...ys)).toBeLessThan(0)
    expect(Math.max(...ys)).toBeLessThanOrEqual(0)
    expect(figureModel({ ...RECT, wall: undefined })!.paths.some((p) => p.cls === 'wall')).toBe(false)
    expect(toFigure({ ...RECT, wall: 'diagonal' })).not.toHaveProperty('wall')
    // the viewBox includes the hatching
    expect(Number(m.viewBox.split(' ')[1])).toBeLessThan(Math.min(...ys))
  })
  it('said in the description, five languages', () => {
    expect(describeFigure(RECT, 'en')).toContain('one side is a wall')
    for (const l of LOCALES) expect(describeFigure(RECT, l)).not.toBe(describeFigure({ ...RECT, wall: undefined }, l))
  })
})
