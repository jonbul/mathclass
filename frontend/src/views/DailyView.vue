<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { onBeforeRouteLeave, useRouter, type RouteLocationRaw } from 'vue-router'
import { api, ApiError } from '@/api/client'
import { isUnknownOutcome, isValidationError, mismatchOf, recoverAnswer, resyncOutcomes, safely } from '@/utils/answerFlow'
import type { AnswerResult, Badge, DailyQuestion, DailySession, DailyStatus, DailyStreak, ReviewQuestion } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import { useBadgesStore } from '@/stores/badges'
import { useL10n } from '@/composables/useL10n'
import { announce, feedbackAnnouncement, questionAnnouncement, resultsAnnouncement, useTimeMilestones } from '@/composables/useAnnouncer'
import { negativesPossible } from '@/utils/answer'
import { errorKey } from '@/utils/errors'
import { formatDuration } from '@/utils/format'
import { URGENT_MS, countdownParts, formatCountdown, msUntil } from '@/utils/exam'
import { mistakesOf } from '@/utils/review'
import { isCoarsePointer } from '@/utils/device'
import {
  DAILY_BONUS_AT,
  DAILY_BONUS_XP,
  DAILY_MINUTES,
  DAILY_TOTAL,
  DAILY_XP,
  dailyMood,
  nextChallengeAt,
  nextMilestone,
  streakAtRisk,
  xpParts,
} from '@/utils/daily'
import ProgressBar from '@/components/ProgressBar.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import ConfettiBurst from '@/components/ConfettiBurst.vue'
import MathText from '@/components/MathText.vue'
import FigureView from '@/components/FigureView.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import AnswerView from '@/components/AnswerView.vue'
import { enrichReview, instructionKey, interactiveKind } from '@/utils/interactive'
import NewBadgesDialog from '@/components/NewBadgesDialog.vue'
import BadgeIcon from '@/components/BadgeIcon.vue'
import StreakFlame from '@/components/StreakFlame.vue'

/**
 * Today's daily challenge (cycle 14, docs/API.md "Daily challenge"): the rules, then 8 questions
 * in exam style ("Daily challenge — 3/8", the clock, no lesson / "Why?" / hint), then a friendly
 * result with the XP earned, the streak flame and the review with diagnoses. Coming back after
 * finishing shows today's result and the countdown to the next challenge.
 */
const { t } = useI18n()
const { l, locale } = useL10n()
const tt = (k: string, p?: Record<string, unknown>) => t(k, p ?? {})
const router = useRouter()
const auth = useAuthStore()
const curriculum = useCurriculumStore()
const badgesStore = useBadgesStore()

type Phase = 'loading' | 'error' | 'intro' | 'question' | 'finishing' | 'results'
const phase = ref<Phase>('loading')
const loadError = ref<unknown>(null)
const status = ref<DailyStatus | null>(null)
const session = ref<DailySession | null>(null)
const idx = ref(0)
const feedback = ref<AnswerResult | null>(null)
const submitting = ref(false)
const starting = ref(false)
const actionError = ref<unknown>(null)
const outcomes = ref<(boolean | null)[]>([])
const answers = ref<ReviewQuestion[]>([])
const review = ref<ReviewQuestion[] | null>(null)
const reviewLoading = ref(false)
const badgesOpen = ref(false)
const quitOpen = ref(false)
const resTitleEl = ref<HTMLElement | null>(null)
const nextBtn = ref<HTMLButtonElement | null>(null)
const cardEl = ref<InstanceType<typeof QuestionCard> | null>(null)
const now = ref(Date.now())
let clock: ReturnType<typeof setInterval> | undefined

/** What the result shows: a fresh finish, or today's challenge seen again. */
interface Summary {
  correct_count: number
  total: number
  completed: boolean
  expired: boolean
  xp_gained: number
  streak: DailyStreak
  level_up: boolean
  level: number | null
  new_badges: Badge[]
  duration_ms: number | null
  /** Just finished on this screen (celebrate), not a revisit. */
  fresh: boolean
}
const summary = ref<Summary | null>(null)

const coarse = isCoarsePointer()

