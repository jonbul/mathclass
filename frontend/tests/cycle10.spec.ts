/// <reference types="node" />
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { MAP, MAP_SCENES, WORLD_THEMES, nodeCol, nodeX, nodeY, worldScene, worldTheme } from '@/utils/worlds'
import { MOTIFS, RULER, gearPath, protractorTicks, rulerMarks, sceneLayout } from '@/utils/scenery'
import { keypadLayout, negativesPossible, inputMode, inputHintKey } from '@/utils/answer'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const SHIFT = (MAP.SCENE_W - MAP.COL_W) / 2

// ---------------------------------------------------------------- themed maps for worlds 7–8
describe('worlds 7–8: themes and scenes', () => {
  it('algebra is a puzzle workshop, geometry a builder\'s town; each with its own colour and icon', () => {
    expect(worldScene('algebra_1')).toBe('workshop')
    expect(worldScene('geometry')).toBe('builder')
    expect(worldTheme('algebra_1', 0)).toEqual({ name: 'plum', icon: 'x' })
    expect(worldTheme('geometry', 0)).toEqual({ name: 'ochre', icon: '△' })
    const keys = ['numbers', 'addition_subtraction', 'multiplication_division', 'fractions_decimals', 'percent_ratio', 'integers_powers', 'algebra_1', 'geometry']
    const themes = keys.map((k, i) => worldTheme(k, i))
    expect(new Set(themes.map((t) => t.name)).size).toBe(8)
    expect(new Set(themes.map((t) => t.icon)).size).toBe(8)
    expect(new Set(keys.map(worldScene)).size).toBe(8)
    expect(WORLD_THEMES).toHaveLength(12)
    // still generic for anything unknown
    expect(worldScene('world_12')).toBe('generic')
  })

  it.each(['workshop', 'builder'] as const)('%s: deterministic layout with its own motifs', (scene) => {
    expect(MAP_SCENES).toContain(scene)
    const a = sceneLayout(scene, 6)
    expect(sceneLayout(scene, 6)).toEqual(a)
    expect(a.decor.length).toBeGreaterThanOrEqual(24)
    for (const d of a.decor) expect(MOTIFS[scene]).toContain(d.kind)
    expect(new Set(a.decor.map((d) => d.kind)).size).toBeGreaterThanOrEqual(5)
  })

  it.each(['workshop', 'builder'] as const)('%s: every motif is actually drawn (no empty groups)', (scene) => {
    const w = mount(WorldScenery, { props: { scene, count: 6 } })
    for (const kind of new Set(MOTIFS[scene])) {
      const g = w.findAll(`g.m-${kind}`)
      expect(g.length, kind).toBeGreaterThan(0)
      expect(g[0].element.children.length, kind).toBeGreaterThan(0)
    }
    expect(w.html()).not.toContain('style=')
    expect(w.element.querySelectorAll('*').length).toBeLessThan(600)
    w.unmount()
  })

  it.each(['workshop', 'builder'] as const)('%s banner is drawn and decorative', (scene) => {
    const b = mount(WorldBanner, { props: { scene } })
    const svg = b.find('svg')
    expect(svg.classes()).toContain(`bn-${scene}`)
    expect(svg.attributes('aria-hidden')).toBe('true')
    // more than the shared sky / sun / moon
    expect(svg.element.querySelectorAll('*').length).toBeGreaterThan(30)
    expect(b.html()).not.toContain('style=')
    b.unmount()
  })

  it('light and dark palettes exist for the new scenes, banners and world colours', () => {
    const sc = read('../src/components/WorldScenery.vue')
    const bn = read('../src/components/WorldBanner.vue')
    const lv = read('../src/views/LearnView.vue')
    for (const s of ['workshop', 'builder']) {
      expect(sc).toMatch(new RegExp(`\\n\\.sc-${s} \\{`))
      expect(sc).toContain(`:root[data-theme='dark'] .sc-${s} {`)
      expect(bn).toMatch(new RegExp(`\\n\\.bn-${s} \\{`))
      expect(bn).toContain(`:root[data-theme='dark'] .bn-${s} {`)
      expect(lv).toMatch(new RegExp(`\\n\\.scene-${s} \\{`))
      expect(lv).toContain(`:root[data-theme='dark'] .scene-${s} {`)
    }
    for (const t of ['plum', 'ochre']) {
      expect(lv).toMatch(new RegExp(`\\n\\.theme-${t} \\{`))
      expect(lv).toContain(`:root[data-theme='dark'] .theme-${t} {`)
    }
    // the gears only turn when motion is allowed
    const css = sc.slice(sc.indexOf('<style'))
    expect(css.slice(0, css.indexOf('@media (prefers-reduced-motion: no-preference)'))).not.toMatch(/animation:/)
  })

  it('gear and protractor helpers make single closed / tick paths', () => {
    const g = gearPath(8, 14, 10)
    expect(g.startsWith('M ')).toBe(true)
    expect(g.endsWith(' Z')).toBe(true)
    expect(g.split(' L ').length).toBe(8 * 4)
    const t = protractorTicks(22)
    expect(t.match(/M /g)).toHaveLength(13) // 0°, 15°, … 180°
  })
})

