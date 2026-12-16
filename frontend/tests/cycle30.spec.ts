/// <reference types="node" />
/**
 * Cycle 30 — world 16 (logic, sets & matrices) on the map: the castle of logic (light and dark: a
 * gate whose lamp is p ∧ q of its switches, a courtyard tiled as a matrix, fountains overlapping like
 * a Venn diagram, a tower, a lever row of a truth table, a bracket archway, a ∩ banner), the slate
 * world colour, the shield reward that flips like a switch (true / false), the minus key on every
 * world 16 skill, and scenery clear of nodes and never cut by a phone's edge.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import { MAP_SCENES, WORLD_THEMES, worldScene, worldTheme } from '@/utils/worlds'
import { croppedOnPhone, DECOR_HALF, gateLamp, LEVER_ROWS, leverRow, matrixTiles, MOTIFS, PHONE_VIEWS, protectedBoxes, sceneLayout, SPRITE_REACH, vennLens } from '@/utils/scenery'
import { CELEBRATION_STYLE, flipKeyframes, REWARD_SHAPES, rewardFor } from '@/utils/rewards'
import { inputHintKey, keypadLayout, negativesPossible } from '@/utils/answer'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'
import WorldCelebration from '@/components/WorldCelebration.vue'
import StarRow from '@/components/StarRow.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')

describe('world 16: castle of logic', () => {
  it('logic_matrices has its own scene, colour and icon', () => {
    expect(worldScene('logic_matrices')).toBe('castle')
    expect(MAP_SCENES).toContain('castle')
    expect(worldTheme('logic_matrices', 0)).toEqual({ name: 'slate', icon: 'p∧q' })
    expect(new Set(WORLD_THEMES.map((t) => t.icon)).size).toBe(WORLD_THEMES.length)
    expect(new Set(WORLD_THEMES.map((t) => t.name)).size).toBe(WORLD_THEMES.length)
    expect(worldScene('adv_calculus')).toBe('delta')
  })

  it('deterministic layout with its own motifs (never another scene’s drawing)', () => {
    const a = sceneLayout('castle', 5)
    expect(sceneLayout('castle', 5)).toEqual(a)
    for (const d of a.decor) expect(MOTIFS.castle).toContain(d.kind)
    expect(new Set(a.decor.map((d) => d.kind)).size).toBeGreaterThanOrEqual(6)
    expect(a.decor.length).toBeGreaterThanOrEqual(14)
    const others = new Set(Object.entries(MOTIFS).filter(([k]) => k !== 'castle').flatMap(([, v]) => v))
    for (const m of MOTIFS.castle) expect(others.has(m), m).toBe(false)
  })

  it('every motif is drawn, decorative, no inline styles, within the node budget', () => {
    const w = mount(WorldScenery, { props: { scene: 'castle', count: 5 } })
    for (const kind of new Set(MOTIFS.castle)) {
      const g = w.findAll(`g.m-${kind}`)
      expect(g.length, kind).toBeGreaterThan(0)
      expect(g[0].element.children.length, kind).toBeGreaterThan(0)
    }
    expect(w.find('svg').classes()).toContain('sc-castle')
    expect(w.find('svg').attributes('aria-hidden')).toBe('true')
    expect(w.html()).not.toContain('style=')
    expect(w.element.querySelectorAll('*').length).toBeLessThan(600)
    // the courtyard really is a 3 × 3 matrix of tiles
    expect(w.find('g.m-matrixyard').findAll('rect')).toHaveLength(9)
    w.unmount()
  })

  it('the gate lamps follow the truth tables; the lever rows are the four rows TT, TF, FT, FF', () => {
    expect([[true, true], [true, false], [false, true], [false, false]].map(([a, b]) => gateLamp('and', a, b))).toEqual([true, false, false, false])
    expect(LEVER_ROWS.map(([a, b]) => gateLamp('or', a, b))).toEqual([true, true, true, false])
    expect(LEVER_ROWS.map(([a, b]) => gateLamp('implies', a, b))).toEqual([true, false, true, true])
    expect(LEVER_ROWS.map(([a, b]) => gateLamp('iff', a, b))).toEqual([true, false, false, true])
    expect(LEVER_ROWS.map(([a, b]) => gateLamp('xor', a, b))).toEqual([false, true, true, false])
    expect([0, 1, 2, 3, 4].map((v) => leverRow(v).lamp)).toEqual([true, false, false, false, true])
    // in the drawing: a lit lamp exactly where both levers are up
    const w = mount(WorldScenery, { props: { scene: 'castle', count: 8 } })
    for (const g of w.findAll('g.m-leverrow')) {
      const levers = g.findAll('g path').map((p) => p.attributes('d'))
      const up = levers.map((d) => (d ?? '').includes('-11'))
      const lit = g.findAll('circle').some((c) => (c.attributes('class') ?? '').includes('lamp-on'))
      expect(lit).toBe(up[0] && up[1])
    }
    w.unmount()
  })

  it('the Venn fountain: the shared basin is the intersection of the two circles', () => {
    const v = vennLens(15, 9, 0, 4)
    expect(v.h).toBe(12)
    expect(v.a).toEqual([-9, 4])
    expect(v.b).toEqual([9, 4])
    // the lens runs between the two crossing points, which lie on both circles
    for (const y of [4 - 12, 4 + 12]) {
      expect(Math.hypot(0 - v.a[0], y - v.a[1])).toBeCloseTo(15, 5)
      expect(Math.hypot(0 - v.b[0], y - v.b[1])).toBeCloseTo(15, 5)
    }
    expect(v.lens).toBe('M 0 -8 A 15 15 0 0 1 0 16 A 15 15 0 0 1 0 -8 Z')
  })

  it('the matrix courtyard: equal tiles in rows and columns between two brackets', () => {
    const m = matrixTiles(3, 3, 11, 3)
    expect(m.tiles).toHaveLength(9)
    expect(m.tiles[4]).toMatchObject({ r: 1, c: 1, x: -5.5, y: -5.5 })
    expect(m.brackets.match(/M/g)).toHaveLength(2)
    expect(m.width).toBe(3 * 11 + 2 * 3 + 10)
  })

  it('banner drawn and decorative', () => {
    const b = mount(WorldBanner, { props: { scene: 'castle' } })
    const svg = b.find('svg')
    expect(svg.classes()).toContain('bn-castle')
    expect(svg.attributes('aria-hidden')).toBe('true')
    expect(svg.element.querySelectorAll('*').length).toBeGreaterThan(20)
    expect(b.html()).not.toContain('style=')
    b.unmount()
  })

  it('light and dark palettes for the scene, banner, ground and world colour', () => {
    const sc = read('../src/components/WorldScenery.vue')
    const bn = read('../src/components/WorldBanner.vue')
    const lv = read('../src/views/LearnView.vue')
    expect(sc).toMatch(/\n\.sc-castle \{/)
    expect(sc).toContain(":root[data-theme='dark'] .sc-castle {")
    expect(bn).toMatch(/\n\.bn-castle \{/)
    expect(bn).toContain(":root[data-theme='dark'] .bn-castle {")
    expect(lv).toMatch(/\n\.scene-castle \{\n {2}--g1/)
    expect(lv).toMatch(/:root\[data-theme='dark'\] \.scene-castle \{\n {2}--g1/)
    expect(lv).toMatch(/\n\.scene-castle \{\n {2}--g-tex/)
    expect(lv).toMatch(/:root\[data-theme='dark'\] \.scene-castle \{\n {2}--g-tex/)
    expect(lv).toMatch(/\n\.theme-slate \{/)
    expect(lv).toContain(":root[data-theme='dark'] .theme-slate {")
  })

  it('reward: a shield with a Venn emblem that flips like a switch, true / false', () => {
    expect(rewardFor('logic_matrices')).toBe('shield')
    expect(REWARD_SHAPES.shield.length).toBe(3)
    expect(CELEBRATION_STYLE.shield).toBe('flip')
    const s = mount(StarRow, { props: { stars: 2, world: 'logic_matrices' }, global: { plugins: [i18n] } })
    expect(s.attributes('data-reward')).toBe('shield')
    expect(s.attributes('aria-label')).toBe('2 of 3 stars')
    const c = mount(WorldCelebration, { props: { world: 'logic_matrices' } })
    expect(c.get('[data-testid="world-celebration"]').classes()).toContain('cele-flip')
    const css = read('../src/components/WorldCelebration.vue')
    const kf = css.match(/@keyframes cele-flip \{([\s\S]*?)\n\}/)![1]
    const got = [...kf.matchAll(/(\d+)% \{[^}]*rotateY\((\d+)deg\)/g)].map((m) => ({ pct: Number(m[1]), deg: Number(m[2]) }))
    expect(got).toEqual(flipKeyframes().map(({ pct, deg }) => ({ pct, deg })))
    // the faces alternate: true, false, true…
    expect(flipKeyframes().map((k) => k.front)).toEqual([true, false, true, false, true])
  })
})

describe('world 16 answers', () => {
  it('the minus key on every typed world 16 answer, and / for fractions (docs/API.md)', () => {
    for (const sk of ['sets_venn', 'logic_truth_tables', 'matrix_operations', 'matrix_multiplication', 'determinants_systems']) {
      expect(negativesPossible('logic_matrices', '', sk), sk).toBe(true)
    }
    expect(inputHintKey('fraction', true, 'determinants_systems')).toBe('practice.hintFractionSigned')
    expect(keypadLayout({ input: 'integer', decimal: '.', negatives: negativesPossible('logic_matrices', '', 'determinants_systems') }).keys).toContain('-')
  })
})

describe('cycle 30: castle scenery clear of nodes and never cut by a phone’s edge', () => {
  it('clear of nodes/buttons/labels and wholly in or out of a 360px and a 390px map', () => {
    for (const count of [4, 5, 6, 8]) {
      const boxes = protectedBoxes(count)
      const L = sceneLayout('castle', count)
      for (const d of L.decor) {
        for (const b of boxes) {
          const hit = d.x + DECOR_HALF > b[0] && d.x - DECOR_HALF < b[2] && d.y + DECOR_HALF > b[1] && d.y - DECOR_HALF < b[3]
          expect(hit, `${count} ${d.kind} @${d.x},${d.y}`).toBe(false)
        }
        expect(croppedOnPhone(d.x)).toBe(false)
        for (const [a, b] of PHONE_VIEWS) {
          const l = d.x - SPRITE_REACH
          const r = d.x + SPRITE_REACH
          expect((l >= a && r <= b) || r <= a || l >= b).toBe(true)
        }
      }
    }
    const visible = sceneLayout('castle', 5).decor.filter((d) => d.x - SPRITE_REACH >= PHONE_VIEWS[0][0] && d.x + SPRITE_REACH <= PHONE_VIEWS[0][1])
    expect(visible.length).toBeGreaterThanOrEqual(5)
  })
})
