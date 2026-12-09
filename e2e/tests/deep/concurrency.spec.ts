// @deep: concurrency. Parallel requests must count once: the same answer sent N times at once is
// stored once (one 200, the rest 400), parallel answers to different questions all count,
// parallel finishes of a session / daily challenge / exam give XP (or the pass) exactly once.
import { test, expect } from '@playwright/test'
import { answerAndCheck, as, expectStatus, me, sendAnswer, skills, solved, startPractice } from './support'

const N = 6

test.describe('concurrency @deep', () => {
  test('parallel answers and finishes on a practice session count once @deep', async () => {
    const api = await as('deep_conc')
    try {
      const skill = 'times_tables' // 3 stars → 2 XP per correct
      const s = await startPractice(api, skill)
      const base = `/sessions/${s.session_id}`
      // the same question, N times at once
      const q0 = s.questions[0]
      const same = await Promise.all(Array.from({ length: N }, () => sendAnswer(api, base, q0.id, solved(skill, q0))))
      const codes = same.map((r) => r.status()).sort()
      expect(codes.filter((c) => c === 200), `statuses ${codes}`).toHaveLength(1)
      expect(codes.filter((c) => c === 400)).toHaveLength(N - 1)
      // the other nine questions, all at once
      const rest = s.questions.slice(1)
      const many = await Promise.all(rest.map((q) => sendAnswer(api, base, q.id, solved(skill, q))))
      for (const r of many) await expectStatus(r, 200)
      const counts = await Promise.all(many.map((r) => r.json()))
      expect(counts.every((c) => c.correct === true)).toBe(true)
      expect(Math.max(...counts.map((c) => c.answered))).toBe(10)
      const rev = await api.get(`${base}/review`)
      expect(rev.answered).toBe(10)
      expect(rev.correct_count).toBe(10)
      // finish N times at once: one 200, XP once
      const xp0 = (await me(api)).xp
      const fins = await Promise.all(Array.from({ length: N }, () => api.raw('POST', `${base}/finish`)))
      const ok = fins.filter((r) => r.status() === 200)
      expect(ok, `finish statuses ${fins.map((r) => r.status())}`).toHaveLength(1)
      for (const r of fins.filter((r) => r.status() !== 200)) await expectStatus(r, 400, 'validation_error')
      const fin = await ok[0].json()
      expect(fin.xp_gained).toBe(20)
      expect((await me(api)).xp - xp0).toBe(20)
    } finally {
      await api.dispose()
    }
  })

  test('parallel daily start/finish and exam finish count once @deep', async () => {
    const api = await as('deep_3')
    try {
      const { byId } = await skills(api)
      const xp0 = (await me(api)).xp
      const starts = await Promise.all(Array.from({ length: N }, () => api.raw('POST', '/daily-challenge/start')))
      for (const r of starts) await expectStatus(r, 200)
      const ids = new Set((await Promise.all(starts.map((r) => r.json()))).map((b) => b.challenge_id))
      expect(ids.size, 'parallel starts must return one challenge').toBe(1)
      const d = await starts[0].json()
      const base = `/daily-challenge/${d.challenge_id}`
      await Promise.all(d.questions.map((q: any) => answerAndCheck(api, base, byId[q.skill_id], q, { hidden: true })))
      const fins = await Promise.all(Array.from({ length: N }, () => api.raw('POST', `${base}/finish`)))
      const ok = fins.filter((r) => r.status() === 200)
      expect(ok, `finish statuses ${fins.map((r) => r.status())}`).toHaveLength(1)
      const fin = await ok[0].json()
      expect(fin.xp_gained).toBe(50)
      expect((await me(api)).xp - xp0).toBe(50)

      // exam: parallel finish of a perfect exam → one pass, one badge
      const ex = await api.post('/worlds/addition_subtraction/exam/start')
      const eb = `/exams/${ex.exam_id}`
      await Promise.all(ex.questions.map((q: any) => answerAndCheck(api, eb, byId[q.skill_id], q, { hidden: true })))
      const efins = await Promise.all(Array.from({ length: N }, () => api.raw('POST', `${eb}/finish`)))
      const eok = efins.filter((r) => r.status() === 200)
      expect(eok, `exam finish statuses ${efins.map((r) => r.status())}`).toHaveLength(1)
      const ef = await eok[0].json()
      expect(ef.passed).toBe(true)
      const badges: any[] = (await api.get('/badges')).badges
      expect(badges.filter((b) => b.key === 'exam_passed')).toHaveLength(1)
      expect(badges.find((b) => b.key === 'exam_passed').earned_at).not.toBeNull()
      expect(ef.new_badges.map((b: any) => b.key)).toContain('exam_passed')
      expect((await me(api)).xp - xp0).toBe(50) // exams give no XP
    } finally {
      await api.dispose()
    }
  })
})
