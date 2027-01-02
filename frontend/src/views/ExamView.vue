<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { api, ApiError } from '@/api/client'
import { resumedAnswers } from '@/utils/answerFlow'
import type {
  ExamFinishResult,
  ExamQuestion,
  ExamReviewQuestion,
  ExamSession,
  ExamStatus,
  ReviewQuestion,
  Skill,
} from '@/api/types'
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
import { formatDateTime, formatDuration } from '@/utils/format'
import { forgetExam, formatCountdown, loadExam, msUntil, saveExam } from '@/utils/exam'
import { interactiveKind } from '@/utils/interactive'
import { leavesFreely } from '@/utils/leave'
import { answeredQuestion, missedOf } from '@/utils/review'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import ConfettiBurst from '@/components/ConfettiBurst.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import KeyboardHint from '@/components/play/KeyboardHint.vue'
import NewBadgesBox from '@/components/play/NewBadgesBox.vue'
import OutcomeDots from '@/components/play/OutcomeDots.vue'
import PlayTop from '@/components/play/PlayTop.vue'
import ReviewSection from '@/components/play/ReviewSection.vue'
import TimedFeedback from '@/components/play/TimedFeedback.vue'
import TimerPill from '@/components/play/TimerPill.vue'

/**
 * A world's skip exam (cycle 11, docs/API.md "World exams"): rules first, then 12 questions with
 * the practice keypad and figures but no lesson, "Why?", explanations or XP; a clear
 * "Exam — 3/12" header and the clock. Results: a celebration and "World N unlocked!" on 12/12,
 * otherwise the score, the review with diagnoses, when to retry and a nudge to practise.
 * A finished world's exam can be repeated to review it (cycle 58): same questions and clock, as often
 * as wanted, nothing to win or lose.
 */
const props = defineProps<{ worldKey: string }>()

const { t } = useI18n()
const { l, locale } = useL10n()
const tt = (k: string, p?: Record<string, unknown>) => t(k, p ?? {})
const router = useRouter()
const auth = useAuthStore()
const curriculum = useCurriculumStore()
const badgesStore = useBadgesStore()

type Phase = 'loading' | 'error' | 'intro' | 'cooldown' | 'question' | 'finishing' | 'results'
const phase = ref<Phase>('loading')
const loadError = ref<unknown>(null)
const status = ref<ExamStatus | null>(null)
/** Cooldown end when the server refused to start (`exam_cooldown`) or after a fail. */
const retryAt = ref<string | null>(null)
const exam = ref<ExamSession | null>(null)
const starting = ref(false)
const result = ref<ExamFinishResult | null>(null)
const answers = ref<ReviewQuestion[]>([])
const unlockedSkills = ref<Skill[]>([])
const badgesOpen = ref(false)
const resTitleEl = ref<HTMLElement | null>(null)

const worldIndex = computed(() => curriculum.data?.worlds.findIndex((w) => w.key === props.worldKey) ?? -1)
const world = computed(() => (worldIndex.value >= 0 ? curriculum.data!.worlds[worldIndex.value] : null))
const worldNumber = computed(() => worldIndex.value + 1)
const nextWorld = computed(() => (worldIndex.value >= 0 ? (curriculum.data!.worlds[worldIndex.value + 1] ?? null) : null))
const prevWorld = computed(() => (worldIndex.value > 0 ? curriculum.data!.worlds[worldIndex.value - 1] : null))
const worldName = computed(() => (world.value ? l(world.value.title) : ''))

/** Repeating a finished world's exam: what the running (or finished) exam says, else what is offered. */
const isReview = computed(() => result.value?.review ?? exam.value?.review ?? !!status.value?.review)

const total = computed(() => exam.value?.total ?? exam.value?.questions.length ?? status.value?.total ?? 12)

const { idx, outcomes, feedback, submitting, actionError, question, answeredCount, isLast, placeAt, focusQuestion, submit, next } =
  useTimedPlay<ExamQuestion>({
    questions: () => exam.value?.questions ?? [],
    total,
    send: (q, answer) => api.examAnswer(exam.value!.exam_id, { question_id: q.id, answer, question_index: q.index }),
    review: () => api.examReview(exam.value!.exam_id),
    overCodes: ['exam_expired'],
    finish,
    answered: (q, answer, r) => (answers.value = [...answers.value, answeredQuestion(q, answer, r, { explanation: null, diagnosis: null })]),
  })
