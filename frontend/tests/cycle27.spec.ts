/// <reference types="node" />
/**
 * Cycle 27 — world 13 (coordinate geometry & vectors) on the map: the harbour-of-navigation scene
 * and banner (light and dark: compass rose, grid sea, ships sailing along their vectors, a beacon
 * whose beams are straight lines, sonar circles, a sea chart where two moves add up), the navy
 * world colour, and the compass reward with its swinging celebration.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import { MAP_SCENES, WORLD_THEMES, worldScene, worldTheme } from '@/utils/worlds'
import { CHART_MOVES, compassRose, MOTIFS, sceneLayout, seaChart, vectorArrow } from '@/utils/scenery'
import { CELEBRATION_STYLE, REWARD_SHAPES, rewardFor } from '@/utils/rewards'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'
import WorldCelebration from '@/components/WorldCelebration.vue'
import StarRow from '@/components/StarRow.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const nums = (d: string) => (d.match(/-?\d+(\.\d+)?/g) ?? []).map(Number)

describe('world 13: harbour of navigation', () => {
  it('coordinates has its own scene, colour and icon', () => {
    expect(worldScene('coordinates')).toBe('harbour')
    expect(MAP_SCENES).toContain('harbour')
    expect(worldTheme('coordinates', 0)).toEqual({ name: 'navy', icon: '(x,y)' })
    expect(WORLD_THEMES.filter((t) => t.name === 'navy')).toHaveLength(1)
    expect(new Set(WORLD_THEMES.map((t) => t.icon)).size).toBe(WORLD_THEMES.length)
    expect(new Set(WORLD_THEMES.map((t) => t.name)).size).toBe(WORLD_THEMES.length)
  })

  it('deterministic layout with its own motifs (never another scene’s drawing)', () => {
    const a = sceneLayout('harbour', 5)
    expect(sceneLayout('harbour', 5)).toEqual(a)
    for (const d of a.decor) expect(MOTIFS.harbour).toContain(d.kind)
    expect(new Set(a.decor.map((d) => d.kind)).size).toBeGreaterThanOrEqual(6)
    const others = new Set(Object.entries(MOTIFS).filter(([k]) => k !== 'harbour').flatMap(([, v]) => v))
    for (const m of MOTIFS.harbour) expect(others.has(m), m).toBe(false)
  })

  it('every motif is drawn, decorative, no inline styles, within the node budget', () => {
    const w = mount(WorldScenery, { props: { scene: 'harbour', count: 5 } })
    for (const kind of new Set(MOTIFS.harbour)) {
      const g = w.findAll(`g.m-${kind}`)
      expect(g.length, kind).toBeGreaterThan(0)
      expect(g[0].element.children.length, kind).toBeGreaterThan(0)
    }
    expect(w.find('svg').classes()).toContain('sc-harbour')
    expect(w.find('svg').attributes('aria-hidden')).toBe('true')
    expect(w.html()).not.toContain('style=')
    expect(w.element.querySelectorAll('*').length).toBeLessThan(600)
    w.unmount()
  })

  it('a real compass rose: four long points N E S W, north up and red, four short diagonals', () => {
    const r = compassRose(20)
    expect(r.tips).toEqual([[0, -20], [20, 0], [0, 20], [-20, 0]])
    expect(r.main.match(/M/g)).toHaveLength(4)
    expect(r.minor.match(/M/g)).toHaveLength(4)
    // the north kite's tip is the top of the rose
    const n = nums(r.north)
    expect(Math.min(...n.filter((_, i) => i % 2 === 1))).toBe(-20)
    // the diagonal points are shorter
    expect(Math.max(...nums(r.minor).map(Math.abs))).toBeLessThan(20 * 0.6 * Math.SQRT1_2 + 0.1)
    const w = mount(WorldScenery, { props: { scene: 'harbour', count: 5 } })
    const rose = w.find('g.m-compassrose')
    expect(rose.find('path.c-c').attributes('d')).toBe(compassRose(19).north)
    expect(rose.text()).toContain('N')
    w.unmount()
  })

  it('vector arrows: the head points exactly at the tip; the chart moves add up tip to tail', () => {
    const a = vectorArrow(30, -40, 5, 5, 6)
    expect(a.tip).toEqual([35, -35])
    expect(nums(a.head).slice(0, 2)).toEqual([35, -35])
    // the shaft ends 6 px before the tip, along the arrow
    const s = nums(a.shaft)
    expect(s.slice(0, 2)).toEqual([5, 5])
    expect(Math.hypot(35 - s[2], -35 - s[3])).toBeCloseTo(6, 1)
    for (let v = 0; v < CHART_MOVES.length; v++) {
      const c = seaChart(v, 8, -16, 10)
      // the second move starts where the first ends, and u + v ends where the second ends
      expect(nums(c.arrows[1].shaft).slice(0, 2)).toEqual(c.arrows[0].tip)
      expect(c.sum.tip[0]).toBeCloseTo(c.arrows[1].tip[0], 9)
      expect(c.sum.tip[1]).toBeCloseTo(c.arrows[1].tip[1], 9)
      // the route stays on the chart (−28…28 × −22…22)
      for (const p of [c.arrows[0].tip, c.arrows[1].tip]) {
        expect(Math.abs(p[0])).toBeLessThanOrEqual(28)
        expect(Math.abs(p[1])).toBeLessThanOrEqual(22)
      }
    }
  })

  it('the ship sails along its own arrow (the drift keeps the arrow’s direction)', () => {
    const css = read('../src/components/WorldScenery.vue')
    const m = css.match(/@keyframes voyage \{[^}]*\}\s*to \{ transform: translate\(([\d.-]+)px, ([\d.-]+)px\)/)
    expect(m).not.toBeNull()
    const ang = Math.atan2(Number(m![2]), Number(m![1]))
    expect(ang).toBeCloseTo(Math.atan2(-13, 24), 1)
    expect(css).toMatch(/vectorArrow\(24, -13,/)
    // ambient motion only when the user allows it
    const motion = css.slice(css.indexOf('@media (prefers-reduced-motion: no-preference)'))
    expect(motion).toContain('.voyage {')
    expect(motion).toContain('.swing {')
  })

  it('banner drawn and decorative', () => {
    const b = mount(WorldBanner, { props: { scene: 'harbour' } })
    const svg = b.find('svg')
    expect(svg.classes()).toContain('bn-harbour')
    expect(svg.attributes('aria-hidden')).toBe('true')
    expect(svg.element.querySelectorAll('*').length).toBeGreaterThan(25)
    expect(svg.find('path.beam-line').exists()).toBe(true)
    expect(b.html()).not.toContain('style=')
    b.unmount()
  })

  it('light and dark palettes for the scene, banner, grid-sea ground and world colour', () => {
    const sc = read('../src/components/WorldScenery.vue')
    const bn = read('../src/components/WorldBanner.vue')
    const lv = read('../src/views/LearnView.vue')
    expect(sc).toMatch(/\n\.sc-harbour \{/)
    expect(sc).toContain(":root[data-theme='dark'] .sc-harbour {")
    expect(bn).toMatch(/\n\.bn-harbour \{/)
    expect(bn).toContain(":root[data-theme='dark'] .bn-harbour {")
    // the ship's dashed vector is stroked in the banner too
    expect(bn).toContain('.ln.c { stroke: var(--sc); }')
    expect(lv).toMatch(/\n\.scene-harbour \{\n {2}--g1/)
    expect(lv).toMatch(/:root\[data-theme='dark'\] \.scene-harbour \{\n {2}--g1/)
    expect(lv).toMatch(/\n\.scene-harbour \{\n {2}--g-tex: linear-gradient/)
    expect(lv).toMatch(/:root\[data-theme='dark'\] \.scene-harbour \{\n {2}--g-tex/)
    expect(lv).toMatch(/\n\.theme-navy \{/)
    expect(lv).toContain(":root[data-theme='dark'] .theme-navy {")
  })

  it('reward: a compass, with its own swinging celebration', () => {
    expect(rewardFor('coordinates')).toBe('compass')
    expect(REWARD_SHAPES.compass.length).toBe(4)
    expect(CELEBRATION_STYLE.compass).toBe('swing')
    const s = mount(StarRow, { props: { stars: 1, world: 'coordinates' }, global: { plugins: [i18n] } })
    expect(s.attributes('data-reward')).toBe('compass')
    expect(s.attributes('aria-label')).toBe('1 of 3 stars')
    const c = mount(WorldCelebration, { props: { world: 'coordinates' } })
    expect(c.get('[data-testid="world-celebration"]').classes()).toContain('cele-swing')
    expect(read('../src/components/WorldCelebration.vue')).toMatch(/@keyframes cele-swing \{/)
  })
})
