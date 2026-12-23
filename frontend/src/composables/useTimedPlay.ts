import { computed, nextTick, ref, useTemplateRef, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { ApiError } from '@/api/client'
import type { AnswerResult, Question } from '@/api/types'
import {
  isUnknownOutcome,
  isValidationError,
  mismatchOf,
  recoverAnswer,
  resyncOutcomes,
  safely,
  type ReviewLike,
} from '@/utils/answerFlow'
import { announce, feedbackAnnouncement } from './useAnnouncer'
import { useL10n } from './useL10n'
import { useNextQuestion } from './useNextQuestion'

/** Every question starts at the top of the page (phones: the header, dots and question stay in view). */
export function scrollToTop() {
  if (typeof window.scrollTo === 'function') window.scrollTo({ top: 0, left: 0, behavior: 'auto' })
}

/**
 * Answering the questions of an exam, a daily challenge or a duel: one outcome per question (null =
 * not answered yet), right / wrong only — never the answer — and Next goes to the next unanswered
 * one. Starting, the clock, finishing and scoring belong to each screen. Practice does not use this:
 * it has explanations, topics and XP, and always goes in order.
 */
export function useTimedPlay<Q extends Question>(o: {
  /** The questions of the running play (empty: none). */
  questions: () => Q[]
  total: Ref<number>
  send: (q: Q, answer: string) => Promise<AnswerResult>
  review: () => Promise<{ questions: ReviewLike[] }>
  /** Error codes of an answer that mean "it is over". */
  overCodes: string[]
  finish: () => void
  /** After an accepted answer (kept for the review). */
  answered?: (q: Q, answer: string, r: AnswerResult) => void
  /** How the Next button takes focus. */
  nextFocus?: FocusOptions
}) {
  const { t } = useI18n()
  const { locale } = useL10n()
  const announceQuestion = useNextQuestion()

  const idx = ref(0)
  const outcomes = ref<(boolean | null)[]>([])
  const feedback = ref<AnswerResult | null>(null)
  const submitting = ref(false)
  const actionError = ref<unknown>(null)
  // the screen's template: <QuestionCard ref="cardEl"> and <TimedFeedback ref="feedbackEl">
  const cardEl = useTemplateRef<{ focus: () => void }>('cardEl')
  const feedbackEl = useTemplateRef<{ focus: (opts?: FocusOptions) => void }>('feedbackEl')

  const question = computed<Q | null>(() => o.questions()[idx.value] ?? null)
  const answeredCount = computed(() => outcomes.value.filter((x) => x !== null).length)
  const isLast = computed(() => outcomes.value.every((x, i) => x !== null || i === idx.value))

  function resetQuestion() {
    feedback.value = null
    actionError.value = null
  }
  /** Show the first unanswered question; false when everything is answered. */
  function placeAt(done: (boolean | null)[]): boolean {
    outcomes.value = o.questions().map((_, i) => done[i] ?? null)
    const first = outcomes.value.findIndex((x) => x === null)
    idx.value = first < 0 ? 0 : first
    resetQuestion()
    return first >= 0
  }
  function focusQuestion() {
    nextTick(() => {
      scrollToTop()
      cardEl.value?.focus()
    })
  }

  async function submit(answer: string) {
    const q = question.value
    if (!q || feedback.value || submitting.value) return
    const value = answer.trim()
    submitting.value = true
    actionError.value = null
    try {
      let r: AnswerResult
      try {
        r = await o.send(q, value)
      } catch (e) {
        const mm = mismatchOf(e)
        if (mm) {
          await resync(mm.current)
          return
        }
        // the reply of an earlier try may have been lost (the server then refuses a second answer
        // as "already answered"): rebuild the result from the review instead of leaving the player stuck
        const recovered = isUnknownOutcome(e) || isValidationError(e) ? await recoverAnswer(o.review, q.id) : null
        if (!recovered) throw e
        r = { ...recovered, correct_answer: null }
      }
      if (question.value?.id !== q.id || feedback.value) return
      feedback.value = r
      outcomes.value = outcomes.value.map((x, i) => (i === idx.value ? r.correct : x))
      safely(() => announce(feedbackAnnouncement((k, p) => t(k, p ?? {}), locale.value, r, { hideAnswer: true })), 'announcement')
      o.answered?.(q, value, r)
      await nextTick()
      feedbackEl.value?.focus(o.nextFocus)
    } catch (e) {
      if (e instanceof ApiError && o.overCodes.includes(e.code)) o.finish()
      else actionError.value = e
    } finally {
      submitting.value = false
    }
  }

  /**
   * The server says this is not its current question (409 question_mismatch): mark what it already
   * holds as answered and show its current question (nothing left: finish), not an error.
   */
  async function resync(current: number | null) {
    const qs = o.questions()
    if (!qs.length) return
    let rev: ReviewLike[] = []
    try {
      rev = (await o.review()).questions
    } catch {
      /* unknown outcomes of the skipped questions count as right */
    }
    const r = resyncOutcomes(qs, current, rev, outcomes.value)
    if (!r) return
    outcomes.value = r.outcomes
    if (current == null) {
      o.finish()
      return
    }
    idx.value = r.pos
    resetQuestion()
    focusQuestion()
  }

  function next() {
    if (!feedback.value) return
    const open = (x: boolean | null, i: number) => x === null && i !== idx.value
    const after = outcomes.value.findIndex((x, i) => open(x, i) && i > idx.value)
    const n = after >= 0 ? after : outcomes.value.findIndex(open)
    if (n < 0) {
      o.finish()
      return
    }
    idx.value = n
    resetQuestion()
    focusQuestion()
    announceQuestion(question.value, idx.value + 1, o.total.value)
  }

  return {
    idx,
    outcomes,
    feedback,
    submitting,
    actionError,
    question,
    answeredCount,
    isLast,
    placeAt,
    focusQuestion,
    submit,
    next,
  }
}
