import type { AnswerResult, Question, ReviewQuestion } from '@/api/types'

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

/** The same for exams, dailies and duels, where an unanswered question counts as wrong. */
export function missedOf(questions: ReviewQuestion[]): ReviewQuestion[] {
  return mistakesOf(questions.map((q) => (q.correct === true ? q : { ...q, correct: false })))
}

/** One question answered on this screen, for the review shown when GET …/review fails. */
export function answeredQuestion(
  q: Question,
  answer: string,
  r: AnswerResult,
  help: Pick<ReviewQuestion, 'explanation' | 'diagnosis'>,
): ReviewQuestion {
  return {
    id: q.id,
    index: q.index,
    prompt: q.prompt,
    expression: q.expression,
    figure: q.figure ?? null,
    kind: q.kind,
    match: q.match ?? null,
    order: q.order ?? null,
    number_line: q.number_line ?? null,
    choices: q.choices ?? null,
    choice_labels: q.choice_labels ?? null,
    your_answer: answer,
    correct_answer: r.correct_answer,
    correct: r.correct,
    ...help,
  }
}
