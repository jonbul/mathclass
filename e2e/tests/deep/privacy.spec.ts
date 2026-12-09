// @deep: privacy. User B (deep_5) gets 404 on user A's (deep_4) practice and mistakes sessions,
// exams, daily challenges and their reviews — exactly like an unknown id — and cannot change
// them; anonymous calls get 401 everywhere; B's data export contains nothing of A. Duels: see
// modes.spec.ts (an outsider gets 404 on a duel between two friends).
import { test, expect } from '@playwright/test'
import { Api, anonymous, answerAndCheck, as, expectStatus, runUser, startPractice } from './support'

const UNKNOWN = '00000000-0000-0000-0000-000000000000'

test.describe('privacy @deep', () => {
  test('cross-user 404 and anonymous 401 on sessions, mistakes, exams, daily, exports @deep', async () => {
    const A = await as('deep_4')
    const B = await as('deep_5')
    const anon = await anonymous()
    try {
      const userA = runUser('deep_4')
      // A: a practice session (one wrong answer → a mistake topic), a mistakes session, a running
      // exam and a running daily challenge
      const s = await startPractice(A, 'count_to_20')
      for (const q of s.questions.slice(0, 3)) await answerAndCheck(A, `/sessions/${s.session_id}`, 'count_to_20', q, { wrong: q.index === 0 })
      const done = await startPractice(A, 'count_to_20')
      await answerAndCheck(A, `/sessions/${done.session_id}`, 'count_to_20', done.questions[0], { wrong: true })
      await A.post(`/sessions/${done.session_id}/finish`)
      const ms = await A.post('/mistakes/start')
      const ex = await A.post('/worlds/addition_subtraction/exam/start')
      const d = await A.post('/daily-challenge/start')

      const resources: { name: string; base: string; q: string }[] = [
        { name: 'practice session', base: `/sessions/${s.session_id}`, q: s.questions[5].id },
        { name: 'finished session', base: `/sessions/${done.session_id}`, q: done.questions[1].id },
        { name: 'mistakes session', base: `/sessions/${ms.session_id}`, q: ms.questions[0].id },
        { name: 'exam', base: `/exams/${ex.exam_id}`, q: ex.questions[0].id },
        { name: 'daily challenge', base: `/daily-challenge/${d.challenge_id}`, q: d.questions[0].id },
      ]
      for (const r of resources) {
        const calls: [string, string, unknown?][] = [
          ['GET', `${r.base}/review`],
          ['POST', `${r.base}/answer`, { question_id: r.q, answer: '1' }],
          ['POST', `${r.base}/finish`, {}],
        ]
        for (const [m, p, data] of calls) {
          const rb = await B.raw(m, p, data)
          await expectStatus(rb, 404, 'not_found')
          // same answer as for an id that does not exist at all
          const ru = await B.raw(m, p.replace(/\/(sessions|exams|daily-challenge)\/[^/]+/, `/$1/${UNKNOWN}`), data)
          await expectStatus(ru, 404, 'not_found')
          await expectStatus(await anon.raw(m, p, data), 401)
        }
      }
      // A's things are untouched: nothing answered/finished by B's calls
      const rev = await A.get(`/sessions/${s.session_id}/review`)
      expect(rev.answered).toBe(3)
      expect(rev.finished).toBe(false)
      expect((await A.get(`/exams/${ex.exam_id}/review`)).answered).toBe(0)
      expect((await A.get(`/daily-challenge/${d.challenge_id}/review`)).answered).toBe(0)
      expect((await A.get(`/sessions/${ms.session_id}/review`)).answered).toBe(0)

      // B's own lists never show A's data
      const mB = await B.get('/mistakes')
      expect(mB.topics).toEqual([])
      const exportB = await B.raw('GET', '/me/export')
      expect(exportB.status()).toBe(200)
      const textB = await exportB.text()
      expect(textB).not.toContain(userA.username)
      expect(textB).not.toContain(userA.email)
      for (const id of [s.session_id, done.session_id, ms.session_id, ex.exam_id, d.challenge_id]) expect(textB).not.toContain(id)
      // A's export has A's data and no password hash or tokens
      const exportA = await A.get('/me/export')
      expect(exportA.profile.username).toBe(userA.username)
      expect(exportA.sessions.total).toBeGreaterThanOrEqual(3)
      const textA = JSON.stringify(exportA)
      expect(textA).not.toMatch(/argon2|password_hash|token/i)
      expect(textA).not.toContain(userA.token!)
      // not friends: no duel, no duel skills
      await expectStatus(await B.raw('POST', '/duels', { friend: userA.username, skill_id: 1 }), 403, 'not_friends')
      await expectStatus(await B.raw('GET', `/duels/skills?friend=${userA.username}`), 403, 'not_friends')

      // anonymous: every personal endpoint is 401
      for (const [m, p] of [
        ['GET', '/auth/me'], ['GET', '/me/export'], ['GET', '/me/stats'], ['GET', '/curriculum'],
        ['GET', '/mistakes'], ['POST', '/mistakes/start'], ['GET', '/daily-challenge'], ['POST', '/daily-challenge/start'],
        ['GET', '/duels'], ['POST', '/duels'], ['GET', '/friends'], ['POST', '/skills/1/sessions'],
        ['GET', '/worlds/addition_subtraction/exam'], ['POST', '/worlds/addition_subtraction/exam/start'],
        ['GET', `/duels/${UNKNOWN}`], ['GET', `/sessions/${UNKNOWN}/review`], ['DELETE', '/me'],
      ] as const) {
        await expectStatus(await anon.raw(m, p, m === 'GET' ? undefined : {}), 401)
      }
      // a forged cookie is anonymous too
      const forged = await Api.as({ token: 'not-a-real-token' })
      await expectStatus(await forged.raw('GET', '/auth/me'), 401)
      await expectStatus(await forged.raw('GET', `/sessions/${s.session_id}/review`), 401)
      await forged.dispose()
    } finally {
      await Promise.all([A.dispose(), B.dispose(), anon.dispose()])
    }
  })
})
