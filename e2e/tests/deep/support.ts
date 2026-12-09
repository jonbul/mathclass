// Shared helpers for the @deep API suite (cycle 22). Every test works with the run's OWN seeded
// users (seed/roles.mjs: deep_*), never with existing accounts, and talks to /api only.
import { expect, type APIResponse } from '@playwright/test'
import { Api, skillIds } from '../../lib/api'
import { runUser } from '../../lib/users'
import { solve, wrongAnswer, type Question } from '../../lib/solver'

export { Api } from '../../lib/api'
export { runUser } from '../../lib/users'

export type StartedQuestion = Question & { id: string; index: number; skill_id?: number }

export type AnswerResponse = {
  correct: boolean
  correct_answer: string | null
  explanation: unknown
  diagnosis: unknown
  answered: number
  correct_count: number
}

/** An Api for a seeded role. */
export const as = (role: string) => Api.as(runUser(role))
export const anonymous = () => Api.as(null)

let idCache: Promise<{ byKey: Record<string, number>; byId: Record<number, string> }> | null = null

/** Skill key ↔ id maps (ids differ between databases), read once per worker. */
export async function skills(api: Api) {
  if (!idCache) {
    idCache = skillIds(api).then((byKey) => ({
      byKey,
      byId: Object.fromEntries(Object.entries(byKey).map(([k, v]) => [v, k])) as Record<number, string>,
    }))
  }
  return idCache
}

/** Body of a response as JSON (or the raw text when it is not JSON). */
export async function body(r: APIResponse): Promise<any> {
  const t = await r.text()
  try {
    return t ? JSON.parse(t) : null
  } catch {
    return t
  }
}

/** Assert status (and optional error code); returns the parsed body. */
export async function expectStatus(r: APIResponse, status: number, code?: string): Promise<any> {
  const b = await body(r)
  expect(r.status(), `${r.url()} → ${r.status()} ${JSON.stringify(b).slice(0, 300)}`).toBe(status)
  if (code) expect(b?.error, JSON.stringify(b)).toBe(code)
  return b
}

/** A readable one-liner of a question for failure messages. */
export function describe(skill: string, q: Question): string {
  const extra = q.match ?? q.order ?? q.number_line ?? q.choices ?? ''
  return `[${skill}] ${q.kind}/${q.input} "${q.prompt.en}" ${JSON.stringify(q.expression)} ${JSON.stringify(extra)}${
    q.figure ? ' figure=' + JSON.stringify(q.figure) : ''
  }`
}

/** The solver's answer, or a failed expectation naming the question. */
export function solved(skill: string, q: Question): string {
  try {
    return solve(skill, q)
  } catch (e) {
    throw new Error(`solver could not answer ${describe(skill, q)}: ${(e as Error).message}`)
  }
}

/** Keys that must never be in a question payload sent before answering. */
const LEAK_KEYS = ['answer', 'correct_answer', 'tolerance', 'lowest_terms', 'explanation', 'diagnosis']

/** A started question must carry the practice shape and nothing that gives the answer away. */
export function expectQuestionShape(q: any) {
  for (const k of LEAK_KEYS) expect(q, `question leaks "${k}": ${JSON.stringify(q)}`).not.toHaveProperty(k)
  expect(typeof q.id).toBe('string')
  expect(typeof q.expression).toBe('string')
  expect(q.prompt?.en, 'prompt.en').toBeTruthy()
  if (['match', 'order', 'number_line'].includes(q.kind)) {
    expect(q.choices).toBeNull()
    expect(q[q.kind], `${q.kind} data`).toBeTruthy()
  }
}

/** Current XP / sessions of the caller. */
export async function me(api: Api): Promise<{ xp: number; streak_days: number }> {
  return (await api.get('/auth/me')).user
}

export async function stats(api: Api): Promise<any> {
  return api.get('/me/stats')
}

/** Start a practice session of `skill` (key). */
export async function startPractice(api: Api, skill: string) {
  const { byKey } = await skills(api)
  const id = byKey[skill] ?? (() => { throw new Error(`unknown skill ${skill}`) })()
  const s = await api.post<{ session_id: string; questions: StartedQuestion[]; total: number; kind: string }>(
    `/skills/${id}/sessions`,
  )
  for (const q of s.questions) expectQuestionShape(q)
  return s
}

export function answerPath(kind: 'session' | 'exam' | 'daily' | 'duel', id: string) {
  switch (kind) {
    case 'session':
      return `/sessions/${id}`
    case 'exam':
      return `/exams/${id}`
    case 'daily':
      return `/daily-challenge/${id}`
    case 'duel':
      return `/duels/${id}`
  }
}

/** Send one answer (raw response). */
export function sendAnswer(api: Api, base: string, questionId: string, answer: unknown) {
  return api.raw('POST', `${base}/answer`, { question_id: questionId, answer })
}

/**
 * Answer `q` with the solver's answer (or, when `wrong`, a well-formed wrong one) and assert the
 * server's verdict. Returns the answer response.
 */
export async function answerAndCheck(
  api: Api,
  base: string,
  skill: string,
  q: Question & { id: string },
  opts: { wrong?: boolean; hidden?: boolean } = {},
): Promise<AnswerResponse> {
  const right = solved(skill, q)
  const answer = opts.wrong ? wrongAnswer(skill, q) : right
  const r = await sendAnswer(api, base, q.id, answer)
  const b = (await expectStatus(r, 200)) as AnswerResponse
  expect(
    b.correct,
    `${opts.wrong ? 'wrong' : 'solver'} answer ${JSON.stringify(answer)} judged ${b.correct ? 'right' : 'wrong'} ` +
      `(server says ${JSON.stringify(b.correct_answer)}) for ${describe(skill, q)}`,
  ).toBe(!opts.wrong)
  if (opts.hidden) {
    // exam / daily / duel: the answer is only revealed by the review
    expect(b.correct_answer, 'per-answer correct_answer must be null').toBeNull()
    expect(b.explanation, 'per-answer explanation must be null').toBeNull()
    expect(b.diagnosis, 'per-answer diagnosis must be null').toBeNull()
  }
  return b
}

/** Shuffle a copy (seeded by Math.random: each run samples differently). */
export function shuffled<T>(xs: T[]): T[] {
  const a = xs.slice()
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1))
    ;[a[i], a[j]] = [a[j], a[i]]
  }
  return a
}