const question = computed<DailyQuestion | null>(() => session.value?.questions[idx.value] ?? null)
const total = computed(() => session.value?.total ?? status.value?.total ?? DAILY_TOTAL)
const minutes = computed(() => status.value?.time_limit_minutes || DAILY_MINUTES)
const xpComplete = computed(() => status.value?.xp_complete ?? DAILY_XP)
const xpBonus = computed(() => status.value?.xp_bonus ?? DAILY_BONUS_XP)
const bonusAt = computed(() => status.value?.bonus_threshold ?? DAILY_BONUS_AT)
const answeredCount = computed(() => outcomes.value.filter((o) => o !== null).length)
const isLast = computed(() => outcomes.value.every((o, i) => o !== null || i === idx.value))
const choices = computed(() => question.value?.choices ?? [])
const isChoice = computed(() => question.value?.kind === 'choice' && choices.value.length > 0)
/** match / order / number_line (cycle 21). */
const iKind = computed(() => interactiveKind(question.value))
const skillInfo = computed(() => (question.value?.skill_id != null ? curriculum.findSkill(question.value.skill_id) : null))
const negatives = computed(() => negativesPossible(skillInfo.value?.world?.key ?? '', question.value?.expression ?? '', skillInfo.value?.skill?.key))
const questionSkillKey = computed(() => skillInfo.value?.skill?.key)
const timeLeft = computed(() => msUntil(session.value?.expires_at, now.value))
// Screen readers hear the time left only at 5 minutes and 1 minute (cycle 20), never every second.
useTimeMilestones(timeLeft, computed(() => phase.value === 'question'), (ms) => t(ms >= 5 * 60_000 ? 'a11y.timeLeft5' : 'a11y.timeLeft1'))
const urgent = computed(() => timeLeft.value <= URGENT_MS)
const nextIn = computed(() => nextChallengeAt(status.value, new Date(now.value)).getTime() - now.value)
const streakNow = computed(() => status.value?.streak?.current ?? 0)
/** Wrong and unanswered questions (unanswered count as wrong), in question order. */
const mistakes = computed(() => mistakesOf((review.value ?? answers.value).map((q) => (q.correct === true ? q : { ...q, correct: false }))))

function spoken(ms: number) {
  const p = countdownParts(ms)
  return t('exam.spokenCountdown', { h: p.h, m: p.m })
}

// ---------------------------------------------------------------- loading / starting
async function load() {
  phase.value = 'loading'
  loadError.value = null
  actionError.value = null
  try {
    curriculum.load().catch(() => null)
    const s = await api.dailyStatus()
    status.value = s
    setPending(s.state !== 'done')
    if (s.state === 'in_progress') {
      await start()
      return
    }
    if (s.state === 'done') {
      showDone(s)
      return
    }
    phase.value = 'intro'
  } catch (e) {
    loadError.value = e
    phase.value = 'error'
  }
}

function setPending(v: boolean) {
  if (auth.user) auth.user.daily_challenge_pending = v
}

/** Start today's challenge, or resume the running one (same questions, answered ones skipped). */
async function start() {
  if (starting.value) return
  starting.value = true
  actionError.value = null
  try {
    const s = await api.startDaily()
    s.questions.sort((a, b) => a.index - b.index)
    let done: (boolean | null)[] = []
    answers.value = []
    if (s.resumed) {
      const r = await api.dailyReview(s.challenge_id)
      if (r.finished) {
        await load()
        return
      }
      const byId = new Map(r.questions.map((q) => [q.id, q]))
      done = s.questions.map((q) => {
        const rq = byId.get(q.id)
        if (!rq || rq.your_answer == null || rq.correct == null) return null
        answers.value.push({ ...rq, explanation: null, diagnosis: null })
        return rq.correct
      })
    }
    begin(s, done)
  } catch (e) {
    if (e instanceof ApiError && e.code === 'daily_done') await load()
    else if (phase.value === 'loading') {
      loadError.value = e
      phase.value = 'error'
    } else actionError.value = e
  } finally {
    starting.value = false
  }
}

function begin(s: DailySession, done: (boolean | null)[]) {
  session.value = s
  outcomes.value = s.questions.map((_, i) => done[i] ?? null)
  const first = outcomes.value.findIndex((o) => o === null)
  idx.value = first < 0 ? 0 : first
  feedback.value = null
  phase.value = 'question'
  now.value = Date.now()
  if (first < 0 || timeLeft.value <= 0) finish()
  else focusQuestion()
}

/** Today's challenge is already done: its result again, with the review. */
function showDone(s: DailyStatus) {
  summary.value = {
    correct_count: s.correct_count,
    total: s.total || DAILY_TOTAL,
    completed: s.completed,
    expired: s.expired,
    xp_gained: s.xp_gained ?? 0,
    streak: s.streak ?? { current: 0, best: 0 },
    level_up: false,
    level: null,
    new_badges: [],
    duration_ms: null,
    fresh: false,
  }
  phase.value = 'results'
  if (s.challenge_id) loadReview(s.challenge_id)
}

function focusQuestion() {
  nextTick(() => {
    if (typeof window.scrollTo === 'function') window.scrollTo({ top: 0, left: 0, behavior: 'auto' })
    cardEl.value?.focus()
  })
}

