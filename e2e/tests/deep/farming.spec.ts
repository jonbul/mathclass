// @deep: anti-farming rules of docs/API.md, on the run's own fresh users.
//  - practice XP: 10 per correct + 20 bonus for 3 stars; a replay of a skill that already had
//    3 stars gives 2 XP per correct and no bonus; finishing twice → 400; each question answered
//    once; 0 answered → 0 stars, 0 XP, not counted in sessions_played / streak;
//  - mistakes sessions: 2 XP per correct, never stars;
//  - the XP in /auth/me always moves by exactly the reported xp_gained.
import { test, expect } from '@playwright/test'
import { answerAndCheck, as, expectStatus, me, sendAnswer, skills, solved, startPractice, stats } from './support'

test.describe('anti-farming @deep', () => {
  test('practice XP, replays, double finish, empty sessions @deep', async () => {
    const api = await as('deep_1')
    try {
      const u0 = await me(api)
      expect(u0.xp).toBe(0)
      const st0 = await stats(api)

      // 1. first perfect session on count_to_20 (always unlocked): 10/correct + 20 bonus
      let s = await startPractice(api, 'count_to_20')
      let base = `/sessions/${s.session_id}`
      for (const q of s.questions) await answerAndCheck(api, base, 'count_to_20', q)
      // a second answer to an answered question is refused and changes nothing
      await expectStatus(await sendAnswer(api, base, s.questions[0].id, solved('count_to_20', s.questions[0])), 400, 'validation_error')
      let fin = await api.post(`${base}/finish`)
      expect(fin.correct_count).toBe(10)
      expect(fin.stars).toBe(3)
      expect(fin.xp_gained).toBe(120)
      expect(fin.total_xp).toBe(120)
      expect((await me(api)).xp).toBe(120)
      // finishing twice → 400, XP unchanged
      await expectStatus(await api.raw('POST', `${base}/finish`), 400, 'validation_error')
      expect((await me(api)).xp).toBe(120)

      // 2. replay of a mastered skill: 2 XP per correct, no bonus (even with 3 stars again)
      s = await startPractice(api, 'count_to_20')
      base = `/sessions/${s.session_id}`
      for (const q of s.questions) await answerAndCheck(api, base, 'count_to_20', q)
      fin = await api.post(`${base}/finish`)
      expect(fin.stars).toBe(3)
      expect(fin.xp_gained).toBe(20)
      expect((await me(api)).xp).toBe(140)

      // 3. a session finished with 0 answers: 0 stars, 0 XP, not counted
      const before = await stats(api)
      s = await startPractice(api, 'count_to_20')
      fin = await api.post(`/sessions/${s.session_id}/finish`)
      expect(fin.stars).toBe(0)
      expect(fin.xp_gained).toBe(0)
      expect((await me(api)).xp).toBe(140)
      const after = await stats(api)
      expect(after.sessions_played).toBe(before.sessions_played)
      expect(before.sessions_played).toBe((st0.sessions_played ?? 0) + 2)
      // answering it afterwards is refused
      await expectStatus(await sendAnswer(api, `/sessions/${s.session_id}`, s.questions[0].id, solved('count_to_20', s.questions[0])), 400)
      expect((await me(api)).xp).toBe(140)

      // 4. the next skill unlocked by the 3-star session; a first 2-star session there: 10/correct, no bonus
      s = await startPractice(api, 'before_after')
      base = `/sessions/${s.session_id}`
      for (const q of s.questions) await answerAndCheck(api, base, 'before_after', q, { wrong: q.index >= 8 })
      fin = await api.post(`${base}/finish`)
      expect(fin.correct_count).toBe(8)
      expect(fin.stars).toBe(2)
      expect(fin.xp_gained).toBe(80)
      expect((await me(api)).xp).toBe(220)
    } finally {
      await api.dispose()
    }
  })

  test('mistakes sessions: 2 XP per correct, topics fixed once @deep', async () => {
    const api = await as('deep_8')
    try {
      // make two wrong answers in practice (count_to_20), the rest right
      const s = await startPractice(api, 'count_to_20')
      const base = `/sessions/${s.session_id}`
      for (const q of s.questions) await answerAndCheck(api, base, 'count_to_20', q, { wrong: q.index < 2 })
      const fin = await api.post(`${base}/finish`)
      expect(fin.xp_gained).toBe(80) // 8 correct, 2 stars, first time
      const m = await api.get('/mistakes')
      expect(m.open_count).toBeGreaterThan(0)
      const xp0 = (await me(api)).xp
      const ms = await api.post('/mistakes/start')
      expect(ms.kind).toBe('mistakes')
      expect(ms.questions).toHaveLength(10)
      const mbase = `/sessions/${ms.session_id}`
      const { byId } = await skills(api)
      let fixed = 0
      for (const q of ms.questions) {
        const r: any = await answerAndCheck(api, mbase, byId[q.skill_id], q)
        expect(r.topic, 'mistakes answers carry their topic').toBeTruthy()
        if (r.topic.just_fixed) fixed++
      }
      const mf = await api.post(`${mbase}/finish`)
      expect(mf.kind).toBe('mistakes')
      expect(mf.stars).toBe(0)
      expect(mf.xp_gained).toBe(20)
      expect(mf.unlocked_skill_ids).toEqual([])
      expect(mf.topics_fixed.length).toBe(fixed)
      expect((await me(api)).xp - xp0).toBe(20)
      await expectStatus(await api.raw('POST', `${mbase}/finish`), 400, 'validation_error')
      expect((await me(api)).xp - xp0).toBe(20)
      const m2 = await api.get('/mistakes')
      expect(m2.fixed_total).toBe(fixed)
    } finally {
      await api.dispose()
    }
  })
})