const { now, timeLeft, startClock } = usePlayClock({
  deadline: () => exam.value?.expires_at,
  asking: () => phase.value === 'question',
  tick: () => {
    if (phase.value === 'question' && exam.value && timeLeft.value <= 0 && !submitting.value) finish()
    if (phase.value === 'cooldown' && retryAt.value && cooldownLeft.value <= 0) {
      retryAt.value = null
      load()
    }
  },
})
const spoken = useSpokenCountdown()
const { review, reviewLoading, loadReview } = useReview(api.examReview, () => exam.value?.questions)
const { quitOpen, confirmQuit, cancelQuit } = useLeaveGuard({
  ask: (to) => !leavesFreely(auth.isLoggedIn, to.name) && phase.value === 'question',
  home: () => ({ name: 'learn' }),
})

const missed = computed(() => outcomes.value.filter((o) => o === false).length)
const skillOf = computed(() => (question.value?.skill_id != null ? curriculum.findSkill(question.value.skill_id)?.skill ?? null : null))
const negatives = computed(() => negativesPossible(props.worldKey, question.value?.expression ?? '', skillOf.value?.key))
const questionSkillKey = computed(() => skillOf.value?.key)
const cooldownLeft = computed(() => msUntil(retryAt.value, now.value))
const minutes = computed(() => status.value?.time_limit_minutes || 30)
const cooldownHours = computed(() => status.value?.cooldown_hours || 24)
/** Wrong and unanswered questions (unanswered count as wrong in an exam), in question order. */
const mistakes = computed(() => missedOf(review.value ?? answers.value))

// ---------------------------------------------------------------- loading / starting
async function load() {
  phase.value = 'loading'
  loadError.value = null
  actionError.value = null
  exam.value = null
  result.value = null
  try {
    await curriculum.load().catch(() => null)
    const s = await api.examStatus(props.worldKey)
    status.value = s
    if ((s.reason === 'in_progress' || s.review === 'in_progress') && s.active_exam) {
      await resume(s.active_exam.exam_id)
      return
    }
    if (!s.review && s.reason === 'cooldown' && s.retry_at) {
      retryAt.value = s.retry_at
      phase.value = 'cooldown'
      return
    }
    phase.value = 'intro'
  } catch (e) {
    loadError.value = e
    phase.value = 'error'
  }
}

async function start() {
  if (starting.value) return
  starting.value = true
  actionError.value = null
  try {
    const e = await api.startExam(props.worldKey, isReview.value)
    e.questions.sort((a, b) => a.index - b.index)
    saveExam(e)
    result.value = null
    review.value = null
    answers.value = []
    begin(e, [])
  } catch (e) {
    if (e instanceof ApiError && e.code === 'exam_cooldown') {
      retryAt.value = e.field('retry_at')
      phase.value = retryAt.value ? 'cooldown' : 'intro'
      if (!retryAt.value) actionError.value = e
    } else if (e instanceof ApiError && e.code === 'exam_in_progress' && e.field('exam_id')) {
      const w = e.field('world_key')
      if (!w || w === props.worldKey) await resume(e.field('exam_id')!)
      else await showConflict(e, w)
    } else if (e instanceof ApiError && e.code === 'exam_not_needed') {
      curriculum.invalidate()
      await load()
    } else {
      actionError.value = e
    }
  } finally {
    starting.value = false
  }
}

/**
 * Another world's exam is running (start refused with `exam_in_progress`): say so with the time it
 * has left and a way to it, instead of jumping there (cycle 12).
 */
async function showConflict(e: ApiError, worldKey: string) {
  let active = status.value?.active_exam ?? null
  try {
    const s = await api.examStatus(props.worldKey)
    status.value = s
    active = s.active_exam ?? active
  } catch {
    /* keep what the error said */
  }
  const expires = e.field('expires_at') ?? active?.expires_at ?? null
  status.value = {
    ...(status.value as ExamStatus),
    available: false,
    reason: 'other_exam_in_progress',
    review: null,
    active_exam: { exam_id: e.field('exam_id')!, world_key: worldKey, expires_at: expires ?? '' },
  }
  phase.value = 'intro'
}

