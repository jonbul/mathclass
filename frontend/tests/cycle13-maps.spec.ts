/// <reference types="node" />
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { MAP_SCENES, WORLD_THEMES, worldScene, worldTheme } from '@/utils/worlds'
import { MOTIFS, orbitPath, roadGraph, sceneLayout } from '@/utils/scenery'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const NEW = ['city', 'coast', 'observatory'] as const

// ---------------------------------------------------------------- themed maps for worlds 9–11
describe('worlds 9–11: themes and scenes', () => {
  it('function city, lighthouse coast and space observatory, each with its own colour and icon', () => {
    expect(worldScene('algebra_2')).toBe('city')
    expect(worldScene('trigonometry')).toBe('coast')
    expect(worldScene('calculus')).toBe('observatory')
    expect(worldTheme('algebra_2', 0)).toEqual({ name: 'crimson', icon: 'f(x)' })
    expect(worldTheme('trigonometry', 0)).toEqual({ name: 'cyan', icon: 'sin' })
    expect(worldTheme('calculus', 0)).toEqual({ name: 'indigo', icon: '∫' })
    const keys = ['numbers', 'addition_subtraction', 'multiplication_division', 'fractions_decimals', 'percent_ratio', 'integers_powers', 'algebra_1', 'geometry', 'algebra_2', 'trigonometry', 'calculus']
    const themes = keys.map((k, i) => worldTheme(k, i))
    expect(new Set(themes.map((t) => t.name)).size).toBe(11)
    expect(new Set(themes.map((t) => t.icon)).size).toBe(11)
    expect(new Set(keys.map(worldScene)).size).toBe(11)
    expect(WORLD_THEMES).toHaveLength(15)
    expect(worldScene('probability_2')).toBe('generic')
  })

  it.each(NEW)('%s: deterministic layout with its own motifs', (scene) => {
    expect(MAP_SCENES).toContain(scene)
    const a = sceneLayout(scene, 5)
    expect(sceneLayout(scene, 5)).toEqual(a)
    expect(a.decor.length).toBeGreaterThanOrEqual(20)
    for (const d of a.decor) expect(MOTIFS[scene]).toContain(d.kind)
    expect(new Set(a.decor.map((d) => d.kind)).size).toBeGreaterThanOrEqual(5)
  })

  it('motif names are unique to their scene (no accidental reuse of another drawing)', () => {
    const others = new Set(Object.entries(MOTIFS).filter(([k]) => !(NEW as readonly string[]).includes(k)).flatMap(([, v]) => v))
    for (const s of NEW) for (const m of MOTIFS[s]) expect(others.has(m), m).toBe(false)
  })

  it.each(NEW)('%s: every motif is drawn, no inline styles, within the node budget', (scene) => {
    const w = mount(WorldScenery, { props: { scene, count: 6 } })
    for (const kind of new Set(MOTIFS[scene])) {
      const g = w.findAll(`g.m-${kind}`)
      expect(g.length, kind).toBeGreaterThan(0)
      expect(g[0].element.children.length, kind).toBeGreaterThan(0)
    }
    expect(w.html()).not.toContain('style=')
    expect(w.find('svg').attributes('aria-hidden')).toBe('true')
    // same budget as the worlds 7–8 maps
    expect(w.element.querySelectorAll('*').length).toBeLessThan(600)
    w.unmount()
  })

  it.each(NEW)('%s banner is drawn and decorative', (scene) => {
    const b = mount(WorldBanner, { props: { scene } })
    const svg = b.find('svg')
    expect(svg.classes()).toContain(`bn-${scene}`)
    expect(svg.attributes('aria-hidden')).toBe('true')
    expect(svg.element.querySelectorAll('*').length).toBeGreaterThan(25)
    expect(b.html()).not.toContain('style=')
    b.unmount()
  })

  it('light and dark palettes exist for the new scenes, banners and world colours', () => {
    const sc = read('../src/components/WorldScenery.vue')
    const bn = read('../src/components/WorldBanner.vue')
    const lv = read('../src/views/LearnView.vue')
    for (const s of NEW) {
      expect(sc).toMatch(new RegExp(`\\n\\.sc-${s} \\{`))
      expect(sc).toContain(`:root[data-theme='dark'] .sc-${s} {`)
      expect(bn).toMatch(new RegExp(`\\n\\.bn-${s} \\{`))
      expect(bn).toContain(`:root[data-theme='dark'] .bn-${s} {`)
      expect(lv).toMatch(new RegExp(`\\n\\.scene-${s} \\{`))
      expect(lv).toContain(`:root[data-theme='dark'] .scene-${s} {`)
    }
    for (const t of ['crimson', 'cyan', 'indigo']) {
      expect(lv).toMatch(new RegExp(`\\n\\.theme-${t} \\{`))
      expect(lv).toContain(`:root[data-theme='dark'] .theme-${t} {`)
    }
    // long badge icons (f(x)) get a smaller font so they fit the 56px badge
    expect(lv).toMatch(/\.world-badge\.badge-xl \{[^}]*font-size/)
  })

  it('the city roads really are the graphs of y = x² and y = x', () => {
    const pts = (d: string) => d.slice(2).split(' L ').map((p) => p.split(' ').map(Number))
    const par = pts(roadGraph('parabola', 40, 20, 10))
    expect(par).toHaveLength(11)
    for (const [x, y] of par) {
      const u = x / 20 // x in [−1, 1]
      expect(-y / 10).toBeCloseTo(2 * u * u - 1, 1)
    }
    // vertex at the bottom middle, ends at the top corners
    expect(par[5]).toEqual([0, 10])
    expect(par[0]).toEqual([-20, -10])
    const ln = pts(roadGraph('line', 40, 20, 4))
    for (const [x, y] of ln) expect(-y / 10).toBeCloseTo(x / 20, 5)
  })

  it('orbit is one closed ellipse path', () => {
    const o = orbitPath(26, 11)
    expect(o).toMatch(/^M -26 0 A 26 11 .* Z$/)
    expect(o.match(/A /g)).toHaveLength(2)
  })
})
