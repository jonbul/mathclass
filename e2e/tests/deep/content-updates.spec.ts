// @deep: content updates (cycle 24, docs/API.md "Content updates"). An account older than the
// world 12 release (deep_news) gets the notice and the `is_new` marks; a new account (deep_7)
// gets neither. Seen/opened are per user, idempotent, validated, exported.
import { test, expect } from '@playwright/test'
import { anonymous, as, expectStatus, skills } from './support'

const ID = '2026-12-world-12'
const W12 = ['mean_median_mode', 'range_spread', 'read_charts', 'pie_charts', 'probability_basic', 'combined_events']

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
      expect(n).toMatchObject({ kind: 'world', world_key: 'statistics', skill_keys: W12, date: '2026-12-10' })
      for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(n.title[l] && n.body[l]).toBeTruthy()
      expect(n.title.en).toContain('World 12')
      let now = newOf(await old.get('/curriculum'))
      expect(now.worlds).toEqual(['statistics'])
      expect(now.skills.sort()).toEqual([...W12].sort())

      // A new account: no notice, nothing new.
      expect((await fresh.get('/content-updates/unseen')).some((u: any) => u.id === ID)).toBe(false)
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
      expect(now.skills.sort()).toEqual(W12.filter((k) => k !== 'read_charts').sort())

      // Opening a lesson or starting a session opens the skill by itself.
      const ids = (await skills(old)).byKey
      await old.get(`/skills/${ids.pie_charts}/lesson`)
      await old.post(`/skills/${ids.combined_events}/sessions`)
      now = newOf(await old.get('/curriculum'))
      expect(now.skills.sort()).toEqual(['mean_median_mode', 'probability_basic', 'range_spread'])

      // The fresh account's state is untouched by the old one's calls, and its own calls are no-ops.
      expect(await fresh.post('/content-updates/opened', { world_keys: ['statistics'] })).toEqual({ marked: 1 })
      expect(await fresh.post('/content-updates/seen', { ids: [ID] })).toEqual({ marked: 1 })

      // Export.
      const ex = await old.get('/me/export')
      expect(ex.content_updates.seen.map((s: any) => s.id)).toEqual([ID])
      const opened = ex.content_updates.opened.map((o: any) => `${o.kind}:${o.key}`).sort()
      expect(opened).toEqual(['skill:combined_events', 'skill:pie_charts', 'skill:read_charts'])
      for (const o of ex.content_updates.opened) expect(Date.parse(o.opened_at)).toBeGreaterThan(0)
    } finally {
      await Promise.all([old.dispose(), fresh.dispose(), anon.dispose()])
    }
  })
})