function begin(e: ExamSession, done: (boolean | null)[]) {
  exam.value = e
  const open = placeAt(done)
  startClock()
  phase.value = 'question'
  if (!open) finish()
  else focusQuestion()
}

/** Continue a running exam: questions kept on this device (or rebuilt from the review). */
async function resume(examId: string) {
  const r = await api.examReview(examId)
  if (r.finished) {
    forgetExam(examId)
    curriculum.invalidate()
    await load()
    return
  }
  const qs = [...r.questions].sort((a, b) => (a.index ?? 0) - (b.index ?? 0))
  const kept = loadExam(examId)
  const e: ExamSession = kept ?? {
    exam_id: r.exam_id,
    world_id: r.world_id,
    world_key: r.world_key,
    total: r.total,
    started_at: r.started_at,
    expires_at: r.expires_at,
    review: r.review,
    questions: qs.map((q: ExamReviewQuestion, i) => ({
      id: q.id ?? String(i),
      index: q.index ?? i,
      skill_id: q.skill_id,
      kind: interactiveKind(q) ?? (q.kind === 'choice' && q.choices?.length ? 'choice' : 'numeric'),
      input: q.input ?? null,
      match: q.match ?? null,
      order: q.order ?? null,
      number_line: q.number_line ?? null,
      prompt: q.prompt ?? { en: '', es: '', eu: '', ca: '', gl: '' },
      expression: q.expression,
      choices: q.choices ?? null,
      choice_labels: q.choice_labels ?? null,
      figure: q.figure ?? null,
    })),
  }
  e.expires_at = r.expires_at || e.expires_at
  e.questions.sort((a, b) => a.index - b.index)
  const done = resumedAnswers(e.questions, qs)
  answers.value = done.answers
  begin(e, done.outcomes)
}

// ---------------------------------------------------------------- finishing
async function finish() {
  if (!exam.value || phase.value === 'finishing' || phase.value === 'results') return
  phase.value = 'finishing'
  actionError.value = null
  const id = exam.value.exam_id
  try {
    const r = await api.examFinish(id)
    result.value = r
    forgetExam(id)
    retryAt.value = r.passed ? null : r.retry_at
    phase.value = 'results'
    loadReview(id)
    announce(resultsAnnouncement(tt, { correct: r.correct_count, total: r.total }))
    if (r.new_badges?.length) {
      badgesStore.award(r.new_badges)
      badgesOpen.value = true
    }
    await curriculum.load(true)
    unlockedSkills.value = (r.unlocked_skill_ids ?? [])
      .map((sid) => curriculum.findSkill(sid)?.skill)
      .filter((s): s is Skill => !!s)
    await nextTick()
    if (!badgesOpen.value) resTitleEl.value?.focus()
  } catch (e) {
    actionError.value = e
    phase.value = 'question'
  }
}

// ---------------------------------------------------------------- results
const passed = computed(() => !!result.value?.passed)
const failTitle = computed(() => {
  const r = result.value
  if (!r) return ''
  if (r.total - r.correct_count === 1) return t('exam.soClose')
  return r.correct_count >= r.total / 2 ? t('exam.goodTry') : t('exam.keepGoing')
})
const firstOpenSkill = computed(() => {
  // practise suggestion: the first unlocked skill below 2 stars in the previous world, this one, else anywhere
  for (const w of [prevWorld.value, world.value, ...(curriculum.data?.worlds ?? [])]) {
    const s = w?.skills.find((x) => x.unlocked && x.stars < 2)
    if (s) return s
  }
  return null
})
/** After a pass the player continues in the next world (the passed one is skipped); the last world stays. */
const continueWorld = computed(() => nextWorld.value ?? world.value)
function goToWorld() {
  router.push({ name: 'learn', query: { world: continueWorld.value?.key ?? props.worldKey } })
}

const isForbidden = computed(() => loadError.value instanceof ApiError && (loadError.value.code === 'forbidden' || loadError.value.code === 'not_found'))
const introReason = computed(() =>
  status.value?.review === 'other_exam_in_progress' ? status.value.review : (status.value?.reason ?? null),
)
const kicker = computed(() => t(isReview.value ? 'exam.review.kicker' : 'exam.kicker', { n: worldNumber.value }))
/** Time left on the exam running in another world. */
const runningLeft = computed(() => msUntil(status.value?.active_exam?.expires_at, now.value))

