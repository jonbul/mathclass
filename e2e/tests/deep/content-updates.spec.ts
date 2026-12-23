// @deep: content updates (cycle 24, docs/API.md "Content updates"). An account older than the
// world 12 release (deep_news; World 13 since cycle 27, World 14 since cycle 28, World 15 since cycle 29, World 16 since cycle 30) gets the notice and the `is_new` marks; a new account (deep_7)
// gets neither. Seen/opened are per user, idempotent, validated, exported.
import { test, expect } from '@playwright/test'
import { anonymous, as, expectStatus, skills } from './support'

const ID = '2026-12-world-12'
const W12 = ['mean_median_mode', 'range_spread', 'read_charts', 'pie_charts', 'probability_basic', 'combined_events']
// Cycle 26: the extra skills, one `skills` update across five worlds (also new for deep_news).
const ID26 = '2026-12-extra-skills'
const EXTRA = ['money_change', 'time_clock', 'measurement_units', 'sequences', 'transformations']
const EXTRA_WORLDS = ['addition_subtraction', 'multiplication_division', 'percent_ratio', 'algebra_1', 'geometry']
// Cycle 27: World 13, a `world` update (the newest: first in the unseen list).
const ID27 = '2026-12-world-13'
const W13 = ['distance_midpoint', 'line_equations', 'circles_plane', 'vectors_basic', 'vector_length_dot']

const ID28 = '2026-12-world-14'
const W14 = ['powers_exponent_rules', 'log_basics', 'exponential_equations', 'growth_decay', 'series_sums']
const ID29 = '2026-12-world-15'
const W15 = ['product_quotient_rule', 'chain_rule', 'optimisation', 'area_under_curve', 'differential_equations_intro']
const ID30 = '2026-12-world-16'
const W16 = ['sets_venn', 'logic_truth_tables', 'matrix_operations', 'matrix_multiplication', 'determinants_systems']
// Cycle 37: one `skills` entry (triangle_angle_sum in world 8).
const ID37 = '2026-12-triangle-angles'
const W37 = ['triangle_angle_sum']
// Cycle 45: the everyday word problems, one `skills` entry over six worlds, the newest.
const ID45 = '2026-12-word-problems'
const W45 = ['problems_add_sub', 'problems_mul_div', 'problems_fractions', 'problems_percent', 'problems_equations', 'problems_geometry']
// Cycle 46: World 17.
const ID46 = '2026-12-world-17'
const W17 = ['linear_systems_three', 'ruffini_division', 'higher_degree_equations', 'biquadratic_equations', 'rational_equations', 'irrational_equations', 'nonlinear_systems']
// Cycle 48: World 18.
const ID48 = '2026-12-world-18'
const W18 = ['function_domain', 'limits_infinity', 'asymptotes', 'growth_intervals', 'curvature_inflection', 'complete_graph', 'area_between_curves']
// Cycle 49: linear programming, three skills at the end of World 17, the newest.
const ID49 = '2026-12-linear-programming'
const W49 = ['linear_inequalities_plane', 'feasible_region', 'linear_programming']
const sorted = (xs: string[]) => [...xs].sort()

type Cur = { worlds: { key: string; is_new: boolean; skills: { key: string; is_new: boolean }[] }[] }
const newOf = (cur: Cur) => ({
  worlds: cur.worlds.filter((w) => w.is_new).map((w) => w.key),
  skills: cur.worlds.flatMap((w) => w.skills.filter((s) => s.is_new).map((s) => s.key)),
})

