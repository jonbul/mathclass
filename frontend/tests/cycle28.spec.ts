/// <reference types="node" />
/**
 * Cycle 28 — world 14 (exponentials, logarithms & series) on the map: the mountain observatory of
 * growth (light and dark: a trail that climbs like y = 2^x, a tree whose branches double, a glacier
 * melting by halves, a square of halves of halves, a logarithmic signpost, stars in a geometric
 * sequence), the copper world colour, the snowflake reward with its doubling celebration, and
 * signed answers in the new world.
 */
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { readFileSync } from 'node:fs'
import { i18n } from '@/i18n'
import { MAP_SCENES, WORLD_THEMES, worldScene, worldTheme } from '@/utils/worlds'
import { DECOR_HALF, doublingTree, growthTrail, halvingSquare, logScaleMarks, MOTIFS, protectedBoxes, sceneLayout } from '@/utils/scenery'
import { parseMath } from '@/utils/math'
import { CELEBRATION_STYLE, FLAKE_ARMS, REWARD_SHAPES, rewardFor } from '@/utils/rewards'
import { inputHintKey, keypadLayout, negativesPossible } from '@/utils/answer'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'
import WorldCelebration from '@/components/WorldCelebration.vue'
import StarRow from '@/components/StarRow.vue'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')