onMounted(load)
watch(
  () => props.worldKey,
  (n, o) => {
    if (n !== o) load()
  },
)
</script>

<template>
  <div class="exam">
    <div v-if="phase === 'loading'" class="loading"><span class="spinner" />{{ t('exam.loading') }}</div>

    <div v-else-if="phase === 'error'" class="card center">
      <p class="big-emoji" aria-hidden="true">{{ isForbidden ? '🔒' : '😕' }}</p>
      <p role="alert" class="err-text">
        {{ isForbidden ? t('exam.notAvailable') : t(errorKey(loadError)) }}
      </p>
      <div class="row">
        <RouterLink to="/learn" class="btn btn-ghost">{{ t('results.backToMap') }}</RouterLink>
        <button v-if="!isForbidden" type="button" class="btn" @click="load">{{ t('common.retry') }}</button>
      </div>
    </div>

    <!-- Rules first -->
    <section v-else-if="phase === 'intro'" class="intro card" aria-labelledby="exam-title">
      <p class="kicker">{{ kicker }}</p>
      <h1 id="exam-title" class="intro-title">
        <span aria-hidden="true">🎓</span> {{ t('exam.introTitle', { world: worldName }) }}
      </h1>
      <template v-if="status?.available || status?.review === 'available'">
        <p class="intro-lead">{{ isReview ? t('exam.review.introLead') : t('exam.introLead', { total }) }}</p>
        <h2 class="rules-title">{{ t('exam.rulesTitle') }}</h2>
        <ul class="rules">
          <li><span class="rule-icon" aria-hidden="true">🧩</span> {{ t('exam.ruleMix', { total }) }}</li>
          <li v-if="!isReview"><span class="rule-icon" aria-hidden="true">🎯</span> {{ t('exam.rulePerfect', { total }) }}</li>
          <li><span class="rule-icon" aria-hidden="true">🙈</span> {{ t('exam.ruleNoHelp') }}</li>
          <li><span class="rule-icon" aria-hidden="true">⏱</span> {{ t('exam.ruleTime', { min: minutes }) }}</li>
          <li><span class="rule-icon" aria-hidden="true">🔁</span> {{ isReview ? t('exam.review.ruleRetry') : t('exam.ruleRetry', { h: cooldownHours }) }}</li>
          <li><span class="rule-icon" aria-hidden="true">⭐</span> {{ isReview ? t('exam.review.ruleNoStars') : t('exam.ruleNoStars') }}</li>
        </ul>
        <ErrorAlert :error="actionError" class="mt" />
        <div class="row">
          <RouterLink to="/learn" class="btn btn-lg btn-ghost">{{ t('exam.notNow') }}</RouterLink>
          <button type="button" class="btn btn-lg btn-green" data-testid="exam-start" :disabled="starting" @click="start">
            {{ starting ? t('common.loading') : t('exam.start') }}
          </button>
        </div>
      </template>
      <template v-else>
        <p class="intro-lead" role="status">
          {{
            introReason === 'passed'
              ? t('exam.alreadyPassed')
              : introReason === 'already_unlocked'
                ? t('exam.alreadyUnlocked')
                : introReason === 'other_exam_in_progress'
                  ? t('exam.otherRunningAny')
                  : t('exam.notAvailable')
          }}
        </p>
        <p v-if="introReason === 'other_exam_in_progress' && runningLeft > 0" class="intro-lead" data-testid="running-left">
          {{ t('exam.timeLeftLead') }}
          <span class="countdown" aria-hidden="true">{{ formatCountdown(runningLeft) }}</span>
          <span class="sr-only">{{ spoken(runningLeft) }}</span>
        </p>
        <div class="row">
          <RouterLink
            v-if="introReason === 'other_exam_in_progress' && status?.active_exam"
            :to="{ name: 'exam', params: { worldKey: status.active_exam.world_key } }"
            class="btn btn-lg btn-green"
          >
            {{ t('exam.goToRunning') }}
          </RouterLink>
          <RouterLink to="/learn" class="btn btn-lg btn-yellow">{{ t('results.backToMap') }}</RouterLink>
        </div>
      </template>
    </section>

    <!-- Cooldown (start refused, or after a fail when coming back) -->
    <section v-else-if="phase === 'cooldown'" class="intro card center" aria-labelledby="cd-title">
      <p class="big-emoji" aria-hidden="true">⏳</p>
      <h1 id="cd-title" class="intro-title">{{ t('exam.cooldownTitle') }}</h1>
      <p class="intro-lead">
        {{ t('exam.cooldownLead') }}
        <span class="countdown big" aria-hidden="true" data-testid="cooldown">{{ formatCountdown(cooldownLeft) }}</span>
        <span class="sr-only">{{ spoken(cooldownLeft) }}</span>
      </p>
      <p class="muted">{{ t('exam.retryAt', { when: formatDateTime(retryAt, locale) }) }}</p>
      <p class="encourage">{{ t('exam.cooldownHint') }}</p>
      <div class="row">
        <RouterLink
          v-if="firstOpenSkill"
          :to="{ name: 'practice', params: { skillId: firstOpenSkill.id } }"
          class="btn btn-lg btn-green"
        >
          {{ t('exam.practise', { skill: l(firstOpenSkill.title) }) }}
        </RouterLink>
        <RouterLink to="/learn" class="btn btn-lg btn-yellow">{{ t('results.backToMap') }}</RouterLink>
      </div>
    </section>

    <!-- Questions -->
    <template v-else-if="(phase === 'question' || phase === 'finishing') && exam && question">
      <PlayTop :quit-label="t('exam.leave')" :value="answeredCount" :max="total" :label="t('exam.header', { n: idx + 1, total })" @quit="router.push({ name: 'learn' })">
        <TimerPill :ms="timeLeft" />
      </PlayTop>
      <div class="exam-row">
        <h2 class="exam-header" data-testid="exam-header">
          <span class="exam-badge">{{ t('exam.badge') }}</span>
          {{ t('exam.headerShort', { n: idx + 1, total }) }}
        </h2>
        <OutcomeDots :outcomes="outcomes" :current="idx" :label="t('exam.dotsLabel', { done: answeredCount, total })" />
      </div>
      <p class="world-line muted">{{ worldName }}<template v-if="skillOf"> · {{ l(skillOf.title) }}</template></p>

      <QuestionCard
        :key="`q-${idx}`"
        ref="cardEl"
        :question="question"
        :feedback="feedback"
        :submitting="submitting"
        :negatives="negatives"
        :skill-key="questionSkillKey"
        :active="phase === 'question' && !quitOpen"
        input-id="exam-answer"
        @submit="submit"
        @next="next"
      />

      <ErrorAlert :error="actionError" class="mt" />

      <!-- Right / wrong only: no correct answer, explanation, "Why?" or XP until the end -->
      <TimedFeedback
        ref="feedbackEl"
        :feedback="feedback"
        :hint="missed === 1 && !isReview ? t('exam.wrongHint') : null"
        :finishing="phase === 'finishing'"
        :last="isLast"
        :finish-label="t('exam.finish')"
        data-testid="exam-feedback"
        @next="next"
      />

      <KeyboardHint :question="question" />

      <ConfirmDialog
        :open="quitOpen"
        :title="t('exam.leaveTitle')"
        :message="t('exam.leaveConfirm')"
        :confirm-label="t('exam.leave')"
        @confirm="confirmQuit"
        @cancel="cancelQuit"
      />
    </template>

    <!-- Results -->
    <section
      v-else-if="phase === 'results' && result"
      class="results card"
      :class="passed ? 'res-pass' : 'res-fail'"
      aria-labelledby="res-title"
      :data-result="passed ? 'pass' : 'fail'"
    >
      <ConfettiBurst v-if="passed" />
      <p class="kicker">{{ kicker }}</p>
      <template v-if="passed && isReview">
        <p class="trophy" aria-hidden="true">🏆</p>
        <h1 id="res-title" ref="resTitleEl" class="res-title" tabindex="-1">{{ t('exam.perfectScore', { total: result.total }) }}</h1>
        <p class="encourage">{{ t('exam.review.passText', { world: worldName }) }}</p>
      </template>
      <template v-else-if="passed">
        <p class="trophy" aria-hidden="true">🏆</p>
        <h1 id="res-title" ref="resTitleEl" class="res-title" tabindex="-1">{{ t('exam.unlockedTitle', { n: worldNumber }) }}</h1>
        <p class="res-score">{{ t('exam.perfectScore', { total: result.total }) }}</p>
        <p class="encourage">{{ t('exam.passText', { world: worldName }) }}</p>
        <div v-if="unlockedSkills.length" class="unlocked">
          <p class="unlocked-title">🔓 {{ t('exam.nowOpen') }}</p>
          <ul>
            <li v-for="s in unlockedSkills" :key="s.id">
              <RouterLink :to="{ name: 'practice', params: { skillId: s.id } }">{{ l(s.title) }}</RouterLink>
            </li>
          </ul>
        </div>
      </template>
      <template v-else>
        <h1 id="res-title" ref="resTitleEl" class="res-title" tabindex="-1">{{ failTitle }}</h1>
        <p class="res-score">{{ t('results.score', { correct: result.correct_count, total: result.total }) }}</p>
        <p v-if="result.expired" class="expired-note">⏱ {{ t('exam.expired') }}</p>
        <p class="encourage">{{ isReview ? t('exam.review.failText') : t('exam.failText', { total: result.total }) }}</p>
        <p v-if="retryAt" class="retry">
          <span aria-hidden="true">⏳</span> {{ t('exam.cooldownLead') }}
          <span class="countdown" aria-hidden="true" data-testid="retry-countdown">{{ formatCountdown(cooldownLeft) }}</span>
          <span class="sr-only">{{ spoken(cooldownLeft) }}</span>
          <span class="muted"> ({{ formatDateTime(retryAt, locale) }})</span>
        </p>
      </template>
      <p v-if="result.duration_ms != null" class="muted">{{ t('results.time', { time: formatDuration(result.duration_ms) }) }}</p>

      <NewBadgesBox :badges="result.new_badges ?? []" :open="badgesOpen" :fallback-focus="resTitleEl" @close="badgesOpen = false" />

      <ReviewSection v-if="!passed" :items="mistakes" :loading="reviewLoading" />

      <ErrorAlert :error="actionError" class="mt" />
      <div class="row">
        <template v-if="isReview">
          <button type="button" class="btn btn-lg btn-green" data-testid="exam-again" :disabled="starting" @click="start">
            {{ starting ? t('common.loading') : t('exam.review.again') }}
          </button>
          <RouterLink :to="{ name: 'learn', query: { world: worldKey } }" class="btn btn-lg btn-yellow">{{ t('results.backToMap') }}</RouterLink>
        </template>
        <template v-else-if="passed">
          <button type="button" class="btn btn-lg btn-green" data-testid="go-to-world" @click="goToWorld">
            {{ t('exam.goToWorld', { n: worldNumber + (nextWorld ? 1 : 0) }) }}
          </button>
        </template>
        <template v-else>
          <RouterLink
            v-if="firstOpenSkill"
            :to="{ name: 'practice', params: { skillId: firstOpenSkill.id } }"
            class="btn btn-lg btn-green"
          >
            {{ t('exam.practise', { skill: l(firstOpenSkill.title) }) }}
          </RouterLink>
          <RouterLink to="/learn" class="btn btn-lg btn-yellow">{{ t('results.backToMap') }}</RouterLink>
        </template>
      </div>
    </section>
  </div>
