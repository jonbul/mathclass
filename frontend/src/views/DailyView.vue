<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { api, ApiError } from '@/api/client'
import { resumedAnswers } from '@/utils/answerFlow'
import type { Badge, DailyQuestion, DailySession, DailyStatus, DailyStreak, ReviewQuestion } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import { useBadgesStore } from '@/stores/badges'
import { useL10n } from '@/composables/useL10n'
import { announce, resultsAnnouncement } from '@/composables/useAnnouncer'
import { useLeaveGuard } from '@/composables/useLeaveGuard'
import { usePlayClock, useSpokenCountdown } from '@/composables/usePlayClock'
import { useReview } from '@/composables/useReview'
import { useTimedPlay } from '@/composables/useTimedPlay'
import { negativesPossible } from '@/utils/answer'
import { errorKey } from '@/utils/errors'
import { formatDuration } from '@/utils/format'
import { formatCountdown } from '@/utils/exam'
import { leavesFreely } from '@/utils/leave'
import { answeredQuestion, missedOf } from '@/utils/review'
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
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import ConfettiBurst from '@/components/ConfettiBurst.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import StreakFlame from '@/components/StreakFlame.vue'
import KeyboardHint from '@/components/play/KeyboardHint.vue'
import NewBadgesBox from '@/components/play/NewBadgesBox.vue'
import OutcomeDots from '@/components/play/OutcomeDots.vue'
import PlayTop from '@/components/play/PlayTop.vue'
import ReviewSection from '@/components/play/ReviewSection.vue'
import TimedFeedback from '@/components/play/TimedFeedback.vue'
import TimerPill from '@/components/play/TimerPill.vue'

/**
 * Today's daily challenge (cycle 14, docs/API.md "Daily challenge"): the rules, then 8 questions
 * in exam style ("Daily challenge — 3/8", the clock, no lesson / "Why?" / hint), then a friendly
 * result with the XP earned, the streak flame and the review with diagnoses. Coming back after
 * finishing shows today's result and the countdown to the next challenge.
 */
const { t } = useI18n()
const { l } = useL10n()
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
const starting = ref(false)
const answers = ref<ReviewQuestion[]>([])
const badgesOpen = ref(false)
const resTitleEl = ref<HTMLElement | null>(null)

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

const total = computed(() => session.value?.total ?? status.value?.total ?? DAILY_TOTAL)
const minutes = computed(() => status.value?.time_limit_minutes || DAILY_MINUTES)
const xpComplete = computed(() => status.value?.xp_complete ?? DAILY_XP)
const xpBonus = computed(() => status.value?.xp_bonus ?? DAILY_BONUS_XP)
const bonusAt = computed(() => status.value?.bonus_threshold ?? DAILY_BONUS_AT)

const { idx, outcomes, feedback, submitting, actionError, question, answeredCount, isLast, placeAt, focusQuestion, submit, next } =
  useTimedPlay<DailyQuestion>({
    questions: () => session.value?.questions ?? [],
    total,
    send: (q, answer) => api.dailyAnswer(session.value!.challenge_id, { question_id: q.id, answer, question_index: q.index }),
    review: () => api.dailyReview(session.value!.challenge_id),
    overCodes: ['daily_expired'],
    finish,
    answered: (q, answer, r) => (answers.value = [...answers.value, answeredQuestion(q, answer, r, { explanation: null, diagnosis: null })]),
  })
const { now, timeLeft } = usePlayClock({
  deadline: () => session.value?.expires_at,
  asking: () => phase.value === 'question',
  tick: () => {
    if (phase.value === 'question' && session.value && timeLeft.value <= 0 && !submitting.value) finish()
  },
})
const spoken = useSpokenCountdown()
const { review, reviewLoading, loadReview } = useReview(api.dailyReview, () => session.value?.questions)
const { quitOpen, confirmQuit, cancelQuit } = useLeaveGuard({
  ask: (to) => !leavesFreely(auth.isLoggedIn, to.name) && phase.value === 'question',
  home: () => ({ name: 'learn' }),
})

