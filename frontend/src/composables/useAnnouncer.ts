import { nextTick, onBeforeUnmount, readonly, ref, watch, type Ref } from 'vue'
import type { Locale } from '@/api/types'
import { speakAnswer, speakMath } from '@/utils/speech'

/**
 * One polite live region for the whole app (cycle 20): question changes, right / wrong feedback,
 * timer milestones and results are announced here, so screen readers hear a short sentence
 * instead of a whole re-rendered card. `components/LiveAnnouncer.vue` (mounted once in App.vue)
 * renders the text in a visually hidden `role="status"` element.
 */
const message = ref('')
let seq = 0

/** Read-only view of the current announcement (the region's text). */
export const announcement = readonly(message)

/**
 * Announce `text` politely. The region is emptied first and refilled on the next tick, so the
 * same sentence twice in a row ("Correct!") is still spoken the second time.
 */
export function announce(text: string): Promise<void> {
  const clean = text.replace(/\s+/g, ' ').trim()
  const mine = ++seq
  message.value = ''
  return nextTick().then(() => {
    if (mine === seq) message.value = clean
  })
}

/** Empty the region (e.g. when a screen goes away). */
export function clearAnnouncement() {
  seq++
  message.value = ''
}

/** Join sentence parts, adding a full stop where a part does not end in punctuation. */
export function sentences(parts: (string | null | undefined | false)[]): string {
  return parts
    .filter((p): p is string => !!p && !!p.trim())
    .map((p) => p.trim())
    .map((p) => (/[.!?…:;]$/.test(p) ? p : `${p}.`))
    .join(' ')
}

export function useAnnouncer() {
  return { announce, announcement, clearAnnouncement, sentences }
}

// ---------------------------------------------------------------- timers
/** Time-left milestones that are announced (ms): 5 minutes and 1 minute — never every second. */
export const TIME_MILESTONES = [5 * 60_000, 60_000] as const

/**
 * The milestone crossed when the time left went from `prev` to `now` (ms), or null. A screen that
 * opens with less time left than a milestone does not announce it (only a crossing counts), and a
 * jump over both (sleeping tab) announces the smaller one only.
 */
export function crossedMilestone(prev: number, now: number): number | null {
  let hit: number | null = null
  for (const m of TIME_MILESTONES) if (prev > m && now <= m && now > 0) hit = m
  return hit
}

/**
 * Announce "Five minutes left." / "One minute left." while `active` is true. `say` maps the
 * milestone to the sentence (i18n stays in the component).
 */
export function useTimeMilestones(timeLeft: Ref<number>, active: Ref<boolean>, say: (milestone: number) => string) {
  const stop = watch(timeLeft, (now, prev) => {
    if (!active.value || prev == null) return
    const m = crossedMilestone(prev, now)
    if (m != null) announce(say(m))
  })
  onBeforeUnmount(stop)
  return stop
}

// ---------------------------------------------------------------- shared sentences
type T = (key: string, params?: Record<string, unknown>) => string

/** "Correct! +10 XP" / "Not quite. The correct answer is 3 over 4." (answer spoken as words). */
export function feedbackAnnouncement(
  t: T,
  locale: Locale,
  r: { correct: boolean; correct_answer?: string | null },
  extra: { praise?: string; xp?: number; spokenAnswer?: string; hideAnswer?: boolean } = {},
): string {
  if (r.correct) return sentences([extra.praise || t('practice.correct'), extra.xp ? t('results.xpGained', { xp: extra.xp }) : null])
  // exam / daily / duel never reveal the answer (also not aloud): right or wrong only
  if (extra.hideAnswer) return sentences([t('practice.incorrect')])
  // interactive questions (cycle 21) pass their arrangement already in words
  const answer = extra.spokenAnswer || (r.correct_answer ? speakAnswer(r.correct_answer, locale) : '')
  return sentences([t('practice.incorrect'), answer ? t('practice.correctAnswer', { answer }) : null])
}

/**
 * "Question 3 of 10." — and for a typed question (focus lands in the answer box, so nothing
 * reads the question otherwise) its prompt and spoken expression: "… Work it out: 3 plus 4 equals ?"
 * Interactive questions (cycle 21) add how to answer: "… Match each item with its partner."
 */
export function questionAnnouncement(
  t: T,
  n: number,
  total: number,
  question?: { prompt?: string; expression?: string; locale: Locale; instruction?: string } | null,
): string {
  const expr = question?.expression ? speakMath(question.expression, question.locale) : ''
  const prompt = question?.prompt?.trim() ?? ''
  const body = prompt && expr ? `${prompt.replace(/[.:]$/, '')}: ${expr}` : prompt || expr
  return sentences([t('practice.progress', { n, total }), body || null, question?.instruction || null])
}

/** Results: title, score, stars and XP — whichever the screen has. */
export function resultsAnnouncement(
  t: T,
  r: { title?: string; correct?: number; total?: number; stars?: number | null; xp?: number | null },
): string {
  return sentences([
    r.title,
    r.correct != null && r.total != null ? t('results.score', { correct: r.correct, total: r.total }) : null,
    r.stars != null ? t('learn.stars', { n: r.stars }) : null,
    r.xp != null ? t('results.xpGained', { xp: r.xp }) : null,
  ])
}
