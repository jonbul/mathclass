import type { ReviewQuestion } from '@/api/types'

/** Wrong answers in a row before the practice screen suggests opening the lesson. */
export const STUCK_AFTER = 3

/** Length of the run of wrong answers at the end of `outcomes` (true = correct). */
export function wrongStreak(outcomes: boolean[]): number {
  let n = 0
  for (let i = outcomes.length - 1; i >= 0 && !outcomes[i]; i--) n++
  return n
}

/** The wrong questions of a session review, in question order. */
export function mistakesOf(questions: ReviewQuestion[]): ReviewQuestion[] {
  return questions
    .map((q, i) => ({ q, i }))
    .filter(({ q }) => q.correct === false)
    .sort((a, b) => (a.q.index ?? a.i) - (b.q.index ?? b.i))
    .map(({ q }) => q)
}
