// @deep: world exams, daily challenge and duels solved by the independent solver.
//  - every per-answer response has correct_answer / explanation / diagnosis null (the review
//    reveals them only afterwards);
//  - the verdicts match the solver; a perfect exam passes and unlocks the world; no XP, stars
//    or sessions from exams and duels; the daily reward is paid once (50 XP for ≥7/8);
//  - both duel players get identical questions; results stay private until the duel is over.
import { test, expect } from '@playwright/test'
import { answerAndCheck, as, expectQuestionShape, expectStatus, me, skills, solved, startPractice, stats } from './support'

function sendAnswerIdx(api: any, base: string, q: any, skill: string, index: number) {
  return api.raw('POST', `${base}/answer`, { question_id: q.id, answer: solved(skill, q), question_index: index })
}

test.describe('exam, daily, duel @deep', () => {
  test('a perfect world exam passes, answers hidden until the review @deep', async () => {
    const api = await as('deep_6')
    try {
      const { byId } = await skills(api)
      const u0 = await me(api)
      const st0 = await stats(api)
      // Cycle 31: an exam skips its own world; world 2's exam needs world 2 to be reached.
      const status = await api.get('/worlds/addition_subtraction/exam')
      expect(status.available).toBe(false)
      expect(status.reason).toBe('previous_world_locked')
      expect((await api.get('/worlds/numbers/exam')).available).toBe(true) // world 1 has an exam too
      const ex = await api.post('/worlds/numbers/exam/start')
      expect(ex.total).toBe(12)
      expect(ex.questions).toHaveLength(12)
      const base = `/exams/${ex.exam_id}`
      for (const q of ex.questions) {
        expectQuestionShape(q)
        await answerAndCheck(api, base, byId[q.skill_id], q, { hidden: true })
      }
      // while running, the review shows answered questions but no explanation/diagnosis
      const running = await api.get(`${base}/review`)
      expect(running.passed).toBeNull()
      for (const rq of running.questions) {
        expect(rq.explanation).toBeNull()
        expect(rq.diagnosis).toBeNull()
      }
      const fin = await api.post(`${base}/finish`)
      expect(fin.correct_count).toBe(12)
      expect(fin.passed).toBe(true)
      expect(fin.unlocked_skill_ids.length).toBeGreaterThan(0)
      // Cycle 31: passing world 1's exam skips world 1 and opens world 2 (0 stars everywhere).
      const cur = await api.get('/curriculum')
      const w1 = cur.worlds.find((w: any) => w.key === 'numbers')
      const w2 = cur.worlds.find((w: any) => w.key === 'addition_subtraction')
      expect(w1.unlocked_by_exam).toBe(true)
      expect(w1.skills.every((s: any) => s.unlocked && s.stars === 0)).toBe(true)
      expect(w2.unlocked).toBe(true)
      expect(w2.skills[0].unlocked).toBe(true)
      expect(w2.skills[0].stars).toBe(0)
      expect(w2.skills.slice(1).every((s: any) => !s.unlocked)).toBe(true)
      expect(fin.unlocked_skill_ids).toContain(w2.skills[0].id)
      expect((await api.get('/worlds/addition_subtraction/exam')).available).toBe(true)
      for (const k of ['stars', 'xp_gained', 'level', 'streak_days', 'new_record']) expect(fin).not.toHaveProperty(k)
      await expectStatus(await api.raw('POST', `${base}/finish`), 400, 'validation_error')
      const u1 = await me(api)
      expect(u1.xp).toBe(u0.xp)
      expect(u1.streak_days).toBe(u0.streak_days)
      expect((await stats(api)).sessions_played).toBe(st0.sessions_played)
      await expectStatus(await api.raw('POST', '/worlds/numbers/exam/start'), 409, 'exam_not_needed')
      const review = await api.get(`${base}/review`)
      expect(review.questions.every((q: any) => q.correct === true && q.correct_answer !== null)).toBe(true)
    } finally {
      await api.dispose()
    }
  })

  test('answer with a wrong question_index -> 409 question_mismatch, not consumed @deep', async () => {
    const api = await as('deep_6') // unfinished practice session: no XP, no stats
    try {
      const s = await startPractice(api, 'count_to_20')
      const base = `/sessions/${s.session_id}`
      const [q0, q1, q2, q3] = s.questions
      // an answer written for question 0 sent against question 1's id: mismatch, nothing consumed
      const r = await api.raw('POST', `${base}/answer`, { question_id: q1.id, answer: '1', question_index: 0 })
      await expectStatus(r, 409, 'question_mismatch')
      expect((await r.json()).current_index).toBe(0)
      // no index (old clients) and the right index still work
      const a0 = await sendAnswerIdx(api, base, q0, 'count_to_20', 0)
      expect(a0.status()).toBe(200)
      await answerAndCheck(api, base, 'count_to_20', q1)
      const r2 = await api.raw('POST', `${base}/answer`, { question_id: q3.id, answer: '1', question_index: 2 })
      await expectStatus(r2, 409, 'question_mismatch')
      expect((await r2.json()).current_index).toBe(2)
      // the mismatch precedes the answer validation: a malformed answer is a mismatch too
      await expectStatus(await api.raw('POST', `${base}/answer`, { question_id: q2.id, answer: 'zz', question_index: 5 }), 409, 'question_mismatch')
    } finally {
      await api.dispose()
    }
  })

  test('daily challenge over every world: hidden answers, reward once @deep', async () => {
    const api = await as('deep_daily')
    try {
      const { byId } = await skills(api)
      const xp0 = (await me(api)).xp
      const d = await api.post('/daily-challenge/start')
      expect(d.total).toBe(8)
      const again = await api.post('/daily-challenge/start')
      expect(again.resumed).toBe(true)
      expect(again.challenge_id).toBe(d.challenge_id)
      expect(again.questions.map((q: any) => q.id)).toEqual(d.questions.map((q: any) => q.id))
      const base = `/daily-challenge/${d.challenge_id}`
      for (const q of d.questions) {
        expectQuestionShape(q)
        await answerAndCheck(api, base, byId[q.skill_id], q, { hidden: true })
      }
      const fin = await api.post(`${base}/finish`)
      expect(fin.correct_count).toBe(8)
      expect(fin.completed).toBe(true)
      expect(fin.xp_gained).toBe(50)
      expect((await me(api)).xp - xp0).toBe(50)
      await expectStatus(await api.raw('POST', `${base}/finish`), 400, 'validation_error')
      await expectStatus(await api.raw('POST', '/daily-challenge/start'), 409, 'daily_done')
      expect((await me(api)).xp - xp0).toBe(50)
      const st = await api.get('/daily-challenge')
      expect(st.state).toBe('done')
      expect(st.xp_gained).toBe(50)
    } finally {
      await api.dispose()
    }
  })

  test('duel: same questions for both, hidden answers, private result, no XP @deep', async () => {
    const a = await as('deep_duel_a')
    const b = await as('deep_duel_b')
    const outsider = await as('deep_5')
    try {
      const { byKey } = await skills(a)
      const ua = await me(a)
      const ub = await me(b)
      // a skill with interactive variants and figures-free maths, picked at random each run
      const pool = ['special_angles', 'function_values', 'derivative_power_rule', 'decimals_fractions', 'powers', 'evaluate_expressions']
      const skill = pool[Math.floor(Math.random() * pool.length)]
      const created = await a.json('POST', '/duels', { friend: (await b.get('/auth/me')).user.username, skill_id: byKey[skill] }, [201])
      const id = created.duel.id
      // the outsider cannot see or act on it
      for (const [m, p] of [['GET', `/duels/${id}`], ['GET', `/duels/${id}/review`], ['POST', `/duels/${id}/start`], ['POST', `/duels/${id}/accept`], ['POST', `/duels/${id}/finish`]] as const)
        await expectStatus(await outsider.raw(m, p, m === 'POST' ? {} : undefined), 404, 'not_found')
      // the challenged friend cannot see the questions before starting
      await expectStatus(await b.raw('GET', `/duels/${id}/review`), 409, 'duel_wrong_state')

      const pa = await a.post(`/duels/${id}/start`)
      const baseA = `/duels/${id}`
      let answeredA = 0
      for (const q of pa.questions) {
        expectQuestionShape(q)
        await answerAndCheck(a, baseA, skill, q, { hidden: true, wrong: q.index === 4 })
        answeredA++
      }
      const fa = await a.post(`/duels/${id}/finish`)
      expect(fa.correct_count).toBe(answeredA - 1)
      expect(fa.duel.status).toBe('pending')
      for (const k of ['stars', 'xp_gained', 'level', 'streak_days', 'new_record']) expect(fa).not.toHaveProperty(k)

      // B sees that A played, never A's numbers
      let viewB = (await b.get(`/duels/${id}`)).duel
      expect(viewB.friend_side.state).toBe('finished')
      expect(viewB.friend_side.correct_count).toBeNull()
      expect(viewB.friend_side.duration_ms).toBeNull()
      expect(viewB.outcome).toBeNull()

      await b.post(`/duels/${id}/accept`)
      const pb = await b.post(`/duels/${id}/start`)
      // identical questions, same order
      const shape = (qs: any[]) => qs.map((q) => JSON.stringify([q.id, q.kind, q.expression, q.choices, q.match, q.order, q.number_line, q.figure, q.prompt]))
      expect(shape(pb.questions)).toEqual(shape(pa.questions))
      for (const q of pb.questions) await answerAndCheck(b, baseA, skill, q, { hidden: true })
      // B's review before finishing: no friend results
      const rb = await b.get(`/duels/${id}/review`)
      expect(rb.questions.every((q: any) => q.friend_correct === null)).toBe(true)
      const fb = await b.post(`/duels/${id}/finish`)
      expect(fb.correct_count).toBe(10)
      expect(fb.duel.status).toBe('finished')
      expect(fb.duel.outcome).toBe('win')
      viewB = (await b.get(`/duels/${id}`)).duel
      expect(viewB.friend_side.correct_count).toBe(answeredA - 1)
      const ra = await a.get(`/duels/${id}/review`)
      expect(ra.questions.every((q: any) => q.friend_correct === true)).toBe(true)
      expect(ra.questions.filter((q: any) => q.correct === false).map((q: any) => q.index)).toEqual([4])
      // duels give no XP
      expect((await me(a)).xp).toBe(ua.xp)
      expect((await me(b)).xp).toBe(ub.xp)
      await expectStatus(await outsider.raw('GET', `/duels/${id}/review`), 404, 'not_found')
    } finally {
      await Promise.all([a.dispose(), b.dispose(), outsider.dispose()])
    }
  })
})
