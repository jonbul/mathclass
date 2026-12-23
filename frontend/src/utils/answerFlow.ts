import { ApiError } from '@/api/client'
import type { AnswerResult, Diagnosis, L10n } from '@/api/types'

/**
 * Answer flows (cycle 31, docs/API.md "Answer question index"): helpers shared by practice, daily,
 * exam and duel screens so an answered question can never leave the player stuck.
 */

/** The `current_index` of a 409 `question_mismatch` (null = everything answered), or undefined when `e` is another error. */
export function mismatchOf(e: unknown): { current: number | null } | undefined {
  if (!(e instanceof ApiError) || e.code !== 'question_mismatch') return undefined
  const c = e.extra.current_index
  return { current: typeof c === 'number' && Number.isInteger(c) ? c : null }
}

/** The request may have reached the server although its answer never arrived (dropped / timed-out connection). */
export const isUnknownOutcome = (e: unknown): boolean => e instanceof ApiError && e.code === 'network'

/** A 400 that is most likely "question already answered" (generic validation_error). */
export const isValidationError = (e: unknown): boolean => e instanceof ApiError && e.code === 'validation_error'

export interface ReviewLike {
  id?: string
  your_answer: string | null
  correct_answer: string | null
  correct: boolean | null
  explanation?: L10n | null
  diagnosis?: Diagnosis | null
}

/**
 * The result of an answer the server already holds, rebuilt from a review: used when the first
 * request's reply was lost (network error / timeout) and the player presses Check again, which the
 * server would refuse with a generic 400 ("already answered"). Null when the question is not
 * answered there or the review cannot be read.
 */
export async function recoverAnswer(
  load: () => Promise<{ questions: ReviewLike[] }>,
  questionId: string,
): Promise<AnswerResult | null> {
  try {
    const r = await load()
    const items = r.questions ?? []
    const q = items.find((x) => x.id === questionId)
    if (!q || q.your_answer == null || q.correct == null) return null
    const answered = items.filter((x) => x.your_answer != null).length
    return {
      correct: q.correct,
      correct_answer: q.correct_answer ?? null,
      explanation: q.explanation ?? null,
      diagnosis: q.diagnosis ?? null,
      answered,
      correct_count: items.filter((x) => x.correct === true).length,
    }
  } catch {
    return null
  }
}

/** Run a step that must never break the flow (announcements, focus, logging): errors are only logged. */
export function safely(fn: () => void, what = 'step'): void {
  try {
    fn()
  } catch (e) {
    console.error(`[answer flow] ${what} failed`, e)
  }
}

/**
 * After a `question_mismatch` in exam / daily / duel screens (one outcome per question, null =
 * unanswered): the position of the server's current question (`current` = its `index`; null =
 * everything answered, position = length) and the outcomes with every earlier question marked
 * answered (right/wrong from the review when known, else what we had, else counted as right).
 */
export function resyncOutcomes(
  questions: { id: string; index: number }[],
  current: number | null,
  review: { id?: string; correct: boolean | null }[],
  previous: (boolean | null)[],
): { pos: number; outcomes: (boolean | null)[] } | null {
  const pos = current == null ? questions.length : questions.findIndex((q) => q.index === current)
  if (pos < 0) return null
  const outcomes = questions.map((q, i) => {
    if (i >= pos) return null
    return review.find((r) => r.id === q.id)?.correct ?? previous[i] ?? true
  })
  return { pos, outcomes }
}

type Unexplained<R> = Omit<R, 'explanation' | 'diagnosis'> & { explanation: null; diagnosis: null }

/**
 * Coming back to a running exam / daily / duel: the outcome of each question (null = not answered)
 * and what was answered, without explanations (they are for the end).
 */
export function resumedAnswers<R extends ReviewLike>(
  questions: { id: string }[],
  review: R[],
): { outcomes: (boolean | null)[]; answers: Unexplained<R>[] } {
  const byId = new Map(review.map((q) => [q.id, q]))
  const answers: Unexplained<R>[] = []
  const outcomes = questions.map((q) => {
    const rq = byId.get(q.id)
    if (!rq || rq.your_answer == null || rq.correct == null) return null
    answers.push({ ...rq, explanation: null, diagnosis: null })
    return rq.correct
  })
  return { outcomes, answers }
}