describe('world 14: mountain observatory of growth', () => {
  it('exp_log has its own scene, colour and icon', () => {
    expect(worldScene('exp_log')).toBe('summit')
    expect(MAP_SCENES).toContain('summit')
    expect(worldTheme('exp_log', 0)).toEqual({ name: 'copper', icon: 'eˣ' })
    expect(new Set(WORLD_THEMES.map((t) => t.icon)).size).toBe(WORLD_THEMES.length)
    expect(new Set(WORLD_THEMES.map((t) => t.name)).size).toBe(WORLD_THEMES.length)
    // the world before keeps its own
    expect(worldScene('coordinates')).toBe('harbour')
  })

  it('deterministic layout with its own motifs (never another scene’s drawing)', () => {
    const a = sceneLayout('summit', 5)
    expect(sceneLayout('summit', 5)).toEqual(a)
    for (const d of a.decor) expect(MOTIFS.summit).toContain(d.kind)
    expect(new Set(a.decor.map((d) => d.kind)).size).toBeGreaterThanOrEqual(6)
    const others = new Set(Object.entries(MOTIFS).filter(([k]) => k !== 'summit').flatMap(([, v]) => v))
    for (const m of MOTIFS.summit) expect(others.has(m), m).toBe(false)
  })

  it('every motif is drawn, decorative, no inline styles, within the node budget', () => {
    const w = mount(WorldScenery, { props: { scene: 'summit', count: 5 } })
    for (const kind of new Set(MOTIFS.summit)) {
      const g = w.findAll(`g.m-${kind}`)
      expect(g.length, kind).toBeGreaterThan(0)
      expect(g[0].element.children.length, kind).toBeGreaterThan(0)
    }
    expect(w.find('svg').classes()).toContain('sc-summit')
    expect(w.find('svg').attributes('aria-hidden')).toBe('true')
    expect(w.html()).not.toContain('style=')
    expect(w.element.querySelectorAll('*').length).toBeLessThan(600)
    // the signpost really is logarithmic: 1, 10, 100, 1000
    expect(w.find('g.m-logsign').text()).toBe('1101001000')
    w.unmount()
  })

  it('the trail doubles its height at every step; the tree doubles its branches at every fork', () => {
    const t = growthTrail(4, 12, 1.6, -24, 16)
    const h = t.flags.map((f) => 16 - f[1])
    for (let k = 1; k < h.length; k++) expect(h[k] / h[k - 1]).toBeCloseTo(2, 1)
    expect(t.flags.map((f) => f[0])).toEqual([-24, -12, 0, 12, 24])
    const tree = doublingTree(3, 13)
    expect(tree.tips).toHaveLength(8)
    // 1 trunk + 2 + 4 + 8 branches
    expect(tree.d.match(/M/g)).toHaveLength(15)
    // all tips above the foot
    for (const p of tree.tips) expect(p[1]).toBeLessThan(-13)
  })

  it('halves of halves fill the square (1/2 + 1/4 + … → 1); log marks are equally spaced', () => {
    const r = halvingSquare(36, 6, -18, -18)
    const areas = r.map((p) => p.w * p.h)
    for (let k = 1; k < areas.length; k++) expect(areas[k] / areas[k - 1]).toBeCloseTo(0.5, 3)
    expect(areas.reduce((a, b) => a + b, 0) / 36 ** 2).toBeCloseTo(1 - 1 / 64, 3)
    // pieces never overlap and stay inside
    for (const p of r) {
      expect(p.x).toBeGreaterThanOrEqual(-18)
      expect(p.y).toBeGreaterThanOrEqual(-18)
      expect(p.x + p.w).toBeLessThanOrEqual(18.01)
      expect(p.y + p.h).toBeLessThanOrEqual(18.01)
    }
    const m = logScaleMarks(11, 15)
    expect(m.map((x) => x.label)).toEqual(['1', '10', '100', '1000'])
    expect(m.map((x) => x.y)).toEqual([15, 4, -7, -18])
  })

  it('banner drawn and decorative', () => {
    const b = mount(WorldBanner, { props: { scene: 'summit' } })
    const svg = b.find('svg')
    expect(svg.classes()).toContain('bn-summit')
    expect(svg.attributes('aria-hidden')).toBe('true')
    expect(svg.element.querySelectorAll('*').length).toBeGreaterThan(25)
    expect(b.html()).not.toContain('style=')
    b.unmount()
  })

  it('light and dark palettes for the scene, banner, ground and world colour', () => {
    const sc = read('../src/components/WorldScenery.vue')
    const bn = read('../src/components/WorldBanner.vue')
    const lv = read('../src/views/LearnView.vue')
    expect(sc).toMatch(/\n\.sc-summit \{/)
    expect(sc).toContain(":root[data-theme='dark'] .sc-summit {")
    expect(bn).toMatch(/\n\.bn-summit \{/)
    expect(bn).toContain(":root[data-theme='dark'] .bn-summit {")
    expect(lv).toMatch(/\n\.scene-summit \{\n {2}--g1/)
    expect(lv).toMatch(/:root\[data-theme='dark'\] \.scene-summit \{\n {2}--g1/)
    expect(lv).toMatch(/\n\.scene-summit \{\n {2}--g-tex/)
    expect(lv).toMatch(/:root\[data-theme='dark'\] \.scene-summit \{\n {2}--g-tex/)
    expect(lv).toMatch(/\n\.theme-copper \{/)
    expect(lv).toContain(":root[data-theme='dark'] .theme-copper {")
    // the dripping glacier moves only when motion is allowed
    const motion = sc.slice(sc.indexOf('@media (prefers-reduced-motion: no-preference)'))
    expect(motion).toContain('.drip {')
  })

  it('reward: a snowflake, celebrated by doubling in size at equal time steps', () => {
    expect(rewardFor('exp_log')).toBe('snowflake')
    expect(REWARD_SHAPES.snowflake.length).toBe(2)
    // six arms, each with two side branches
    expect(REWARD_SHAPES.snowflake[0].d.match(/M/g)).toHaveLength(FLAKE_ARMS * 3)
    expect(CELEBRATION_STYLE.snowflake).toBe('grow')
    const s = mount(StarRow, { props: { stars: 2, world: 'exp_log' }, global: { plugins: [i18n] } })
    expect(s.attributes('data-reward')).toBe('snowflake')
    expect(s.attributes('aria-label')).toBe('2 of 3 stars')
    const c = mount(WorldCelebration, { props: { world: 'exp_log' } })
    expect(c.get('[data-testid="world-celebration"]').classes()).toContain('cele-grow')
    const css = read('../src/components/WorldCelebration.vue')
    const kf = css.match(/@keyframes cele-grow \{([\s\S]*?)\n\}/)![1]
    const scales = [...kf.matchAll(/(\d+)% \{[^}]*scale\(([\d.]+)\)/g)].map((m) => [Number(m[1]), Number(m[2])])
    // 25% → 0.5, 50% → 1, 75% → 2: equal steps, doubling
    expect(scales.filter(([p]) => p >= 25 && p <= 75)).toEqual([[25, 0.5], [50, 1], [75, 2]])
  })
})

describe('world 14 answers: fractions and negatives', () => {
  it('the minus key in world 14 (not for amounts that grow or decay)', () => {
    expect(negativesPossible('exp_log', 'log_2(1/8) = ?', 'log_basics')).toBe(true)
    expect(negativesPossible('exp_log', '2^x = 1/8 → x = ?', 'exponential_equations')).toBe(true)
    expect(negativesPossible('exp_log', '8^(−1/3) = ?', 'powers_exponent_rules')).toBe(true)
    expect(negativesPossible('exp_log', '3, −6, 12, … → S_5 = ?', 'series_sums')).toBe(true)
    expect(negativesPossible('exp_log', '1000 × 1.1^2 = ?', 'growth_decay')).toBe(false)
    // a fraction answer: the pad has both the minus and the fraction bar
    expect(keypadLayout({ input: 'fraction', decimal: ',', negatives: true }).keys).toEqual(expect.arrayContaining(['-', '/']))
    // …and the hint says a whole number, a fraction or a negative one is fine
    expect(inputHintKey('fraction', true, 'log_basics')).toBe('practice.hintFractionSigned')
    expect(inputHintKey('fraction', false)).toBe('practice.hintFraction')
    for (const loc of ['en', 'es', 'eu', 'ca', 'gl'] as const) {
      const msg = String(i18n.global.t('practice.hintFractionSigned', {}, { locale: loc }))
      expect(msg, loc).toContain('3/4')
      expect(msg, loc).toContain('−3/2')
    }
  })
})

describe('cycle 28 QA: scenery stays clear of nodes, lesson buttons and labels', () => {
  it.each(['summit', 'meadow', 'harbour', 'fairground', 'city'] as const)('%s: no sprite box touches a node, button or label (5 and 8 nodes)', (scene) => {
    for (const count of [5, 8]) {
      const boxes = protectedBoxes(count)
      for (const d of sceneLayout(scene, count).decor) {
        for (const b of boxes) {
          const hit = d.x + DECOR_HALF > b[0] && d.x - DECOR_HALF < b[2] && d.y + DECOR_HALF > b[1] && d.y - DECOR_HALF < b[3]
          expect(hit, `${scene}/${count} ${d.kind} @${d.x},${d.y}`).toBe(false)
        }
        expect(d.x - DECOR_HALF).toBeGreaterThanOrEqual(0)
        expect(d.x + DECOR_HALF).toBeLessThanOrEqual(600)
      }
    }
  })
})

describe('cycle 28 QA: powers with arbitrarily nested brackets', () => {
  it('((2^(x+1))^2)^3 is one power, no literal caret left', () => {
    const tk = parseMath('((2^(x+1))^2)^3')
    expect(tk).toHaveLength(1)
    expect(tk[0]).toMatchObject({ type: 'pow', base: '((2^(x+1))^2)', exp: '3' })
    const inner = parseMath('((2^(x+1))^2)')
    expect(inner.some((t: { type: string; text?: string }) => t.type === 'text' && (t.text ?? '').includes('^'))).toBe(false)
    expect(parseMath('(((a^(−2))^2)^3)^4')).toHaveLength(1)
    expect(parseMath('(a^(−2))^3')[0]).toMatchObject({ type: 'pow', base: '(a^(−2))', exp: '3' })
  })
})