test.describe('content updates @deep', () => {
  test('notice, is_new, seen and opened for an old account; nothing for a new one @deep', async () => {
    const old = await as('deep_news')
    const fresh = await as('deep_7')
    const anon = await anonymous()
    try {
      for (const [m, p] of [
        ['GET', '/content-updates/unseen'],
        ['POST', '/content-updates/seen'],
        ['POST', '/content-updates/opened'],
      ] as const) {
        await expectStatus(await anon.raw(m, p, m === 'POST' ? { ids: [] } : undefined), 401)
      }

      // The old account: the notice and every world 12 node is new.
      const unseen = await old.get('/content-updates/unseen')
      expect(Array.isArray(unseen)).toBe(true)
      const n = unseen.find((u: any) => u.id === ID)
      expect(n, JSON.stringify(unseen)).toBeTruthy()
      expect(n).toMatchObject({ kind: 'world', world_key: 'statistics', skill_keys: W12, date: '2026-12-09' })
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n.title[l] && n.body[l]).toBeTruthy()
      expect(n.title.en).toContain('World 12')
      const n26 = unseen.find((u: any) => u.id === ID26)
      expect(n26, JSON.stringify(unseen)).toBeTruthy()
      expect(n26).toMatchObject({ kind: 'skills', world_key: 'addition_subtraction', skill_keys: EXTRA, skill_worlds: EXTRA_WORLDS })
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n26.title[l] && n26.body[l]).toBeTruthy()
      expect(n26.body.ca).not.toContain("'")
      const n27 = unseen.find((u: any) => u.id === ID27)
      expect(n27, JSON.stringify(unseen)).toBeTruthy()
      expect(n27).toMatchObject({ kind: 'world', world_key: 'coordinates', skill_keys: W13, date: '2026-12-10' })
      expect(n27.skill_worlds).toEqual(W13.map(() => 'coordinates'))
      expect(n27.title.en).toContain('World 13')
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n27.title[l] && n27.body[l]).toBeTruthy()
      expect(n27.body.ca + n27.title.ca).not.toContain("'")
      const n28 = unseen.find((u: any) => u.id === ID28)
      expect(n28, JSON.stringify(unseen)).toBeTruthy()
      expect(n28).toMatchObject({ kind: 'world', world_key: 'exp_log', skill_keys: W14, date: '2026-12-10' })
      expect(n28.skill_worlds).toEqual(W14.map(() => 'exp_log'))
      expect(n28.title.en).toContain('World 14')
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n28.title[l] && n28.body[l]).toBeTruthy()
      expect(n28.body.ca + n28.title.ca).not.toContain("'")
      const n29 = unseen.find((u: any) => u.id === ID29)
      expect(n29, JSON.stringify(unseen)).toBeTruthy()
      expect(n29).toMatchObject({ kind: 'world', world_key: 'adv_calculus', skill_keys: W15, date: '2026-12-10' })
      expect(n29.skill_worlds).toEqual(W15.map(() => 'adv_calculus'))
      expect(n29.title.en).toContain('World 15')
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n29.title[l] && n29.body[l]).toBeTruthy()
      expect(n29.body.ca + n29.title.ca).not.toContain("'")
      const n30 = unseen.find((u: any) => u.id === ID30)
      expect(n30, JSON.stringify(unseen)).toBeTruthy()
      expect(n30).toMatchObject({ kind: 'world', world_key: 'logic_matrices', skill_keys: W16, date: '2026-12-11' })
      expect(n30.skill_worlds).toEqual(W16.map(() => 'logic_matrices'))
      expect(n30.title.en).toContain('World 16')
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n30.title[l] && n30.body[l]).toBeTruthy()
      expect(n30.body.ca + n30.title.ca).not.toContain("'")
      const n37 = unseen.find((u: any) => u.id === ID37)
      expect(n37, JSON.stringify(unseen)).toBeTruthy()
      expect(n37).toMatchObject({ kind: 'skills', skill_keys: W37 })
      expect(n37.skill_worlds).toEqual(['geometry'])
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n37.title[l] && n37.body[l]).toBeTruthy()
      expect(n37.body.ca + n37.title.ca).not.toContain("'")
      const n45 = unseen.find((u: any) => u.id === ID45)
      expect(n45, JSON.stringify(unseen)).toBeTruthy()
      expect(n45).toMatchObject({ kind: 'skills', world_key: 'addition_subtraction', skill_keys: W45 })
      expect(n45.skill_worlds).toEqual(['addition_subtraction', 'multiplication_division', 'fractions_decimals', 'percent_ratio', 'algebra_1', 'geometry'])
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n45.title[l] && n45.body[l]).toBeTruthy()
      const n46 = unseen.find((u: any) => u.id === ID46)
      expect(n46, JSON.stringify(unseen)).toBeTruthy()
      expect(n46).toMatchObject({ kind: 'world', world_key: 'algebra_3', skill_keys: W17 })
      expect(n46.skill_worlds).toEqual(W17.map(() => 'algebra_3'))
      expect(n46.title.en).toContain('World 17')
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n46.title[l] && n46.body[l]).toBeTruthy()
      const n48 = unseen.find((u: any) => u.id === ID48)
      expect(n48, JSON.stringify(unseen)).toBeTruthy()
      expect(n48).toMatchObject({ kind: 'world', world_key: 'function_study', skill_keys: W18 })
      expect(n48.title.en).toContain('World 18')
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n48.title[l] && n48.body[l]).toBeTruthy()
      const n49 = unseen.find((u: any) => u.id === ID49)
      expect(n49, JSON.stringify(unseen)).toBeTruthy()
      expect(n49).toMatchObject({ kind: 'skills', world_key: 'algebra_3', skill_keys: W49 })
      expect(n49.skill_worlds).toEqual(W49.map(() => 'algebra_3'))
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n49.title[l] && n49.body[l]).toBeTruthy()
      // Newest first.
      expect(unseen.map((u: any) => u.id).slice(0, 11)).toEqual([ID49, ID48, ID46, ID45, ID37, ID30, ID29, ID28, ID27, ID26, ID])
      let now = newOf(await old.get('/curriculum'))
      // A `skills` update never makes a world new.
      expect(sorted(now.worlds)).toEqual(['adv_calculus', 'algebra_3', 'coordinates', 'exp_log', 'function_study', 'logic_matrices', 'statistics'])
      expect(sorted(now.skills)).toEqual(sorted([...W12, ...EXTRA, ...W13, ...W14, ...W15, ...W16, ...W37, ...W45, ...W17, ...W18, ...W49]))

      // A new account: no notice, nothing new.
      expect((await fresh.get('/content-updates/unseen')).some((u: any) => [ID, ID26, ID27, ID28, ID29, ID30, ID37, ID45, ID46, ID48, ID49].includes(u.id))).toBe(false)
      expect(newOf(await fresh.get('/curriculum'))).toEqual({ worlds: [], skills: [] })

      // Validation.
      await expectStatus(await old.raw('POST', '/content-updates/seen', { ids: Array(101).fill(ID) }), 400, 'validation_error')
      await expectStatus(await old.raw('POST', '/content-updates/seen', { ids: ['x'.repeat(65)] }), 400, 'validation_error')
      await expectStatus(await old.raw('POST', '/content-updates/seen', {}), 400)
      await expectStatus(
        await old.raw('POST', '/content-updates/opened', { world_keys: Array(60).fill('statistics'), skill_keys: Array(41).fill('read_charts') }),
        400,
        'validation_error',
      )

      // Seen: once, unknown ids ignored; the notice goes, is_new stays.
      expect(await old.post('/content-updates/seen', { ids: [ID, 'nope', ID] })).toEqual({ marked: 1 })
      expect(await old.post('/content-updates/seen', { ids: [ID] })).toEqual({ marked: 0 })
      expect((await old.get('/content-updates/unseen')).some((u: any) => u.id === ID)).toBe(false)
      expect(sorted(newOf(await old.get('/curriculum')).worlds)).toEqual(['adv_calculus', 'algebra_3', 'coordinates', 'exp_log', 'function_study', 'logic_matrices', 'statistics'])

      // Opened: a reported skill clears itself and the world; unknown/old keys are ignored.
      expect(await old.post('/content-updates/opened', { skill_keys: ['read_charts', 'count_to_20', 'nope'] })).toEqual({ marked: 1 })
      expect(await old.post('/content-updates/opened', { skill_keys: ['read_charts'] })).toEqual({ marked: 0 })
      now = newOf(await old.get('/curriculum'))
      expect(sorted(now.worlds)).toEqual(['adv_calculus', 'algebra_3', 'coordinates', 'exp_log', 'function_study', 'logic_matrices'])
      expect(sorted(now.skills)).toEqual(sorted([...W12.filter((k) => k !== 'read_charts'), ...EXTRA, ...W13, ...W14, ...W15, ...W16, ...W37, ...W45, ...W17, ...W18, ...W49]))

      // Opening a lesson or starting a session opens the skill by itself.
      const ids = (await skills(old)).byKey
      await old.get(`/skills/${ids.pie_charts}/lesson`)
      await old.post(`/skills/${ids.combined_events}/sessions`)
      now = newOf(await old.get('/curriculum'))
      expect(sorted(now.skills)).toEqual(sorted(['mean_median_mode', 'probability_basic', 'range_spread', ...EXTRA, ...W13, ...W14, ...W15, ...W16, ...W37, ...W45, ...W17, ...W18, ...W49]))

      // Cycle 26: opening an extra skill clears only that skill (its world was never new).
      expect(await old.post('/content-updates/opened', { skill_keys: ['sequences'] })).toEqual({ marked: 1 })
      expect(await old.post('/content-updates/opened', { world_keys: ['algebra_1'] })).toEqual({ marked: 0 })
      now = newOf(await old.get('/curriculum'))
      expect(sorted(now.skills)).toEqual(sorted(['mean_median_mode', 'probability_basic', 'range_spread', ...EXTRA.filter((k) => k !== 'sequences'), ...W13, ...W14, ...W15, ...W16, ...W37, ...W45, ...W17, ...W18, ...W49]))
      expect(await old.post('/content-updates/seen', { ids: [ID26] })).toEqual({ marked: 1 })
      expect((await old.get('/content-updates/unseen')).some((u: any) => u.id === ID26)).toBe(false)

      // Cycle 27: opening the World 13 world clears the world mark only; a skill clears itself.
      expect(await old.post('/content-updates/opened', { world_keys: ['coordinates'] })).toEqual({ marked: 1 })
      now = newOf(await old.get('/curriculum'))
      expect(sorted(now.worlds)).toEqual(['adv_calculus', 'algebra_3', 'exp_log', 'function_study', 'logic_matrices'])
      expect(await old.post('/content-updates/opened', { skill_keys: ['vectors_basic'] })).toEqual({ marked: 1 })
      now = newOf(await old.get('/curriculum'))
      expect(now.skills.filter((k) => W13.includes(k)).sort()).toEqual(sorted(W13.filter((k) => k !== 'vectors_basic')))
      expect(await old.post('/content-updates/seen', { ids: [ID27] })).toEqual({ marked: 1 })
      expect((await old.get('/content-updates/unseen')).some((u: any) => u.id === ID27)).toBe(false)

      // Cycle 28: the same for World 14.
      expect(await old.post('/content-updates/opened', { world_keys: ['exp_log'] })).toEqual({ marked: 1 })
      now = newOf(await old.get('/curriculum'))
      expect(now.worlds).toEqual(['adv_calculus', 'logic_matrices', 'algebra_3', 'function_study'])
      expect(await old.post('/content-updates/opened', { skill_keys: ['log_basics'] })).toEqual({ marked: 1 })
      now = newOf(await old.get('/curriculum'))
      expect(now.skills.filter((k) => W14.includes(k)).sort()).toEqual(sorted(W14.filter((k) => k !== 'log_basics')))
      expect(await old.post('/content-updates/seen', { ids: [ID28] })).toEqual({ marked: 1 })
      expect((await old.get('/content-updates/unseen')).some((u: any) => u.id === ID28)).toBe(false)

      // Cycle 29: the same for World 15.
      expect(await old.post('/content-updates/opened', { world_keys: ['adv_calculus'] })).toEqual({ marked: 1 })
      now = newOf(await old.get('/curriculum'))
      expect(now.worlds).toEqual(['logic_matrices', 'algebra_3', 'function_study'])
      expect(await old.post('/content-updates/opened', { skill_keys: ['chain_rule'] })).toEqual({ marked: 1 })
      now = newOf(await old.get('/curriculum'))
      expect(now.skills.filter((k) => W15.includes(k)).sort()).toEqual(sorted(W15.filter((k) => k !== 'chain_rule')))
      expect(await old.post('/content-updates/seen', { ids: [ID29] })).toEqual({ marked: 1 })
      expect((await old.get('/content-updates/unseen')).some((u: any) => u.id === ID29)).toBe(false)

      // Cycle 30: the same for World 16.
      expect(await old.post('/content-updates/opened', { world_keys: ['logic_matrices'] })).toEqual({ marked: 1 })
      now = newOf(await old.get('/curriculum'))
      expect(now.worlds).toEqual(['algebra_3', 'function_study'])
      expect(await old.post('/content-updates/opened', { skill_keys: ['matrix_operations'] })).toEqual({ marked: 1 })
      now = newOf(await old.get('/curriculum'))
      expect(now.skills.filter((k) => W16.includes(k)).sort()).toEqual(sorted(W16.filter((k) => k !== 'matrix_operations')))
      expect(await old.post('/content-updates/seen', { ids: [ID30] })).toEqual({ marked: 1 })
      expect((await old.get('/content-updates/unseen')).some((u: any) => u.id === ID30)).toBe(false)

      // Cycle 37: the new skill clears itself when opened; its world was never new.
      expect(sorted(newOf(await old.get('/curriculum')).skills)).toContain('triangle_angle_sum')
      expect(await old.post('/content-updates/opened', { skill_keys: ['triangle_angle_sum'] })).toEqual({ marked: 1 })
      expect(newOf(await old.get('/curriculum')).skills).not.toContain('triangle_angle_sum')
      expect(await old.post('/content-updates/seen', { ids: [ID37] })).toEqual({ marked: 1 })
      expect((await old.get('/content-updates/unseen')).some((u: any) => u.id === ID37)).toBe(false)
      expect(await old.post('/content-updates/seen', { ids: [ID45] })).toEqual({ marked: 1 })

      // Cycle 46: the same for World 17.
      expect(await old.post('/content-updates/opened', { world_keys: ['algebra_3'] })).toEqual({ marked: 1 })
      expect(newOf(await old.get('/curriculum')).worlds).toEqual(['function_study'])
      expect(await old.post('/content-updates/seen', { ids: [ID46] })).toEqual({ marked: 1 })

      // Cycle 48: the same for World 18.
      expect(await old.post('/content-updates/opened', { world_keys: ['function_study'] })).toEqual({ marked: 1 })
      expect(newOf(await old.get('/curriculum')).worlds).toEqual([])
      expect(await old.post('/content-updates/seen', { ids: [ID48] })).toEqual({ marked: 1 })
      expect(await old.post('/content-updates/seen', { ids: [ID49] })).toEqual({ marked: 1 })

      // The fresh account's state is untouched by the old one's calls, and its own calls are no-ops.
      expect(await fresh.post('/content-updates/opened', { world_keys: ['statistics'] })).toEqual({ marked: 1 })
      expect(await fresh.post('/content-updates/seen', { ids: [ID] })).toEqual({ marked: 1 })

      // Export.
      const ex = await old.get('/me/export')
      expect(sorted(ex.content_updates.seen.map((s: any) => s.id))).toEqual(sorted([ID, ID26, ID27, ID28, ID29, ID30, ID37, ID45, ID46, ID48, ID49]))
      const opened = ex.content_updates.opened.map((o: any) => `${o.kind}:${o.key}`).sort()
      expect(opened).toEqual(['skill:chain_rule', 'skill:combined_events', 'skill:log_basics', 'skill:matrix_operations', 'skill:pie_charts', 'skill:read_charts', 'skill:sequences', 'skill:triangle_angle_sum', 'skill:vectors_basic', 'world:adv_calculus', 'world:algebra_3', 'world:coordinates', 'world:exp_log', 'world:function_study', 'world:logic_matrices'])
      for (const o of ex.content_updates.opened) expect(Date.parse(o.opened_at)).toBeGreaterThan(0)
    } finally {
      await Promise.all([old.dispose(), fresh.dispose(), anon.dispose()])
    }
  })
})
