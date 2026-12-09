// @deep: every skill, every question kind, judged by the server against the independent solver.
// For each skill (user deep_all: every skill unlocked with 3 stars) E2E_DEEP_SESSIONS practice
// sessions (default 3) are started; every question is solved by lib/solver (never from the
// server's answer) and sent; the verdict must be "correct". In each session one question (a
// different index each time) gets a well-formed WRONG answer instead, which must be judged wrong,
// so a checker that accepts anything is caught as well as one that rejects right answers (the
// wrong answer goes to a different kind/input each session: choice, typed, match, order, line).
// The review after finishing must agree with the verdicts.
import { test, expect } from '@playwright/test'
import { SOLVER_SKILLS } from '../../lib/solver'
import { answerAndCheck, as, describe as show, expectStatus, solved, startPractice } from './support'

const SESSIONS = Math.max(1, Number(process.env.E2E_DEEP_SESSIONS ?? 3))

test.describe.configure({ mode: 'parallel' })

test.describe('every skill is judged right by the server @deep', () => {
  for (const skill of SOLVER_SKILLS) {
    test(`${skill} @deep`, async () => {
      const api = await as('deep_all')
      try {
        const kinds = new Set<string>()
        const wrongKinds = new Set<string>()
        for (let s = 0; s < SESSIONS; s++) {
          const sess = await startPractice(api, skill)
          expect(sess.total).toBe(10)
          expect(sess.questions).toHaveLength(10)
          // the wrong answer goes to a question of a kind not wrong-tested yet in this skill
          // (choice, typed, match, …), so each kind's checker must also say "wrong"
          const fresh = sess.questions.filter((q) => !wrongKinds.has(`${q.kind}/${q.input}`))
          const pool = fresh.length ? fresh : sess.questions
          const wrongIdx = pool[Math.floor(Math.random() * pool.length)].index
          const wq = sess.questions[wrongIdx]
          wrongKinds.add(`${wq.kind}/${wq.input}`)
          const base = `/sessions/${sess.session_id}`
          let correct = 0
          for (const q of sess.questions) {
            kinds.add(q.kind)
            const wrong = q.index === wrongIdx
            const r = await answerAndCheck(api, base, skill, q, { wrong })
            if (!wrong) correct++
            expect(r.correct_count).toBe(correct)
            expect(r.answered).toBe(q.index + 1)
            // practice reveals the answer after answering: it must be present
            expect(r.correct_answer, show(skill, q)).not.toBeNull()
          }
          const fin = await api.post(`${base}/finish`)
          expect(fin.correct_count).toBe(9)
          expect(fin.total).toBe(10)
          // 9/10 on a skill that already had 3 stars: stars kept at 2 for this session, 2 XP each
          expect(fin.stars).toBe(2)
          expect(fin.xp_gained).toBe(18)
          const review = await api.get(`${base}/review`)
          expect(review.finished).toBe(true)
          expect(review.correct_count).toBe(9)
          for (const rq of review.questions) {
            const q = sess.questions[rq.index]
            expect(rq.id).toBe(q.id)
            expect(rq.correct, show(skill, q)).toBe(rq.index !== wrongIdx)
            if (rq.index !== wrongIdx) expect(rq.your_answer).toBe(solved(skill, q).trim())
          }
          // answering a finished session is refused
          await expectStatus(
            await api.raw('POST', `${base}/answer`, { question_id: sess.questions[0].id, answer: '1' }),
            400,
          )
        }
        test.info().annotations.push({ type: 'kinds', description: [...kinds].sort().join(',') })
        test.info().annotations.push({ type: 'wrong-tested', description: [...wrongKinds].sort().join(',') })
      } finally {
        await api.dispose()
      }
    })
  }
})
