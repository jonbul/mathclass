// @deep: content updates (cycle 24, docs/API.md "Content updates"). An account older than the
// world 12 release (deep_news) gets the notice and the `is_new` marks; a new account (deep_7)
// gets neither. Seen/opened are per user, idempotent, validated, exported.
import { test, expect } from '@playwright/test'
import { anonymous, as, expectStatus, skills } from './support'

const ID = '2026-12-world-12'
const W12 = ['mean_median_mode', 'range_spread', 'read_charts', 'pie_charts', 'probability_basic', 'combined_events']
// Cycle 26: the extra skills, one `skills` update across five worlds (also new for deep_news).
const ID26 = '2026-12-extra-skills'
const EXTRA = ['money_change', 'time_clock', 'measurement_units', 'sequences', 'transformations']
const EXTRA_WORLDS = ['addition_subtraction', 'multiplication_division', 'percent_ratio', 'algebra_1', 'geometry']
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
      let now = newOf(await old.get('/curriculum'))
      // A `skills` update never makes a world new.
      expect(now.worlds).toEqual(['statistics'])
      expect(sorted(now.skills)).toEqual(sorted([...W12, ...EXTRA]))

      // A new account: no notice, nothing new.
      expect((await fresh.get('/content-updates/unseen')).some((u: any) => u.id === ID || u.id === ID26)).toBe(false)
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
      expect(newOf(await old.get('/curriculum')).worlds).toEqual(['statistics'])

      // Opened: a reported skill clears itself and the world; unknown/old keys are ignored.
      expect(await old.post('/content-updates/opened', { skill_keys: ['read_charts', 'count_to_20', 'nope'] })).toEqual({ marked: 1 })
      expect(await old.post('/content-updates/opened', { skill_keys: ['read_charts'] })).toEqual({ marked: 0 })
      now = newOf(await old.get('/curriculum'))
      expect(now.worlds).toEqual([])
      expect(sorted(now.skills)).toEqual(sorted([...W12.filter((k) => k !== 'read_charts'), ...EXTRA]))

      // Opening a lesson or starting a session opens the skill by itself.
      const ids = (await skills(old)).byKey
      await old.get(`/skills/${ids.pie_charts}/lesson`)
      await old.post(`/skills/${ids.combined_events}/sessions`)
      now = newOf(await old.get('/curriculum'))
      expect(sorted(now.skills)).toEqual(sorted(['mean_median_mode', 'probability_basic', 'range_spread', ...EXTRA]))

      // Cycle 26: opening an extra skill clears only that skill (its world was never new).
      expect(await old.post('/content-updates/opened', { skill_keys: ['sequences'] })).toEqual({ marked: 1 })
      expect(await old.post('/content-updates/opened', { world_keys: ['algebra_1'] })).toEqual({ marked: 0 })
      now = newOf(await old.get('/curriculum'))
      expect(sorted(now.skills)).toEqual(sorted(['mean_median_mode', 'probability_basic', 'range_spread', ...EXTRA.filter((k) => k !== 'sequences')]))
      expect(await old.post('/content-updates/seen', { ids: [ID26] })).toEqual({ marked: 1 })
      expect((await old.get('/content-updates/unseen')).some((u: any) => u.id === ID26)).toBe(false)

      // The fresh account's state is untouched by the old one's calls, and its own calls are no-ops.
      expect(await fresh.post('/content-updates/opened', { world_keys: ['statistics'] })).toEqual({ marked: 1 })
      expect(await fresh.post('/content-updates/seen', { ids: [ID] })).toEqual({ marked: 1 })

      // Export.
      const ex = await old.get('/me/export')
      expect(sorted(ex.content_updates.seen.map((s: any) => s.id))).toEqual(sorted([ID, ID26]))
      const opened = ex.content_updates.opened.map((o: any) => `${o.kind}:${o.key}`).sort()
      expect(opened).toEqual(['skill:combined_events', 'skill:pie_charts', 'skill:read_charts', 'skill:sequences'])
      for (const o of ex.content_updates.opened) expect(Date.parse(o.opened_at)).toBeGreaterThan(0)
    } finally {
      await Promise.all([old.dispose(), fresh.dispose(), anon.dispose()])
    }
  })
})
