// @deep: malformed answers → 400 and NO side effect (question not consumed, no XP, no mistake):
// every input type (integer, fraction, decimal, ratio, choice, match, order, number_line), in
// practice sessions (user deep_bad), plus exam and daily answers. After every refused answer the
// review must still show the question unanswered, and the solver's answer must then be accepted.
import { test, expect } from '@playwright/test'
import {
  answerAndCheck,
  as,
  expectStatus,
  me,
  sendAnswer,
  startPractice,
  type StartedQuestion,
} from './support'
import { parseQ } from '../../lib/solver-core'
import type { Api } from '../../lib/api'

/** Malformed answers for a question, with the expected error code. */
function malformed(q: StartedQuestion): [unknown, string][] {
  const common: [unknown, string][] = [
    [null, 'validation_error'],
    [true, 'validation_error'],
    [['1'], 'validation_error'],
    [{ v: 1 }, 'validation_error'],
    ['9'.repeat(65), 'validation_error'],
  ]
  switch (q.kind) {
    case 'match':
    case 'order': {
      const n = (q.match?.left ?? q.order?.items)!.length
      const ids = [...Array(n).keys()]
      return [
        ...common,
        ['', 'invalid_answer'],
        ['   ', 'invalid_answer'],
        [ids.slice(1).join(','), 'invalid_answer'], // wrong count
        [[...ids, 0].join(','), 'invalid_answer'], // too many
        [[0, ...ids.slice(1, -1), 0].join(','), 'invalid_answer'], // an index repeated
        [[...ids.slice(0, -1), n].join(','), 'invalid_answer'], // out of range
        [ids.join(', ').replace(/,/g, ';'), 'invalid_answer'],
        ['a,b,c', 'invalid_answer'],
        ['1.0', 'invalid_answer'],
        [ids.map((i) => -i).join(','), 'invalid_answer'],
      ]
    }
    case 'number_line': {
      const nl = q.number_line!
      const [min, max, step] = [nl.min, nl.max, nl.step].map((s) => parseQ(s)!)
      return [
        ...common,
        ['', 'invalid_answer'],
        ['abc', 'invalid_answer'],
        [max.add(step).toString(), 'invalid_answer'], // outside
        [min.sub(step).toString(), 'invalid_answer'],
        [min.add(step.div(parseQ('2')!)).toString(), 'invalid_answer'], // between ticks
        ['1,0,2', 'invalid_answer'],
      ]
    }
    case 'choice':
      return [...common, ['', 'validation_error'], ['not a choice', 'validation_error'], ['999999', 'validation_error']]
  }
  switch (q.input) {
    case 'ratio':
      return [...common, ['', 'validation_error'], ['3', 'validation_error'], ['3/2', 'validation_error'], ['a:b', 'validation_error'], ['3:', 'validation_error']]
    case 'decimal':
      return [...common, ['', 'validation_error'], ['1/2', 'validation_error'], ['abc', 'validation_error'], ['1:2', 'validation_error']]
    default: // integer, fraction
      return [...common, ['', 'validation_error'], ['abc', 'validation_error'], ['1:2', 'validation_error'], ['x', 'validation_error'], ['1/0', 'validation_error']]
  }
}

async function expectUnanswered(api: Api, reviewPath: string, qid: string) {
  const r = await api.get(reviewPath)
  const rq = r.questions.find((x: any) => x.id === qid)
  expect(rq.your_answer, 'malformed answer must not be stored').toBeNull()
  expect(rq.correct).toBeNull()
  return r
}

/** Target (skill, kind, input) combinations; positions 2 and 6 of interactive skills are always interactive. */
const TARGETS: { skill: string; want: (q: StartedQuestion) => boolean; label: string }[] = [
  { skill: 'add_within_20', label: 'integer', want: (q) => q.kind === 'numeric' && q.input === 'integer' },
  { skill: 'simplify_fractions', label: 'fraction', want: (q) => q.kind === 'numeric' && q.input === 'fraction' },
  { skill: 'area_circle_circumference', label: 'decimal', want: (q) => q.kind === 'numeric' && q.input === 'decimal' },
  { skill: 'ratios', label: 'ratio', want: (q) => q.input === 'ratio' },
  { skill: 'add_within_100', label: 'choice', want: (q) => q.kind === 'choice' },
  { skill: 'times_tables', label: 'match', want: (q) => q.kind === 'match' },
  { skill: 'compare_numbers', label: 'order', want: (q) => q.kind === 'order' },
  { skill: 'count_to_20', label: 'number_line', want: (q) => q.kind === 'number_line' },
]