const skillInfo = computed(() => (question.value?.skill_id != null ? curriculum.findSkill(question.value.skill_id) : null))
const negatives = computed(() => negativesPossible(skillInfo.value?.world?.key ?? '', question.value?.expression ?? '', skillInfo.value?.skill?.key))
const questionSkillKey = computed(() => skillInfo.value?.skill?.key)
const nextIn = computed(() => nextChallengeAt(status.value, new Date(now.value)).getTime() - now.value)
const streakNow = computed(() => status.value?.streak?.current ?? 0)
/** Wrong and unanswered questions (unanswered count as wrong), in question order. */
const mistakes = computed(() => missedOf(review.value ?? answers.value))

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
      const kept = resumedAnswers(s.questions, r.questions)
      done = kept.outcomes
      answers.value = kept.answers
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
  const open = placeAt(done)
  phase.value = 'question'
  now.value = Date.now()
  if (!open || timeLeft.value <= 0) finish()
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

// ---------------------------------------------------------------- finishing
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

onMounted(load)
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
      <PlayTop :quit-label="t('exam.leave')" :value="answeredCount" :max="total" :label="t('daily.header', { n: idx + 1, total })" @quit="router.push({ name: 'learn' })">
        <TimerPill :ms="timeLeft" />
      </PlayTop>
      <div class="exam-row">
        <h2 class="exam-header" data-testid="daily-header">
          <span class="daily-badge">{{ t('daily.badge') }}</span>
          <span>{{ t('exam.headerShort', { n: idx + 1, total }) }}</span>
        </h2>
        <OutcomeDots :outcomes="outcomes" :current="idx" :label="t('exam.dotsLabel', { done: answeredCount, total })" />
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
      <TimedFeedback
        ref="feedbackEl"
        :feedback="feedback"
        :hint="t('daily.wrongHint')"
        :finishing="phase === 'finishing'"
        :last="isLast"
        :finish-label="t('daily.finish')"
        data-testid="daily-feedback"
        @next="next"
      />

      <KeyboardHint :question="question" />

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

      <NewBadgesBox :badges="summary.new_badges" :open="badgesOpen" :fallback-focus="resTitleEl" @close="badgesOpen = false" />

      <p class="next" data-testid="daily-next-result">
        <span aria-hidden="true">⏳</span> {{ t('daily.nextIn') }}
        <span class="countdown" aria-hidden="true">{{ formatCountdown(nextIn) }}</span>
        <span class="sr-only">{{ spoken(nextIn) }}</span>
      </p>

      <ReviewSection :items="mistakes" :loading="reviewLoading">
        <template #empty><p class="encourage">{{ t('review.empty') }}</p></template>
      </ReviewSection>

      <div class="row">
        <RouterLink to="/learn" class="btn btn-lg btn-yellow" data-testid="daily-back">{{ t('results.backToMap') }}</RouterLink>
      </div>
    </section>
  </div>
</template>

<style scoped src="@/styles/play.css"></style>
<style scoped src="@/styles/play-rules.css"></style>
<style scoped src="@/styles/play-timed.css"></style>
<style scoped>
.dailyv {
  max-width: 640px;
  margin: 0 auto;
}
.kicker {
  color: var(--c-yellow-ink);
}
.intro {
  border: 3px solid var(--c-yellow-line);
}
.intro-flame,
.res-flame {
  display: flex;
  justify-content: center;
}
.risk {
  font-weight: 800;
  color: var(--c-orange-ink);
  margin: 0 0 0.5rem;
}
.exam-header {
  flex-wrap: wrap;
}
.daily-badge {
  background: var(--c-orange);
  color: #2a1000;
}
.results {
  padding: 1.75rem 1.25rem;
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
}
.res-score {
  margin: 0.25rem 0 0.5rem;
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
</style>