// ---------------------------------------------------------------- cycle-9 leftovers
describe('cycle-9 leftovers', () => {
  it('world badge is not clipped: the header only clips sideways', () => {
    const lv = read('../src/views/LearnView.vue')
    const head = lv.match(/\n\.world-head \{([^}]*)\}/)![1]
    expect(head).not.toMatch(/overflow:\s*hidden/)
    expect(head).toMatch(/overflow-y:\s*visible/)
    expect(head).toMatch(/overflow-x:\s*clip/)
    // the badge still rises into the banner
    expect(lv.match(/\n\.world-badge \{([^}]*)\}/)![1]).toMatch(/margin-top:\s*-/)
  })

  it('world 6 depth ruler labels stay clear of node labels and inside a 390px card', () => {
    // 390px viewport − 2×16px page padding − 2×3px border = 352px of visible scene, centred.
    const visibleLeft = MAP.SCENE_W / 2 - 352 / 2
    // Leftmost node column (col 3): its label (≤150px wide, centred on the node) starts here.
    const i3 = [0, 1, 2, 3].find((i) => nodeCol(i) === 3)!
    const labelLeft = SHIFT + nodeX(i3) - 75
    const textRight = RULER.x + RULER.labelDx
    const textLeft = textRight - RULER.labelW
    expect(textRight).toBeLessThan(labelLeft - 8)
    expect(textLeft).toBeGreaterThanOrEqual(visibleLeft)
    // the tick stays left of the labels too
    expect(RULER.x + 4).toBeLessThan(labelLeft)
    // and the component draws it that way (text-anchor end, left of the line)
    const sc = read('../src/components/WorldScenery.vue')
    expect(sc).toMatch(/\.t-ruler \{[^}]*text-anchor:\s*end/)
    const w = mount(WorldScenery, { props: { scene: 'mountain', count: 6 } })
    const ruler = w.find('g.ruler')
    expect(ruler.attributes('transform')).toBe(`translate(${RULER.x} 0)`)
    const texts = ruler.findAll('text')
    expect(texts.length).toBeGreaterThan(3)
    for (const t of texts) {
      expect(Number(t.attributes('x'))).toBe(RULER.labelDx)
      expect(t.classes()).toContain('t-ruler')
    }
    w.unmount()
  })

  it('ruler marks: every 75px around sea level, signed, inside the map', () => {
    const marks = rulerMarks(421, 916)
    expect(marks.map((m) => m.label)).toEqual(['+3', '+2', '+1', '0', '−1', '−2', '−3'])
    expect(marks.map((m) => m.y)).toEqual([196, 271, 346, 421, 496, 571, 646])
    expect(rulerMarks(null, 900)).toEqual([])
    expect(rulerMarks(40, 200).map((m) => m.label)).toEqual(['0', '−1'])
    expect(nodeY(0)).toBe(MAP.TOP)
  })
})

// ---------------------------------------------------------------- keypad for worlds 7–8
describe('keypad for worlds 7–8', () => {
  it('algebra (world 7): the minus key is always there (solutions can be negative)', () => {
    expect(negativesPossible('algebra_1', '2x + 3 = 11')).toBe(true)
    expect(keypadLayout({ input: 'integer', decimal: ',', negatives: negativesPossible('algebra_1', 'x + 7 = 12') }).keys).toContain('-')
    const frac = keypadLayout({ input: 'fraction', decimal: '.', negatives: negativesPossible('algebra_1', '3x = 2') }).keys
    expect(frac).toEqual(expect.arrayContaining(['-', '/']))
    expect(inputMode('integer', true)).toBe('text')
    expect(inputHintKey('integer', true)).toBe('practice.hintNegative')
  })

  it('geometry (world 8): decimal key for decimal answers, no minus (lengths, areas, angles)', () => {
    const neg = negativesPossible('geometry', 'r = 4 cm')
    expect(neg).toBe(false)
    const dec = keypadLayout({ input: 'decimal', decimal: ',', negatives: neg })
    expect(dec.keys).toContain(',')
    expect(dec.keys).not.toContain('-')
    expect(keypadLayout({ input: 'decimal', decimal: '.', negatives: neg }).keys).toContain('.')
    expect(keypadLayout({ input: 'integer', decimal: '.', negatives: neg }).keys).not.toContain('-')
    // every layout fills its last row
    for (const input of ['integer', 'decimal', 'fraction'] as const) {
      const l = keypadLayout({ input, decimal: '.', negatives: neg })
      expect((l.keys.length + l.backSpan) % 3).toBe(0)
    }
  })
})