test.describe('malformed answers have no side effects @deep', () => {
  for (const t of TARGETS) {
    test(`${t.label} (${t.skill}) @deep`, async () => {
      const api = await as('deep_bad')
      try {
        let sess = await startPractice(api, t.skill)
        for (let tries = 0; !sess.questions.some(t.want) && tries < 5; tries++) sess = await startPractice(api, t.skill)
        const q = sess.questions.find(t.want)
        expect(q, `no ${t.label} question in 6 sessions of ${t.skill}`).toBeTruthy()
        const base = `/sessions/${sess.session_id}`
        for (const [answer, code] of malformed(q!)) {
          const r = await sendAnswer(api, base, q!.id, answer)
          await expectStatus(r, 400, code)
        }
        // missing / unknown question ids
        await expectStatus(await api.raw('POST', `${base}/answer`, { answer: '1' }), 400, 'validation_error')
        await expectStatus(await sendAnswer(api, base, '00000000-0000-0000-0000-000000000000', '1'), 404, 'not_found')
        await expectStatus(await sendAnswer(api, base, 'not-a-uuid', '1'), 404, 'not_found')
        const rev = await expectUnanswered(api, `${base}/review`, q!.id)
        expect(rev.answered).toBe(0)
        expect(rev.correct_count).toBe(0)
        // the question can still be answered, and counts once
        const ok = await answerAndCheck(api, base, t.skill, q!)
        expect(ok.answered).toBe(1)
        expect(ok.correct_count).toBe(1)
        await expectStatus(await sendAnswer(api, base, q!.id, '1'), 400, 'validation_error') // answered once
        // XP from the one accepted answer only (the user's total is not compared: the targets run
        // in parallel on the same user)
        const fin = await api.post(`${base}/finish`)
        expect(fin.correct_count).toBe(1)
        expect(fin.xp_gained).toBe(2) // 1 correct on a 3-star skill: 2 XP per correct
        // no mistake was recorded for the refused answers
        const mistakes = await api.get('/mistakes')
        expect(mistakes.open_count).toBe(0)
      } finally {
        await api.dispose()
      }
    })
  }

  test('exam and daily answers: malformed → 400, not consumed @deep', async () => {
    // deep_2 (world 1 only): its world 2 exam is failed on purpose here (cooldown is fine)
    const api = await as('deep_2')
    try {
      const ex = await api.post('/worlds/addition_subtraction/exam/start')
      const q = ex.questions[0]
      for (const [a, code] of malformed(q)) await expectStatus(await sendAnswer(api, `/exams/${ex.exam_id}`, q.id, a), 400, code)
      let rev = await api.get(`/exams/${ex.exam_id}/review`)
      expect(rev.answered).toBe(0)
      const fin = await api.post(`/exams/${ex.exam_id}/finish`)
      expect(fin.correct_count).toBe(0)
      expect(fin.passed).toBe(false)
      rev = await api.get(`/exams/${ex.exam_id}/review`)
      expect(rev.answered).toBe(0)

      const xp0 = (await me(api)).xp
      const d = await api.post('/daily-challenge/start')
      const dq = d.questions[0]
      for (const [a, code] of malformed(dq)) await expectStatus(await sendAnswer(api, `/daily-challenge/${d.challenge_id}`, dq.id, a), 400, code)
      const st = await api.get('/daily-challenge')
      expect(st.state).toBe('in_progress')
      expect(st.answered).toBe(0)
      // finishing with 0 answers: done for the day, not completed, no XP
      const df = await api.post(`/daily-challenge/${d.challenge_id}/finish`)
      expect(df.completed).toBe(false)
      expect(df.xp_gained).toBe(0)
      expect((await me(api)).xp).toBe(xp0)
      await expectStatus(await api.raw('POST', '/daily-challenge/start'), 409, 'daily_done')
    } finally {
      await api.dispose()
    }
  })
})