// ---------------------------------------------------------------- answering
async function submit(answer: string) {
  const q = question.value
  if (!q || !session.value || feedback.value || submitting.value) return
  const value = answer.trim()
  submitting.value = true
  actionError.value = null
  try {
    let r: AnswerResult
    try {
      r = await api.dailyAnswer(session.value.challenge_id, { question_id: q.id, answer: value, question_index: q.index })
    } catch (e) {
      const mm = mismatchOf(e)
      if (mm) {
        await resync(mm.current)
        return
      }
      // the reply of an earlier try may have been lost (the server then refuses a second answer
      // as "already answered"): rebuild the result from the review instead of leaving the player stuck
      const cid = session.value.challenge_id
      const recovered = isUnknownOutcome(e) || isValidationError(e) ? await recoverAnswer(() => api.dailyReview(cid), q.id) : null
      if (!recovered) throw e
      r = { ...recovered, correct_answer: null }
    }
    if (question.value?.id !== q.id || feedback.value) return
    feedback.value = r
    outcomes.value = outcomes.value.map((o, i) => (i === idx.value ? r.correct : o))
    safely(() => announce(feedbackAnnouncement(tt, locale.value, r, { hideAnswer: true })), 'announcement')
    answers.value = [
      ...answers.value,
      {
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
        your_answer: value,
        correct_answer: r.correct_answer,
        correct: r.correct,
        explanation: null,
        diagnosis: null,
      },
    ]
    await nextTick()
    nextBtn.value?.focus()
  } catch (e) {
    if (e instanceof ApiError && e.code === 'daily_expired') finish()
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
  const s0 = session.value
  const qs = s0?.questions ?? []
  if (!s0 || !qs.length) return
  let rev: { id?: string; correct: boolean | null }[] = []
  try {
    rev = (await api.dailyReview(s0.challenge_id)).questions
  } catch {
    /* unknown outcomes of the skipped questions count as right */
  }
  const r = resyncOutcomes(qs, current, rev, outcomes.value)
  if (!r) return
  outcomes.value = r.outcomes
  if (current == null) {
    finish()
    return
  }
  idx.value = r.pos
  feedback.value = null
  actionError.value = null
  focusQuestion()
}

function next() {
  if (!feedback.value) return
  const n = outcomes.value.findIndex((o, i) => o === null && i !== idx.value)
  const after = outcomes.value.findIndex((o, i) => o === null && i > idx.value)
  if (n < 0) {
    finish()
    return
  }
  idx.value = after >= 0 ? after : n
  feedback.value = null
  actionError.value = null
  focusQuestion()
  announce(
    questionAnnouncement(
      tt,
      idx.value + 1,
      total.value,
      // typed questions put focus in the answer box: the announcement also reads the question;
      // interactive ones (focus on the question) add how to answer
      question.value && iKind.value
        ? { locale: locale.value, instruction: t(instructionKey(question.value)!) }
        : question.value && question.value.kind !== 'choice'
          ? { prompt: l(question.value.prompt), expression: question.value.expression, locale: locale.value }
          : null,
    ),
  )
}

async function finish() {
  if (!session.value || phase.value === 'finishing' || phase.value === 'results') return
  phase.value = 'finishing'
  actionError.value = null
  const id = session.value.challenge_id
  try {
    const r = await api.dailyFinish(id)
    summary.value = {
      correct_count: r.correct_count,
      total: r.total,
      completed: r.completed,
      expired: r.expired,
      xp_gained: r.xp_gained ?? 0,
      streak: r.streak ?? { current: 0, best: 0 },
      level_up: !!r.level_up,
      level: r.level ?? null,
      new_badges: r.new_badges ?? [],
      duration_ms: r.duration_ms ?? null,
      fresh: true,
    }
    if (status.value) status.value = { ...status.value, state: 'done', streak: summary.value.streak }
    setPending(false)
    if (auth.user && typeof r.total_xp === 'number') {
      auth.user.xp = r.total_xp
      if (typeof r.level === 'number') auth.user.level = r.level
    }
    phase.value = 'results'
    loadReview(id)
    announce(resultsAnnouncement(tt, { correct: r.correct_count, total: r.total, xp: r.xp_gained ?? 0 }))
    if (r.new_badges?.length) {
      badgesStore.award(r.new_badges)
      badgesOpen.value = true
    }
    await nextTick()
    if (!badgesOpen.value) resTitleEl.value?.focus()
  } catch (e) {
    // already finished (another tab): show today's result instead
    if (e instanceof ApiError && (e.code === 'validation_error' || e.code === 'daily_done')) {
      await load()
      return
    }
    actionError.value = e
    phase.value = 'question'
  }
}

async function loadReview(id: string) {
  reviewLoading.value = true
  try {
    const r = await api.dailyReview(id)
    if (r.questions.length) review.value = enrichReview(r.questions, session.value?.questions ?? [])
  } catch {
    /* the answers given on this device are shown instead */
  } finally {
    reviewLoading.value = false
  }
}

// ---------------------------------------------------------------- leaving
let leaveConfirmed = false
let pendingLeave: RouteLocationRaw | null = null
onBeforeRouteLeave((to) => {
  if (leaveConfirmed || !auth.isLoggedIn || to.name === 'login' || to.name === 'change-password') return true
  if (phase.value !== 'question') return true
  pendingLeave = to.fullPath
  quitOpen.value = true
  return false
})
function confirmQuit() {
  quitOpen.value = false
  leaveConfirmed = true
  router.push(pendingLeave ?? { name: 'learn' }).finally(() => {
    leaveConfirmed = false
  })
  pendingLeave = null
}
function cancelQuit() {
  quitOpen.value = false
  pendingLeave = null
}

// ---------------------------------------------------------------- results
const mood = computed(() => (summary.value ? dailyMood(summary.value, bonusAt.value) : 'done'))
const xp = computed(() => xpParts(summary.value?.xp_gained, xpComplete.value))
const milestone = computed(() => nextMilestone(summary.value?.streak.current ?? 0))
const celebrate = computed(() => !!summary.value?.fresh && !!summary.value.completed)
const resultTitle = computed(() =>
  mood.value === 'perfect'
    ? t('daily.resPerfect')
    : mood.value === 'bonus'
      ? t('daily.resBonus')
      : mood.value === 'done'
        ? t('daily.resDone')
        : t('daily.resEmpty'),
)

onMounted(() => {
  clock = setInterval(() => {
    now.value = Date.now()
    if (phase.value === 'question' && session.value && timeLeft.value <= 0 && !submitting.value) finish()
  }, 1000)
  load()
})
onBeforeUnmount(() => clearInterval(clock))
</script>

<template>
  <div class="dailyv">
    <div v-if="phase === 'loading'" class="loading"><span class="spinner" />{{ t('daily.loading') }}</div>

    <div v-else-if="phase === 'error'" class="card center">
      <p class="big-emoji" aria-hidden="true">😕</p>
      <p role="alert" class="err-text" data-testid="daily-error">{{ t(errorKey(loadError)) }}</p>
      <div class="row">
        <RouterLink to="/learn" class="btn btn-ghost">{{ t('results.backToMap') }}</RouterLink>
        <button type="button" class="btn" @click="load">{{ t('common.retry') }}</button>
      </div>
    </div>

    <!-- Rules first -->
    <section v-else-if="phase === 'intro'" class="intro card" aria-labelledby="daily-intro-title">
      <div class="intro-flame">
        <StreakFlame :streak="streakNow" :size="80" />
      </div>
      <p class="kicker">{{ t('daily.kicker') }}</p>
      <h1 id="daily-intro-title" class="intro-title">{{ t('daily.introTitle') }}</h1>
      <p class="intro-lead">{{ t('daily.introLead', { total }) }}</p>
      <p v-if="streakAtRisk(status)" class="risk center">🔥 {{ t('daily.keepStreak', { n: streakNow }, streakNow) }}</p>
      <h2 class="rules-title">{{ t('exam.rulesTitle') }}</h2>
      <ul class="rules">
        <li><span class="rule-icon" aria-hidden="true">🧩</span> {{ t('daily.ruleMix', { total }) }}</li>
        <li><span class="rule-icon" aria-hidden="true">⏱</span> {{ t('daily.ruleTime', { min: minutes }) }}</li>
        <li><span class="rule-icon" aria-hidden="true">🙈</span> {{ t('daily.ruleNoHelp') }}</li>
        <li><span class="rule-icon" aria-hidden="true">⭐</span> {{ t('daily.ruleXp', { xp: xpComplete, bonus: xpBonus, n: bonusAt, total }) }}</li>
        <li><span class="rule-icon" aria-hidden="true">🔥</span> {{ t('daily.ruleStreak') }}</li>
      </ul>
      <ErrorAlert :error="actionError" class="mt" />
      <div class="row">
        <RouterLink to="/learn" class="btn btn-lg btn-ghost">{{ t('exam.notNow') }}</RouterLink>
        <button type="button" class="btn btn-lg btn-yellow" data-testid="daily-start" :disabled="starting" @click="start">
          {{ starting ? t('common.loading') : t('daily.start') }}
        </button>
      </div>
    </section>

    <!-- Questions -->
    <template v-else-if="(phase === 'question' || phase === 'finishing') && session && question">
      <div class="top">
        <button type="button" class="quit" :aria-label="t('exam.leave')" @click="router.push({ name: 'learn' })">
          <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true">
            <path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
          </svg>
        </button>
        <ProgressBar class="grow" :value="answeredCount" :max="total" :label="t('daily.header', { n: idx + 1, total })" />
        <span class="pill timer" :class="{ urgent }" role="timer" :aria-label="t('exam.timeLeft', { time: spoken(timeLeft) })">
          ⏱ {{ formatCountdown(timeLeft) }}
        </span>
      </div>
      <div class="exam-row">
        <h2 class="exam-header" data-testid="daily-header">
          <span class="daily-badge">{{ t('daily.badge') }}</span>
          <span>{{ t('exam.headerShort', { n: idx + 1, total }) }}</span>
        </h2>
        <ol class="dots" :aria-label="t('exam.dotsLabel', { done: answeredCount, total })">
          <li
            v-for="(o, i) in outcomes"
            :key="i"
            class="dot"
            :class="{ ok: o === true, bad: o === false, cur: i === idx }"
            aria-hidden="true"
          />
        </ol>
      </div>
      <p v-if="skillInfo" class="world-line muted">{{ l(skillInfo.world.title) }} · {{ l(skillInfo.skill.title) }}</p>

      <QuestionCard
        :key="`q-${idx}`"
        ref="cardEl"
        :question="question"
        :feedback="feedback"
        :submitting="submitting"
        :negatives="negatives"
        :skill-key="questionSkillKey"
        :active="phase === 'question' && !quitOpen"
        input-id="daily-answer"
        @submit="submit"
        @next="next"
      />

      <ErrorAlert :error="actionError" class="mt" />

      <!-- Right / wrong only: no lesson, "Why?" or hint until the end -->
      <div class="feedback-slot">
        <div v-if="feedback" class="feedback" :class="feedback.correct ? 'fb-ok' : 'fb-bad'" data-testid="daily-feedback">
          <div class="fb-text">
            <p class="fb-title">
              <span class="fb-icon" aria-hidden="true">{{ feedback.correct ? '✓' : '✗' }}</span>
              {{ feedback.correct ? t('exam.right') : t('exam.wrong') }}
            </p>
            <p v-if="!feedback.correct" class="fb-detail">{{ t('daily.wrongHint') }}</p>
          </div>
          <button
            ref="nextBtn"
            type="button"
            class="btn btn-lg"
            :class="feedback.correct ? 'btn-green' : 'btn-red'"
            :disabled="phase === 'finishing'"
            @click="next"
          >
            {{ phase === 'finishing' ? t('common.loading') : isLast ? t('daily.finish') : t('practice.next') }}
          </button>
        </div>
      </div>

      <p v-if="!coarse && !iKind" class="kbd-hint">
        {{ isChoice ? t('practice.keyboardHintChoice', { n: choices.length }) : t('practice.keyboardHint') }}
      </p>

      <ConfirmDialog
        :open="quitOpen"
        :title="t('daily.leaveTitle')"
        :message="t('daily.leaveConfirm')"
        :confirm-label="t('exam.leave')"
        @confirm="confirmQuit"
        @cancel="cancelQuit"
      />
    </template>

    <!-- Result (just finished, or today's result seen again) -->
    <section
      v-else-if="phase === 'results' && summary"
      class="results card"
      :class="`mood-${mood}`"
      aria-labelledby="res-title"
      data-testid="daily-result"
      :data-mood="mood"
    >
      <ConfettiBurst v-if="celebrate" />
      <p class="kicker">{{ t('daily.kicker') }}</p>
      <div class="res-flame">
        <StreakFlame :streak="summary.streak.current" :size="96" :lit="summary.completed" :pop="celebrate" />
      </div>
      <h1 id="res-title" ref="resTitleEl" class="res-title" tabindex="-1">{{ resultTitle }}</h1>
      <p class="res-score" data-testid="daily-res-score">{{ t('results.score', { correct: summary.correct_count, total: summary.total }) }}</p>
      <p v-if="summary.expired" class="expired-note">⏱ {{ t('daily.expired') }}</p>

      <div v-if="summary.completed" class="xp-box" data-testid="daily-xp">
        <p class="xp-big">+{{ summary.xp_gained }} XP</p>
        <ul class="xp-parts">
          <li>✓ {{ t('daily.xpComplete', { xp: xp.base }) }}</li>
          <li v-if="xp.bonus > 0" class="xp-bonus">★ {{ t('daily.xpBonus', { xp: xp.bonus, n: bonusAt, total: summary.total }) }}</li>
          <li v-else class="muted">{{ t('daily.xpBonusMissed', { xp: xpBonus, n: bonusAt, total: summary.total }) }}</li>
        </ul>
        <p v-if="summary.level_up && summary.level" class="level-up">🎉 {{ t('results.levelUp') }} {{ t('results.level', { n: summary.level }) }}</p>
      </div>
      <p v-else class="encourage">{{ t('daily.noXp') }}</p>

      <div class="streak-box" data-testid="daily-streak">
        <p class="streak-line">
          <strong>{{ t('daily.streakDays', { n: summary.streak.current }, summary.streak.current) }}</strong>
          <span v-if="summary.streak.best > 0" class="muted"> · {{ t('daily.best', { n: summary.streak.best }, summary.streak.best) }}</span>
        </p>
        <p v-if="milestone && summary.completed" class="muted">
          {{ t('daily.toMilestone', { n: milestone - summary.streak.current, goal: milestone }, milestone - summary.streak.current) }}
        </p>
      </div>
      <p v-if="summary.duration_ms != null" class="muted">{{ t('results.time', { time: formatDuration(summary.duration_ms) }) }}</p>

      <div v-if="summary.new_badges.length" class="new-badges">
        <ul>
          <li v-for="b in summary.new_badges" :key="b.key">
            <RouterLink to="/badges" class="nb-link">
              <BadgeIcon :icon="b.icon" :badge-key="b.key" :category="b.category" :size="40" />
              <span>{{ l(b.title) }}</span>
            </RouterLink>
          </li>
        </ul>
      </div>
      <NewBadgesDialog
        v-if="summary.new_badges.length"
        :badges="summary.new_badges"
        :open="badgesOpen"
        :fallback-focus="resTitleEl"
        @close="badgesOpen = false"
      />

      <p class="next" data-testid="daily-next-result">
        <span aria-hidden="true">⏳</span> {{ t('daily.nextIn') }}
        <span class="countdown" aria-hidden="true">{{ formatCountdown(nextIn) }}</span>
        <span class="sr-only">{{ spoken(nextIn) }}</span>
      </p>

      <section class="review" aria-labelledby="review-title">
        <h2 id="review-title" class="review-title">{{ t('review.title') }}</h2>
        <div v-if="reviewLoading && !mistakes.length" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
        <p v-else-if="!mistakes.length" class="encourage">{{ t('review.empty') }}</p>
        <ol v-else class="review-list">
          <li v-for="(m, mi) in mistakes" :key="m.id ?? mi" class="review-item">
            <p v-if="m.prompt && l(m.prompt)" class="ri-prompt"><MathText :text="l(m.prompt)" /></p>
            <FigureView v-if="m.figure" :figure="m.figure" :locale="locale" size="sm" />
            <template v-if="m.expression"><p class="ri-expr"><MathText :text="m.expression" :locale="locale" display /></p></template>
            <dl class="ri-answers">
              <div class="ri-yours">
                <dt>{{ t('review.yourAnswer') }}</dt>
                <dd :class="{ struck: !!m.your_answer }">
                  <AnswerView v-if="m.your_answer" :answer="m.your_answer" :question="m" :locale="locale" tone="wrong" />
                  <span v-else class="no-answer">{{ t('review.noAnswer') }}</span>
                </dd>
              </div>
              <div class="ri-correct">
                <dt>{{ t('review.correctAnswer') }}</dt>
                <dd><AnswerView :answer="m.correct_answer ?? '—'" :question="m" :locale="locale" tone="right" /></dd>
              </div>
            </dl>
            <div v-if="m.diagnosis && l(m.diagnosis.message)" class="why-box">
              <p class="why-title"><span class="why-icon" aria-hidden="true">?</span> {{ t('practice.why') }}</p>
              <p class="why-text"><MathText :text="l(m.diagnosis.message)" :locale="locale" /></p>
            </div>
            <p v-if="m.explanation && l(m.explanation)" class="ri-expl"><MathText :text="l(m.explanation)" :locale="locale" /></p>
          </li>
        </ol>
      </section>

      <div class="row">
        <RouterLink to="/learn" class="btn btn-lg btn-yellow" data-testid="daily-back">{{ t('results.backToMap') }}</RouterLink>
      </div>
    </section>
  </div>
</template>

<style scoped>
.dailyv {
  max-width: 640px;
  margin: 0 auto;
}
.center {
  text-align: center;
}
.big-emoji {
  font-size: 3rem;
  margin: 0;
}
.err-text {
  font-weight: 700;
}
.row {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.75rem;
  margin-top: 1rem;
}
.mt {
  margin-top: 0.75rem;
}
.muted {
  color: var(--c-muted);
  font-weight: 600;
}
.kicker {
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--c-yellow-ink);
  margin: 0;
  text-align: center;
}

/* rules */
.intro {
  padding: 1.5rem 1.25rem;
  border: 3px solid var(--c-yellow-line);
  animation: bounce-in 0.3s ease both;
}
.intro-flame,
.res-flame {
  display: flex;
  justify-content: center;
}
.intro-title {
  text-align: center;
  font-size: clamp(1.5rem, 6vw, 2.1rem);
  margin: 0.25rem 0 0.5rem;
  overflow-wrap: anywhere;
}
.intro-lead {
  text-align: center;
  font-weight: 700;
  font-size: 1.05rem;
  color: var(--c-ink-soft);
  margin: 0 auto 0.75rem;
  max-width: 32rem;
}
.risk {
  font-weight: 800;
  color: var(--c-orange-ink);
  margin: 0 0 0.5rem;
}
.rules-title {
  font-size: 1.1rem;
  margin: 1rem 0 0.5rem;
}
.rules {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.5rem;
}
.rules li {
  display: flex;
  gap: 0.6rem;
  align-items: flex-start;
  padding: 0.55rem 0.75rem;
  border-radius: var(--radius-sm);
  background: var(--c-surface-2);
  font-weight: 700;
  line-height: 1.4;
}
.rule-icon {
  flex: none;
  width: 1.6rem;
  text-align: center;
}
.countdown {
  font-family: var(--font-num);
  font-weight: 900;
  white-space: nowrap;
  color: var(--c-primary-dark);
}
.encourage {
  font-weight: 700;
  max-width: 32rem;
  margin: 0.75rem auto;
  text-align: center;
}

/* question screen */
.top {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}
.grow {
  flex: 1;
}
.quit {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  border: 0;
  background: transparent;
  color: var(--c-muted);
  cursor: pointer;
  display: grid;
  place-items: center;
}
.quit:hover {
  background: var(--c-card);
  color: var(--c-ink);
}
.timer {
  font-family: var(--font-num);
  font-size: 1rem;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  white-space: nowrap;
}
.timer.urgent {
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
.exam-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 0.5rem 0.75rem;
  margin: 0.6rem 0 0.25rem;
}
.exam-header {
  margin: 0;
  font-size: 1.2rem;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
.daily-badge {
  font-size: 0.78rem;
  font-weight: 900;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  padding: 0.15rem 0.6rem;
  border-radius: 999px;
  background: var(--c-orange);
  color: #2a1000;
}
.dots {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}
.dot {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: var(--c-line);
}
.dot.cur {
  box-shadow: 0 0 0 2px var(--c-primary);
}
.dot.ok {
  background: var(--c-green);
}
.dot.bad {
  background: var(--c-red);
}
.world-line {
  margin: 0 0 0.75rem;
  font-size: 0.9rem;
  overflow-wrap: anywhere;
}
.feedback {
  margin-top: 1rem;
  border-radius: var(--radius);
  padding: 1rem 1.1rem;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  animation: bounce-in 0.25s ease both;
}
.fb-ok {
  background: var(--c-green-soft);
  border: 3px solid var(--c-green-line);
  color: var(--c-green-ink);
}
.fb-bad {
  background: var(--c-red-soft);
  border: 3px solid var(--c-red-line);
  color: var(--c-red-ink);
}
.fb-text {
  flex: 1;
  min-width: 12rem;
}
.fb-title {
  font-size: 1.35rem;
  font-weight: 900;
  margin: 0;
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
.fb-icon {
  display: inline-grid;
  place-items: center;
  width: 34px;
  height: 34px;
  border-radius: 50%;
  color: #fff;
  font-size: 1.2rem;
}
.fb-ok .fb-icon {
  background: var(--c-green);
}
.fb-bad .fb-icon {
  background: var(--c-red);
}
.fb-detail {
  margin: 0.35rem 0 0;
  font-weight: 700;
}
.kbd-hint {
  text-align: center;
  color: var(--c-muted);
  font-size: 0.85rem;
  margin-top: 1.25rem;
}
@media (pointer: coarse) {
  .kbd-hint {
    display: none;
  }
}

/* result */
.results {
  position: relative;
  overflow: hidden;
  text-align: center;
  padding: 1.75rem 1.25rem;
  animation: bounce-in 0.35s ease both;
}
.mood-perfect,
.mood-bonus {
  border: 3px solid var(--c-yellow);
}
.mood-done {
  border: 3px solid var(--c-green-line);
}
.res-title {
  font-size: clamp(1.8rem, 8vw, 2.5rem);
  margin: 0.25rem 0;
  overflow-wrap: anywhere;
}
.res-title:focus {
  outline: none;
}
.res-title:focus-visible {
  box-shadow: var(--focus);
  border-radius: 12px;
}
.res-score {
  font-size: 1.25rem;
  font-weight: 800;
  margin: 0.25rem 0 0.5rem;
}
.expired-note {
  font-weight: 700;
}
.xp-box {
  margin: 0.75rem auto;
  max-width: 26rem;
  border-radius: var(--radius-sm);
  background: var(--c-yellow-soft);
  border: 2px solid var(--c-yellow-line);
  color: var(--c-yellow-ink);
  padding: 0.75rem 1rem;
}
.xp-big {
  margin: 0;
  font-family: var(--font-num);
  font-weight: 900;
  font-size: clamp(2rem, 9vw, 2.6rem);
  line-height: 1.1;
  animation: pop 0.6s 0.35s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
.xp-parts {
  list-style: none;
  margin: 0.35rem 0 0;
  padding: 0;
  font-weight: 800;
  display: grid;
  gap: 0.15rem;
}
.xp-parts .muted {
  color: var(--c-yellow-ink);
  opacity: 0.85;
}
.level-up {
  margin: 0.4rem 0 0;
  font-weight: 900;
}
.streak-box {
  margin: 0.5rem auto;
  max-width: 26rem;
  border-radius: var(--radius-sm);
  background: var(--c-orange-soft);
  color: var(--c-orange-ink);
  padding: 0.6rem 1rem;
}
.streak-box p {
  margin: 0;
}
.streak-box .muted {
  color: var(--c-orange-ink);
}
.streak-line strong {
  font-size: 1.15rem;
}
.next {
  margin: 0.75rem 0;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.new-badges {
  margin: 0 auto 1rem;
  background: var(--c-yellow-soft);
  border-radius: var(--radius-sm);
  padding: 0.75rem 1rem;
  max-width: 480px;
}
.new-badges ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.5rem 1rem;
}
.nb-link {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  min-height: 44px;
  text-decoration: none;
  color: var(--c-ink);
  font-weight: 800;
}
.review {
  margin: 0.5rem 0 1rem;
  text-align: left;
}
.review-title {
  text-align: center;
  font-size: 1.35rem;
  margin: 0 0 0.75rem;
}
.review-list {
  list-style: none;
  margin: 0 0 0.75rem;
  padding: 0;
  display: grid;
  gap: 0.75rem;
}
.review-item {
  border: 2px solid var(--c-line);
  border-left: 6px solid var(--c-red);
  border-radius: var(--radius-sm);
  padding: 0.75rem 0.85rem;
  background: var(--c-card);
  min-width: 0;
}
.ri-prompt {
  margin: 0;
  font-weight: 700;
  color: var(--c-ink-soft);
  font-size: 0.95rem;
}
.ri-expr {
  margin: 0.2rem 0 0.5rem;
  font-family: var(--font-num);
  font-weight: 900;
  font-size: 1.5rem;
  min-width: 0;
}
.ri-answers {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin: 0;
}
.ri-answers > div {
  flex: 1 1 8rem;
  border-radius: 10px;
  padding: 0.35rem 0.6rem;
}
.ri-answers dt {
  font-size: 0.8rem;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}
.ri-answers dd {
  margin: 0;
  font-family: var(--font-num);
  font-weight: 900;
  font-size: 1.25rem;
  overflow-wrap: anywhere;
}
.ri-yours {
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
.ri-yours .no-answer {
  color: var(--c-red-ink);
  font-style: italic;
  font-family: var(--font);
  font-size: 1.05rem;
}
.ri-yours dd.struck {
  text-decoration: line-through;
  text-decoration-thickness: 2px;
}
.ri-correct {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.ri-expl {
  margin: 0.5rem 0 0;
  font-weight: 600;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
.why-box {
  margin: 0.6rem 0 0.2rem;
  padding: 0.6rem 0.75rem;
  border-radius: var(--radius-sm);
  background: var(--c-yellow-soft);
  border: 2px solid var(--c-yellow-line);
  color: var(--c-yellow-ink);
}
.why-title {
  margin: 0;
  display: flex;
  align-items: center;
  gap: 0.4rem;
  font-weight: 900;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  font-size: 0.9rem;
}
.why-icon {
  display: inline-grid;
  place-items: center;
  width: 1.5rem;
  height: 1.5rem;
  border-radius: 50%;
  background: var(--c-yellow);
  color: var(--c-on-yellow);
  font-weight: 900;
}
.why-text {
  margin: 0.3rem 0 0;
  font-weight: 700;
  line-height: 1.45;
  overflow-wrap: anywhere;
}
</style>
