/// <reference types="node" />
/**
 * Cycle 29 — world 15 (advanced calculus) on the map: the river delta of change (light and dark: a
 * plank bridge tangent to the curved bank, a field under a curve cut into strips, a boat on its best
 * route, a reservoir filling, lily pads growing like dy/dx = ky, an open box net, a delta fanning
 * out), the olive world colour, the paper-boat reward that sails along a curve with its bow on the
 * tangent, signed answers in the new world, and scenery that is never cut by a phone's edge.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import { MAP_SCENES, WORLD_THEMES, worldScene, worldTheme } from '@/utils/worlds'
import {
  croppedOnPhone,
  DECOR_HALF,
  lilyRadii,
  MOTIFS,
  openBoxNet,
  PHONE_VIEWS,
  protectedBoxes,
  riemannStrips,
  sceneLayout,
  SPRITE_REACH,
  tangentBridge,
} from '@/utils/scenery'
import { CELEBRATION_STYLE, REWARD_SHAPES, rewardFor, sailKeyframes } from '@/utils/rewards'
import { inputHintKey, keypadLayout, negativesPossible } from '@/utils/answer'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'
import WorldCelebration from '@/components/WorldCelebration.vue'
import StarRow from '@/components/StarRow.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')

describe('world 15: river delta of change', () => {
  it('adv_calculus has its own scene, colour and icon', () => {
    expect(worldScene('adv_calculus')).toBe('delta')
    expect(MAP_SCENES).toContain('delta')
    expect(worldTheme('adv_calculus', 0)).toEqual({ name: 'olive', icon: 'dy/dx' })
    expect(new Set(WORLD_THEMES.map((t) => t.icon)).size).toBe(WORLD_THEMES.length)
    expect(new Set(WORLD_THEMES.map((t) => t.name)).size).toBe(WORLD_THEMES.length)
    expect(worldScene('exp_log')).toBe('summit')
    expect(worldTheme('exp_log', 0).name).toBe('copper')
  })

  it('deterministic layout with its own motifs (never another scene’s drawing)', () => {
    const a = sceneLayout('delta', 5)
    expect(sceneLayout('delta', 5)).toEqual(a)
    for (const d of a.decor) expect(MOTIFS.delta).toContain(d.kind)
    expect(new Set(a.decor.map((d) => d.kind)).size).toBeGreaterThanOrEqual(6)
    expect(a.decor.length).toBeGreaterThanOrEqual(14)
    const others = new Set(Object.entries(MOTIFS).filter(([k]) => k !== 'delta').flatMap(([, v]) => v))
    for (const m of MOTIFS.delta) expect(others.has(m), m).toBe(false)
  })

  it('every motif is drawn, decorative, no inline styles, within the node budget', () => {
    const w = mount(WorldScenery, { props: { scene: 'delta', count: 5 } })
    for (const kind of new Set(MOTIFS.delta)) {
      const g = w.findAll(`g.m-${kind}`)
      expect(g.length, kind).toBeGreaterThan(0)
      expect(g[0].element.children.length, kind).toBeGreaterThan(0)
    }
    expect(w.find('svg').classes()).toContain('sc-delta')
    expect(w.find('svg').attributes('aria-hidden')).toBe('true')
    expect(w.html()).not.toContain('style=')
    expect(w.element.querySelectorAll('*').length).toBeLessThan(600)
    // the field under the curve is really cut into six equal strips
    expect(w.find('g.m-riemannfield').findAll('rect')).toHaveLength(12)
    w.unmount()
  })

  it('the bridge is tangent to the bank: it touches the curve and has the curve’s slope there', () => {
    const b = tangentBridge(0.035, 10, 26, 18, 0, -4)
    // y = −a·x² in screen space (up = negative), touching at x = 10
    expect(b.touch).toEqual([10, Number((-4 + 0.035 * 100).toFixed(1))])
    const [p, q] = b.bridge
    const slope = -(q[1] - p[1]) / (q[0] - p[0])
    expect(slope).toBeCloseTo(-2 * 0.035 * 10, 1)
    // the touch point is the middle of the plank
    expect((p[0] + q[0]) / 2).toBeCloseTo(b.touch[0], 0)
    // the plank stays on one side of the bank (above it): it only touches
    const bankY = (x: number) => -4 + 0.035 * x * x
    for (const t of [0.1, 0.3, 0.7, 0.9]) {
      const x = p[0] + (q[0] - p[0]) * t
      const y = p[1] + (q[1] - p[1]) * t
      expect(y).toBeLessThanOrEqual(bankY(x) + 0.2)
    }
  })

  it('strips of equal width under the curve; lily pads grow in proportion; the open box net', () => {
    const r = riemannStrips(6, 44, (t) => 10 + 10 * t, -22, 16)
    expect(r).toHaveLength(6)
    for (const s of r) expect(s.w).toBeCloseTo(44 / 6, 2)
    expect(r[0].x).toBe(-22)
    for (const s of r) expect(s.y + s.h).toBeCloseTo(16, 2)
    // heights at the strip middles
    expect(r[0].h).toBeCloseTo(10 + 10 / 12, 2)
    const l = lilyRadii(4, 3.2, 1.45)
    for (let k = 1; k < l.length; k++) expect(l[k] / l[k - 1]).toBeCloseTo(1.45, 2)
    const box = openBoxNet(40, 9)
    expect(box.volume).toBe(22 * 22 * 9)
    // a plus shape: 12 corners
    expect(box.outline.match(/L/g)).toHaveLength(11)
  })

  it('banner drawn and decorative', () => {
    const b = mount(WorldBanner, { props: { scene: 'delta' } })
    const svg = b.find('svg')
    expect(svg.classes()).toContain('bn-delta')
    expect(svg.attributes('aria-hidden')).toBe('true')
    expect(svg.element.querySelectorAll('*').length).toBeGreaterThan(20)
    expect(b.html()).not.toContain('style=')
    b.unmount()
  })

  it('light and dark palettes for the scene, banner, ground and world colour', () => {
    const sc = read('../src/components/WorldScenery.vue')
    const bn = read('../src/components/WorldBanner.vue')
    const lv = read('../src/views/LearnView.vue')
    expect(sc).toMatch(/\n\.sc-delta \{/)
    expect(sc).toContain(":root[data-theme='dark'] .sc-delta {")
    expect(bn).toMatch(/\n\.bn-delta \{/)
    expect(bn).toContain(":root[data-theme='dark'] .bn-delta {")
    expect(lv).toMatch(/\n\.scene-delta \{\n {2}--g1/)
    expect(lv).toMatch(/:root\[data-theme='dark'\] \.scene-delta \{\n {2}--g1/)
    expect(lv).toMatch(/\n\.scene-delta \{\n {2}--g-tex/)
    expect(lv).toMatch(/:root\[data-theme='dark'\] \.scene-delta \{\n {2}--g-tex/)
    expect(lv).toMatch(/\n\.theme-olive \{/)
    expect(lv).toContain(":root[data-theme='dark'] .theme-olive {")
  })

  it('reward: a paper boat that sails along a curve with its bow on the tangent', () => {
    expect(rewardFor('adv_calculus')).toBe('boat')
    expect(REWARD_SHAPES.boat.length).toBe(4)
    expect(CELEBRATION_STYLE.boat).toBe('sail')
    const s = mount(StarRow, { props: { stars: 3, world: 'adv_calculus' }, global: { plugins: [i18n] } })
    expect(s.attributes('data-reward')).toBe('boat')
    expect(s.attributes('aria-label')).toBe('3 of 3 stars')
    const c = mount(WorldCelebration, { props: { world: 'adv_calculus' } })
    expect(c.get('[data-testid="world-celebration"]').classes()).toContain('cele-sail')
    // the CSS keyframes follow the route and its tangent (utils/rewards.ts sailKeyframes)
    const css = read('../src/components/WorldCelebration.vue')
    const kf = css.match(/@keyframes cele-sail \{([\s\S]*?)\n\}/)![1]
    const got = [...kf.matchAll(/(\d+)% \{[^}]*translate\((-?\d+)px, (-?\d+)px\) rotate\((-?\d+)deg\)/g)].map((m) => ({
      pct: Number(m[1]),
      x: Number(m[2]),
      y: Number(m[3]),
      deg: Number(m[4]),
    }))
    expect(got).toEqual(sailKeyframes())
    // level at the top of the arc, climbing before it, descending after it
    const k = sailKeyframes()
    expect(k[2].deg).toBe(0)
    expect(k[1].deg).toBeLessThan(0)
    expect(k[3].deg).toBeGreaterThan(0)
  })
})

describe('world 15 answers', () => {
  it('the minus and fraction keys on every world 15 skill (docs/API.md), areas included', () => {
    expect(negativesPossible('adv_calculus', 'f(x) = x^2(x − 3) → f′(1) = ?', 'product_quotient_rule')).toBe(true)
    expect(negativesPossible('adv_calculus', 'f(x) = (2x − 1)^3 → f′(0) = ?', 'chain_rule')).toBe(true)
    expect(negativesPossible('adv_calculus', 'dy/dx = 6x^2, y(0) = 3 → y(1) = ?', 'differential_equations_intro')).toBe(true)
    expect(negativesPossible('adv_calculus', 'A(x) = x(60 − 2x), 0 < x < 30 → A = ?', 'optimisation')).toBe(true)
    expect(negativesPossible('adv_calculus', 'y = x^2 − 4, 0 ≤ x ≤ 3 → A = ?', 'area_under_curve')).toBe(true)
    // the world before keeps its positive-only skill
    expect(negativesPossible('exp_log', 'N(t) = 300 × 2^t → N(4) = ?', 'growth_decay')).toBe(false)
    for (const sk of ['product_quotient_rule', 'chain_rule', 'area_under_curve', 'differential_equations_intro']) {
      const neg = negativesPossible('adv_calculus', '', sk)
      expect(inputHintKey('fraction', neg, sk), sk).toBe('practice.hintFractionSigned')
      expect(keypadLayout({ input: 'fraction', decimal: '.', negatives: neg }).keys, sk).toEqual(expect.arrayContaining(['-', '/']))
    }
  })
})

describe('cycle 29: scenery never covers nodes and is never cut by a phone’s edge', () => {
  const scenes = MAP_SCENES
  it.each(scenes)('%s: clear of nodes/buttons/labels and wholly in or out of a 360px and a 390px map', (scene) => {
    for (const count of [4, 5, 6, 8]) {
      const boxes = protectedBoxes(count)
      const L = sceneLayout(scene, count)
      for (const d of L.decor) {
        for (const b of boxes) {
          const hit = d.x + DECOR_HALF > b[0] && d.x - DECOR_HALF < b[2] && d.y + DECOR_HALF > b[1] && d.y - DECOR_HALF < b[3]
          expect(hit, `${scene}/${count} ${d.kind} @${d.x},${d.y}`).toBe(false)
        }
        expect(croppedOnPhone(d.x), `${scene}/${count} ${d.kind} @${d.x}`).toBe(false)
        for (const [a, b] of PHONE_VIEWS) {
          const l = d.x - SPRITE_REACH
          const r = d.x + SPRITE_REACH
          expect((l >= a && r <= b) || r <= a || l >= b, `${scene}/${count} ${d.kind} @${d.x} in [${a}, ${b}]`).toBe(true)
        }
        expect(d.y - DECOR_HALF).toBeGreaterThanOrEqual(0)
        expect(d.y + DECOR_HALF).toBeLessThanOrEqual(L.height)
      }
    }
  })

  it('a phone still sees scenery beside the path in every scene (worlds 9, 13, 14, 15 included)', () => {
    for (const scene of ['city', 'harbour', 'summit', 'delta'] as const) {
      const L = sceneLayout(scene, 5)
      const visible = L.decor.filter((d) => d.x - SPRITE_REACH >= PHONE_VIEWS[0][0] && d.x + SPRITE_REACH <= PHONE_VIEWS[0][1])
      expect(visible.length, scene).toBeGreaterThanOrEqual(5)
    }
  })
})