</template>

<style scoped src="@/styles/play.css"></style>
<style scoped src="@/styles/play-rules.css"></style>
<style scoped src="@/styles/play-timed.css"></style>
<style scoped>
.exam {
  max-width: 640px;
  margin: 0 auto;
}
.kicker {
  color: var(--c-primary-dark);
}
.countdown.big {
  display: block;
  font-size: clamp(2.2rem, 10vw, 3rem);
  margin-top: 0.25rem;
}
.exam-badge {
  background: var(--c-yellow);
  color: var(--c-on-yellow);
}
.results {
  padding: 2rem 1.25rem;
}
.res-pass {
  border: 3px solid var(--c-green);
}
.trophy {
  font-size: 4rem;
  margin: 0.25rem 0 0;
  animation: pop 0.6s 0.2s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
.res-title {
  font-size: clamp(1.9rem, 8vw, 2.6rem);
}
.retry {
  font-weight: 700;
}
.unlocked {
  background: var(--c-green-soft);
  border-radius: 16px;
  padding: 0.9rem;
  margin: 0 0 1rem;
}
.unlocked-title {
  font-weight: 900;
  margin: 0;
  color: var(--c-green-ink);
}
.unlocked ul {
  list-style: none;
  padding: 0;
  margin: 0.4rem 0 0;
}
</style>
