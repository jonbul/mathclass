<script setup lang="ts">
import { announceCosmetics } from '@/utils/cosmetics'
import { prefersReducedMotion } from '@/utils/motion'
import { isUnknownOutcome, isValidationError, mismatchOf, recoverAnswer, safely } from '@/utils/answerFlow'
import { announce, feedbackAnnouncement, resultsAnnouncement } from '@/composables/useAnnouncer'
import { useLeaveGuard } from '@/composables/useLeaveGuard'
import { useNextQuestion } from '@/composables/useNextQuestion'
import { useReview } from '@/composables/useReview'
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { api, ApiError } from '@/api/client'
import type { AnswerResult, FinishResult, MistakeTopic, MistakesQuestion, PracticeSession, ReviewQuestion, Skill } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import { useL10n } from '@/composables/useL10n'
import { negativesPossible } from '@/utils/answer'
import { errorKey } from '@/utils/errors'
import { durationParts, formatDuration } from '@/utils/format'
import { nextSkillAfter, nextTopicSkill, showUnlockHint } from '@/utils/worlds'
import { xpPerCorrect } from '@/utils/level'
import { needsLeaveConfirm } from '@/utils/leave'
import StarRow from '@/components/StarRow.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import ConfettiBurst from '@/components/ConfettiBurst.vue'
import MathText from '@/components/MathText.vue'
import { choiceLabel } from '@/utils/choiceLabels'
import QuestionCard from '@/components/QuestionCard.vue'
import AnswerView from '@/components/AnswerView.vue'
import WorldCelebration from '@/components/WorldCelebration.vue'
import GoalCelebrationCard from '@/components/GoalCelebration.vue'
import ShieldCount from '@/components/ShieldCount.vue'
import { celebrationFor, celebrationText, shieldCount, type GoalCelebration } from '@/utils/weeklyGoal'
import { interactiveKind, speakInteractiveAnswer } from '@/utils/interactive'
import KeyboardHint from '@/components/play/KeyboardHint.vue'
import LessonButton from '@/components/play/LessonButton.vue'
import NewBadgesBox from '@/components/play/NewBadgesBox.vue'
import PlayTop from '@/components/play/PlayTop.vue'
import ReviewSection from '@/components/play/ReviewSection.vue'
import WhyBox from '@/components/play/WhyBox.vue'
import { useBadgesStore } from '@/stores/badges'
import { useOfflineStore } from '@/stores/offline'
import { isOffline } from '@/offline/connectivity'
import { shouldAutoOpenLesson, useLessonsStore } from '@/stores/lessons'
import { answeredQuestion, mistakesOf, wrongStreak, STUCK_AFTER } from '@/utils/review'
import LessonDialog from '@/components/LessonDialog.vue'
import { FIXED_TARGET, MISTAKES_XP, progressDots, remainingToFix, topicKey } from '@/utils/mistakes'

/**
 * Practice session of one skill — or, with `mode: 'mistakes'` (route `/mistakes/play`, cycle 16), a
 * "Fix my mistakes" session: questions over several skills/topics, topic progress after each
 * answer, 2 XP per correct answer, and a results screen with the topics fixed instead of stars.
 */
const props = withDefaults(defineProps<{ skillId?: number; mode?: 'practice' | 'mistakes' }>(), {
  skillId: 0,
  mode: 'practice',
})
const isMistakes = computed(() => props.mode === 'mistakes')

const { t } = useI18n()
const { l, locale } = useL10n()
const tt = (k: string, p?: Record<string, unknown>) => t(k, p ?? {})
const router = useRouter()
const auth = useAuthStore()
const curriculum = useCurriculumStore()
const badgesStore = useBadgesStore()
const lessons = useLessonsStore()
const offline = useOfflineStore()

type Phase = 'loading' | 'error' | 'question' | 'finishing' | 'results'
const phase = ref<Phase>('loading')
const loadError = ref<unknown>(null)
const session = ref<PracticeSession | null>(null)
const idx = ref(0)
const feedback = ref<AnswerResult | null>(null)
const submitting = ref(false)
const actionError = ref<unknown>(null)
const outcomes = ref<boolean[]>([])
const praiseKey = ref('p0')
const shaking = ref(false)
let shakeTimer: ReturnType<typeof setTimeout> | undefined
function doShake() {
  shaking.value = false
  clearTimeout(shakeTimer)
  requestAnimationFrame(() => {
    shaking.value = true
    shakeTimer = setTimeout(() => (shaking.value = false), 500)
  })
}
const result = ref<FinishResult | null>(null)
/** Cycle 36: "Weekly goal reached!" on these results (once per week). */
const goalCele = ref<GoalCelebration | null>(null)
const shields = computed(() => shieldCount(auth.user))
function closeGoalCele() {
  goalCele.value = null
  resTitleEl.value?.focus({ preventScroll: true })
}
const unlockedSkills = ref<Skill[]>([])
const xpShown = ref(0)
const badgesOpen = ref(false)
const newBadges = computed(() => result.value?.new_badges ?? [])
/** Stars the skill had when this session started (3 → replay gives reduced XP, see docs/API.md). */
const starsBefore = ref(0)
/** Best time on this skill when the session started (ms; null = none yet). */
const bestBefore = ref<number | null>(null)
/** The skill's world key, kept from the start (the curriculum is reloaded after finishing). */
const worldAtStart = ref<string | null>(null)
/** World of the reward icons and celebration on the results screen (cycle 21). */
const rewardWorld = computed(() => skillInfo.value?.world.key ?? worldAtStart.value)
/** The skill after this one, as known when the session started (for the 2-star hint). */
const nextAtStart = ref<Skill | null | undefined>(undefined)
const resTitleEl = ref<HTMLElement | null>(null)
/** The lesson overlay (practice + results); the session stays mounted underneath. */
const lessonOpen = ref(false)
const lessonBtn = ref<InstanceType<typeof LessonButton> | null>(null)
/** What was answered in this session (fallback for the review when GET /review fails). */
const answers = ref<ReviewQuestion[]>([])
const { review, reviewLoading, loadReview } = useReview(api.review, () => session.value?.questions)
const mistakes = computed(() => mistakesOf(review.value ?? answers.value))
/** After 3 wrong answers in a row, gently suggest the lesson. */
const showStuck = computed(() => !!feedback.value && !feedback.value.correct && wrongStreak(outcomes.value) >= STUCK_AFTER)

const cardEl = ref<InstanceType<typeof QuestionCard> | null>(null)
const nextBtn = ref<HTMLButtonElement | null>(null)
const answerXp = computed(() => (isMistakes.value ? MISTAKES_XP : xpPerCorrect(starsBefore.value)))

const question = computed(() => session.value?.questions[idx.value] ?? null)
/** The skill of the current question (mistakes sessions mix skills; practice has one). */
const activeSkillId = computed(() =>
  isMistakes.value ? ((question.value as MistakesQuestion | null)?.skill_id ?? session.value?.skill_id ?? 0) : props.skillId,
)
const skillInfo = computed(() => curriculum.findSkill(activeSkillId.value))

// ---- mistakes mode: the topics of this session and their "fixed" progress
type TopicState = { topic: MistakeTopic; progress: number; target: number; fixed: boolean }
const topicStates = ref<Record<string, TopicState>>({})
/** The answer that just fixed a topic (for the celebration in the feedback). */
const justFixed = ref(false)
const currentTopic = computed<TopicState | null>(() => {
  const q = question.value as MistakesQuestion | null
  if (!isMistakes.value || !q?.topic) return null
  return topicStates.value[topicKey(q.topic)] ?? null
})
const topicsFixed = computed(() => result.value?.topics_fixed ?? [])
const total = computed(() => session.value?.total ?? session.value?.questions.length ?? 0)
const isLast = computed(() => idx.value >= (session.value?.questions.length ?? 0) - 1)
const answeredCount = computed(() => outcomes.value.length)
const correctSoFar = computed(() => outcomes.value.filter(Boolean).length)
/** match / order / number_line (cycle 21): the feedback shows the right arrangement. */
const iKind = computed(() => interactiveKind(question.value))
const negatives = computed(() =>
  negativesPossible(skillInfo.value?.world.key, question.value?.expression ?? '', skillInfo.value?.skill.key),
)

async function start() {
  phase.value = 'loading'
  loadError.value = null
  actionError.value = null
  session.value = null
  idx.value = 0
  outcomes.value = []
  result.value = null
  unlockedSkills.value = []
  badgesOpen.value = false
  lessonOpen.value = false
  answers.value = []
  review.value = null
  topicStates.value = {}
  resetQuestion()
  try {
    await curriculum.load().catch(() => null)
    if (isMistakes.value) {
      const m = await api.startMistakes()
      const states: Record<string, TopicState> = {}
      for (const tp of m.topics ?? []) {
        states[topicKey(tp)] = {
          topic: tp,
          progress: tp.fixed_progress ?? 0,
          target: tp.fixed_target || FIXED_TARGET,
          fixed: false,
        }
      }
      topicStates.value = states
      starsBefore.value = 0
      bestBefore.value = null
      nextAtStart.value = undefined
      m.questions.sort((a, b) => a.index - b.index)
      session.value = { session_id: m.session_id, skill_id: m.skill_id, total: m.total, questions: m.questions, kind: 'mistakes' }
      phase.value = 'question'
      focusQuestion()
      return
    }
    // cycle 41: no connection and this skill is in the offline pack → the offline session
    if (await goOffline()) return
    // First time on this skill: show the lesson before the first question.
    if (shouldAutoOpenLesson(curriculum.findSkill(props.skillId)?.skill, lessons.wasSeen(props.skillId))) {
      router.replace({ name: 'lesson', params: { skillId: props.skillId }, query: { auto: '1' } })
      return
    }
    const s = await api.startSession(props.skillId)
    const found = curriculum.findSkill(props.skillId)?.skill
    worldAtStart.value = curriculum.findSkill(props.skillId)?.world.key ?? null
    starsBefore.value = found?.stars ?? 0
    bestBefore.value = found?.best_time_ms ?? null
    nextAtStart.value = curriculum.data ? nextSkillAfter(curriculum.data.worlds, props.skillId) : undefined
    s.questions.sort((a, b) => a.index - b.index)
    session.value = s
    phase.value = 'question'
    focusQuestion()
  } catch (e) {
    if (!isMistakes.value && isUnknownOutcome(e) && (await goOffline(true))) return
    loadError.value = e
    phase.value = 'error'
  }
}

/** Cycle 41: play this skill from the offline pack instead (no connection). True when redirected. */
async function goOffline(failed = false): Promise<boolean> {
  if (isMistakes.value || (!failed && !isOffline.value)) return false
  await offline.ready()
  if (!offline.hasSkill(props.skillId)) return false
  router.replace({ name: 'offline-practice', params: { skillId: props.skillId } })
  return true
}
/** The start failed for lack of a connection (the skill is not in the offline pack). */
const offlineMiss = computed(() => !isMistakes.value && isUnknownOutcome(loadError.value))

function resetQuestion() {
  justFixed.value = false
  feedback.value = null
  actionError.value = null
}

function focusQuestion() {
  nextTick(() => cardEl.value?.focus())
}

const announceQuestion = useNextQuestion()

async function submit(answer: string) {
  const q = question.value
  if (!q || !session.value || feedback.value || submitting.value) return
  const value = answer.trim()
  const sid = session.value.session_id
  submitting.value = true
  actionError.value = null
  try {
    let r: AnswerResult
    try {
      r = await api.answer(sid, { question_id: q.id, answer: value, question_index: q.index })
    } catch (e) {
      // The answer is for another question than the server's current one: show that one.
      const mm = mismatchOf(e)
      if (mm) {
        await resync(mm.current)
        return
      }
      // The reply of an earlier try may have been lost: the server then already holds the answer
      // and refuses a second one as a generic 400 ("already answered"). Rebuild the result from
      // the review instead of leaving the player stuck on an answered question.
      const recovered =
        isUnknownOutcome(e) || isValidationError(e) ? await recoverAnswer(() => api.review(sid), q.id) : null
      if (!recovered) throw e
      r = recovered
    }
    // the screen moved on while waiting (e.g. a resync): this answer no longer belongs here
    if (question.value?.id !== q.id || feedback.value) return
    // 1. state first: the feedback and Next button must show whatever happens next
    feedback.value = r
    outcomes.value = [...outcomes.value, r.correct]
    answers.value = [...answers.value, answeredQuestion(q, value, r, { explanation: r.explanation, diagnosis: r.diagnosis ?? null })]
    // 2. the extras: a failure here is logged, never shown as an error nor left half-done
    safely(() => {
      if (isMistakes.value && r.topic) {
        const key = topicKey(r.topic)
        const prev = topicStates.value[key]
        if (prev) {
          topicStates.value = {
            ...topicStates.value,
            [key]: {
              ...prev,
              progress: r.topic.fixed_progress ?? prev.progress,
              target: r.topic.fixed_target || prev.target,
              fixed: !!r.topic.fixed,
            },
          }
        }
        justFixed.value = !!r.topic.just_fixed
      }
    }, 'topic update')
    safely(() => {
      if (r.correct) praiseKey.value = `p${Math.floor(Math.random() * 5)}`
      else doShake()
    }, 'feedback effect')
    safely(
      () =>
        announce(
          feedbackAnnouncement(
            tt,
            locale.value,
            r,
            r.correct
              ? { praise: t(`practice.praise.${praiseKey.value}`), xp: answerXp.value }
              : {
                  spokenAnswer:
                    interactiveKind(q) && r.correct_answer
                      ? speakInteractiveAnswer(q, r.correct_answer, locale.value, tt)
                      : (choiceLabel(q, r.correct_answer, locale.value, (k) => t(k)) ?? undefined),
                },
          ),
        ),
      'announcement',
    )
    await nextTick()
    nextBtn.value?.focus()
  } catch (e) {
    actionError.value = e
  } finally {
    submitting.value = false
  }
}

/**
 * The server says our question is not its current one (409 question_mismatch): reload what was
 * answered and show question `current` (null = all answered: finish) instead of an error.
 */
async function resync(current: number | null) {
  const s = session.value
  if (!s) return
  let rev: ReviewQuestion[] = []
  try {
    rev = (await api.review(s.session_id)).questions
  } catch {
    /* the outcomes of the skipped questions stay unknown (counted as right) */
  }
  const pos = current == null ? s.questions.length : s.questions.findIndex((x) => x.index === current)
  if (pos < 0) return
  const before = s.questions.slice(0, pos)
  outcomes.value = before.map((x) => rev.find((r) => r.id === x.id)?.correct ?? true)
  answers.value = rev.filter((r) => r.your_answer != null && before.some((x) => x.id === r.id))
  if (current == null) {
    idx.value = Math.max(0, s.questions.length - 1)
    resetQuestion()
    await finish()
    return
  }
  idx.value = pos
  resetQuestion()
  focusQuestion()
}

function next() {
  if (!feedback.value) return
  if (isLast.value) {
    finish()
    return
  }
  idx.value++
  resetQuestion()
  focusQuestion()
  announceQuestion(question.value, idx.value + 1, total.value)
}

async function finish() {
  if (!session.value || phase.value === 'finishing') return
  phase.value = 'finishing'
  actionError.value = null
  try {
    const r = await api.finish(session.value.session_id)
    result.value = r
    auth.patchProgress({ xp: r.total_xp, level: r.level, streak_days: r.streak_days })
    auth.patchWeekly(r)
    // cycle 40: a part unlocked by this (or an earlier) finish → one "New look unlocked!" toast
    announceCosmetics(r.new_cosmetics)
    goalCele.value = celebrationFor(auth.user?.id, r)
    phase.value = 'results'
    // cycle 41: the next skills may have changed: refresh the offline pack in the background
    void offline.refreshPack({ afterSession: true })
    loadReview(session.value.session_id)
    animateXp(r.xp_gained)
    // The results title gets focus (read by itself); the live region adds score, stars and XP.
    const said = isMistakes.value
      ? resultsAnnouncement(tt, { xp: r.xp_gained })
      : resultsAnnouncement(tt, { correct: r.correct_count, total: r.total, stars: r.stars, xp: r.xp_gained })
    announce(goalCele.value ? `${said} ${celebrationText(tt, goalCele.value)}` : said)
    if (!r.new_badges?.length) nextTick(() => resTitleEl.value?.focus({ preventScroll: true }))
    if (r.new_badges?.length) {
      badgesStore.award(r.new_badges)
      badgesOpen.value = true
    }
    if (r.unlocked_skill_ids?.length || !isMistakes.value) {
      // Practice: refresh now (stars, unlocks, lesson_seen) so "Next: <skill>" (cycle 32) sees
      // the state after this session; the map then reuses it. A failed reload keeps the old data.
      await curriculum.load(true)
      unlockedSkills.value = (r.unlocked_skill_ids ?? [])
        .map((id) => curriculum.findSkill(id)?.skill)
        .filter((s): s is Skill => !!s)
    } else {
      curriculum.invalidate()
    }
  } catch (e) {
    actionError.value = e
    phase.value = 'question'
  }
}

function openLesson() {
  lessonOpen.value = true
}
function closeLesson() {
  lessonOpen.value = false
}

let raf = 0
function animateXp(target: number) {
  cancelAnimationFrame(raf)
  const reduce = prefersReducedMotion()
  if (reduce || target <= 0) {
    xpShown.value = target
    return
  }
  const startT = performance.now()
  const dur = 900
  const step = (now: number) => {
    const p = Math.min(1, (now - startT) / dur)
    xpShown.value = Math.round(target * (1 - Math.pow(1 - p, 3)))
    if (p < 1) raf = requestAnimationFrame(step)
  }
  raf = requestAnimationFrame(step)
}

const homeRoute = computed(() => ({ name: isMistakes.value ? 'mistakes' : 'learn' }))
const { quitOpen, confirmQuit, cancelQuit } = useLeaveGuard({
  ask: (to) =>
    needsLeaveConfirm({
      phase: phase.value,
      answered: answeredCount.value,
      hasFeedback: !!feedback.value,
      loggedIn: auth.isLoggedIn,
      toName: to.name,
    }),
  home: () => homeRoute.value,
  sameScreen: true,
})

const resultTitle = computed(() => {
  const s = result.value?.stars ?? 0
  return s >= 3 ? t('results.perfect') : s === 2 ? t('results.great') : s === 1 ? t('results.good') : t('results.tryAgain')
})

/**
 * "Next: <skill>" (cycle 32): the next skill in curriculum order when it is unlocked after this
 * session (refreshed curriculum or this finish's `unlocked_skill_ids`). Practice sessions only.
 */
const nextTopic = computed<Skill | null>(() => {
  const r = result.value
  if (isMistakes.value || !r || r.kind === 'mistakes') return null
  const ids = r.unlocked_skill_ids ?? []
  if (curriculum.data) return nextTopicSkill(curriculum.data.worlds, props.skillId, ids)
  const n = nextAtStart.value
  return n && (n.unlocked || ids.includes(n.id)) ? n : null
})

// hidden once the next skill turns out to be open after all (cycle 32: then "Next" shows instead)
const unlockHint = computed(
  () => !!result.value && !nextTopic.value && showUnlockHint(result.value.stars, nextAtStart.value),
)
const duration = computed(() => (typeof result.value?.duration_ms === 'number' ? result.value.duration_ms : null))
const newRecord = computed(() => !!result.value?.new_record && duration.value !== null)
/** Best time after this session: the new record, or the previous best. */
const bestAfter = computed(() => (newRecord.value ? duration.value : bestBefore.value))
function spokenTime(ms: number) {
  return t('time.spoken', durationParts(ms))
}

const isLocked = computed(() => loadError.value instanceof ApiError && loadError.value.code === 'forbidden')
/** Mistakes mode: nothing left to fix (409 `no_mistakes`) is good news, not an error. */
const nothingToFix = computed(() => loadError.value instanceof ApiError && loadError.value.code === 'no_mistakes')

onMounted(start)
// Reused instance on another skill (e.g. after confirming /practice/2 → /practice/1): start over.
watch(
  () => props.skillId,
  (n, o) => {
    if (n !== o) start()
  },
)
onBeforeUnmount(() => {
  cancelAnimationFrame(raf)
  clearTimeout(shakeTimer)
})
</script>

<template>
  <div class="practice">
    <!-- Loading -->
    <div v-if="phase === 'loading'" class="loading"><span class="spinner" />{{ t('practice.loading') }}</div>

    <!-- Could not start -->
    <div v-else-if="phase === 'error' && nothingToFix" class="card center" data-testid="mistakes-none">
      <p class="big-emoji" aria-hidden="true">🎉</p>
      <p role="status" class="err-text">{{ t('mistakes.noMistakesText') }}</p>
      <div class="row">
        <RouterLink to="/learn" class="btn btn-yellow">{{ t('results.backToMap') }}</RouterLink>
      </div>
    </div>
    <div v-else-if="phase === 'error'" class="card center">
      <p class="big-emoji" aria-hidden="true">{{ isLocked ? '🔒' : '😕' }}</p>
      <p role="alert" class="err-text">{{ isLocked ? t('errors.skillLocked') : offlineMiss ? t('offline.notInPack') : t(errorKey(loadError)) }}</p>
      <div class="row">
        <RouterLink v-if="isMistakes" :to="{ name: 'mistakes' }" class="btn btn-ghost">{{ t('mistakes.backToList') }}</RouterLink>
        <RouterLink v-else to="/learn" class="btn btn-ghost">{{ t('results.backToMap') }}</RouterLink>
        <button v-if="!isLocked" type="button" class="btn" @click="start">{{ t('common.retry') }}</button>
      </div>
    </div>

    <!-- Questions -->
    <template v-else-if="(phase === 'question' || phase === 'finishing') && session && question">
      <PlayTop
        :quit-label="t('practice.quit')"
        :value="answeredCount"
        :max="total"
        :label="t('practice.progress', { n: idx + 1, total })"
        @quit="router.push(homeRoute)"
      >
        <span class="pill score-pill">✓ {{ correctSoFar }}</span>
      </PlayTop>
      <div v-if="isMistakes && currentTopic" class="topic-row" data-testid="mistakes-topic-row">
        <p class="topic-kicker"><span aria-hidden="true">🐞</span> {{ t('mistakes.playKicker') }}</p>
        <p class="topic-name">
          <span>{{ t('mistakes.topicLine', { label: l(currentTopic.topic.label) }) }}</span>
          <span
            class="topic-dots"
            :class="{ fixed: currentTopic.fixed }"
            role="img"
            :aria-label="t('mistakes.progressLabel', { n: currentTopic.progress, total: currentTopic.target })"
            data-testid="mistakes-topic-dots"
          >{{ currentTopic.fixed ? '✓' : progressDots(currentTopic.progress, currentTopic.target).map((d) => (d ? '●' : '○')).join('') }}</span>
        </p>
      </div>
      <div class="skill-row">
        <p class="skill-name">
          {{ skillInfo ? l(skillInfo.skill.title) : currentTopic ? l(currentTopic.topic.skill_title) : '' }}
          <span class="muted">· {{ t('practice.progress', { n: idx + 1, total }) }}</span>
          <span v-if="bestBefore !== null" class="muted best-time">
            · <span aria-hidden="true">⏱ {{ t('practice.bestTime', { time: formatDuration(bestBefore) }) }}</span
            ><span class="sr-only">{{ t('practice.bestTime', { time: spokenTime(bestBefore) }) }}</span>
          </span>
        </p>
        <LessonButton ref="lessonBtn" @click="openLesson" />
      </div>

      <div class="shake-wrap" :class="{ shake: shaking }">
        <QuestionCard
          :key="`q-${idx}`"
          ref="cardEl"
          practice
          :question="question"
          :feedback="feedback"
          :submitting="submitting"
          :negatives="negatives"
          :skill-key="skillInfo?.skill.key"
          :active="phase === 'question' && !quitOpen && !lessonOpen"
          input-id="answer"
          @submit="submit"
          @empty="doShake"
          @next="next"
        />
      </div>

      <ErrorAlert :error="actionError" class="mt" />

      <!-- Feedback -->
      <div class="feedback-slot">
        <Transition name="fb">
          <div
            v-if="feedback"
            class="feedback"
            :class="[feedback.correct ? 'fb-ok' : 'fb-bad', { 'fb-wide': !feedback.correct && (!!feedback.diagnosis || showStuck) }]"
          >
            <div class="fb-text">
              <p class="fb-title">
                <span class="fb-icon" aria-hidden="true">{{ feedback.correct ? '✓' : '✗' }}</span>
                {{ feedback.correct ? t(`practice.praise.${praiseKey}`) : t('practice.incorrect') }}
                <span v-if="feedback.correct" class="xp-float" aria-hidden="true">{{ t('results.xpGained', { xp: answerXp }) }}</span>
              </p>
              <div v-if="justFixed" class="fixed-cheer" data-testid="mistakes-just-fixed">
                <ConfettiBurst />
                <span aria-hidden="true">🐞✨</span> {{ t('mistakes.justFixed') }}
              </div>
              <p
                v-else-if="feedback.correct && currentTopic && !currentTopic.fixed && remainingToFix(currentTopic.progress, currentTopic.target) === 1"
                class="fb-detail"
                data-testid="mistakes-one-more"
              >
                {{ t('mistakes.oneMore') }}
              </p>
              <div v-if="!feedback.correct && iKind" class="fb-detail" data-testid="fb-arrangement">
                <p class="fb-arr-title">{{ t('interactive.correctArrangement') }}</p>
                <AnswerView :answer="feedback.correct_answer ?? ''" :question="question" :locale="locale" tone="right" />
              </div>
              <p v-else-if="!feedback.correct" class="fb-detail">
                <i18n-t keypath="practice.correctAnswer" tag="span" scope="global">
                  <template #answer><AnswerView :answer="feedback.correct_answer ?? ''" :question="question" :locale="locale" /></template>
                </i18n-t>
              </p>
              <WhyBox v-if="!feedback.correct && feedback.diagnosis && l(feedback.diagnosis.message)" :message="feedback.diagnosis.message" />
              <p v-if="feedback.explanation" class="fb-detail"><MathText :text="l(feedback.explanation)" :locale="locale" /></p>
              <div v-if="showStuck" class="stuck">
                <p class="stuck-text"><span aria-hidden="true">🤗</span> {{ t('practice.stuck') }}</p>
                <button type="button" class="btn btn-ghost stuck-btn" aria-haspopup="dialog" @click="openLesson">
                  <span aria-hidden="true">📖</span> {{ t('practice.stuckButton') }}
                </button>
              </div>
            </div>
            <button
              ref="nextBtn"
              type="button"
              class="btn btn-lg"
              :class="feedback.correct ? 'btn-green' : 'btn-red'"
              :disabled="phase === 'finishing'"
              @click="next"
            >
              {{ phase === 'finishing' ? t('common.loading') : isLast ? t('practice.seeResults') : t('practice.next') }}
            </button>
          </div>
        </Transition>
      </div>

      <KeyboardHint :question="question" />

      <ConfirmDialog
        :open="quitOpen"
        :title="t('practice.quitTitle')"
        :message="t('practice.quitConfirm')"
        :confirm-label="t('practice.quit')"
        danger
        @confirm="confirmQuit"
        @cancel="cancelQuit"
      />
    </template>

    <!-- Results of a mistakes session: the topics fixed, XP, streak (no stars, no times) -->
    <section v-else-if="phase === 'results' && result && isMistakes" class="results card" aria-labelledby="res-title" data-testid="mistakes-results">
      <ConfettiBurst v-if="topicsFixed.length || result.level_up" />
      <p class="res-kicker">{{ t('mistakes.playKicker') }}</p>
      <h1 id="res-title" ref="resTitleEl" class="res-title" tabindex="-1">
        {{ topicsFixed.length ? t('mistakes.resultsFixed', { n: topicsFixed.length }, topicsFixed.length) : t('mistakes.resultsNone') }}
      </h1>
      <p class="res-score">{{ t('results.score', { correct: result.correct_count, total: result.total }) }}</p>

      <div v-if="topicsFixed.length" class="fixed-list" data-testid="mistakes-fixed">
        <p class="unlocked-title"><span aria-hidden="true">🐞</span> {{ t('mistakes.fixedListTitle') }}</p>
        <ul>
          <li v-for="(f, fi) in topicsFixed" :key="topicKey(f) + fi" class="fixed-item">
            <span class="fixed-check" aria-hidden="true">✓</span>
            <span class="fixed-text">
              <strong>{{ l(f.label) }}</strong>
              <span class="sr-only">: </span>
              <span class="muted">{{ l(f.skill_title) }}</span>
            </span>
          </li>
        </ul>
      </div>
      <p v-else class="muted" data-testid="mistakes-none-fixed">{{ t('mistakes.resultsNoneText', { n: FIXED_TARGET }) }}</p>

      <div class="res-grid">
        <div class="res-tile xp">
          <span class="res-big" aria-hidden="true">{{ t('results.xpGained', { xp: xpShown }) }}</span>
          <span class="sr-only">{{ t('results.xpGained', { xp: result.xp_gained }) }}</span>
          <span class="res-small">{{ t('results.totalXp', { xp: result.total_xp }) }}</span>
        </div>
        <div class="res-tile lvl" :class="{ up: result.level_up }">
          <span v-if="result.level_up" class="res-badge">{{ t('results.levelUp') }}</span>
          <span class="res-big">{{ t('results.level', { n: result.level }) }}</span>
        </div>
        <div class="res-tile streak">
          <span class="res-big" aria-hidden="true">🔥 {{ result.streak_days }}</span>
          <span class="res-small">{{ t('results.streak', { days: t('common.days', result.streak_days) }) }}</span>
          <ShieldCount :n="shields" class="res-shields" />
        </div>
      </div>
      <!-- cycle 36: the weekly goal was reached by this session -->
      <GoalCelebrationCard v-if="goalCele" :celebration="goalCele" class="res-goal" @close="closeGoalCele" />

      <NewBadgesBox
        :title="t('newBadges.title', newBadges.length)"
        :badges="newBadges"
        :open="badgesOpen"
        :fallback-focus="resTitleEl"
        @close="badgesOpen = false"
      />

      <ReviewSection :items="mistakes" :loading="reviewLoading">
        <template #empty>
          <p class="review-empty"><span aria-hidden="true">🌟</span> {{ t('review.empty') }}</p>
        </template>
      </ReviewSection>

      <div class="row">
        <RouterLink :to="{ name: 'mistakes' }" class="btn btn-lg btn-green" data-testid="mistakes-back">{{ t('mistakes.backToList') }}</RouterLink>
        <RouterLink to="/learn" class="btn btn-lg btn-yellow">{{ t('results.backToMap') }}</RouterLink>
      </div>
    </section>

    <!-- Results -->
    <section v-else-if="phase === 'results' && result" class="results card" aria-labelledby="res-title">
      <ConfettiBurst v-if="result.level_up || result.stars >= 3 || newRecord" />
      <WorldCelebration v-if="result.stars >= 1" :world="rewardWorld" />
      <p class="res-kicker">{{ t('results.title') }}</p>
      <h1 id="res-title" ref="resTitleEl" class="res-title" tabindex="-1">{{ resultTitle }}</h1>
      <StarRow :stars="result.stars" :size="64" animate :delay="380" class="res-stars" :world="rewardWorld" />
      <p v-if="result.stars === 0" class="muted">{{ t('results.needOneStar') }}</p>
      <p v-if="unlockHint" class="unlock-hint">🔒 {{ t('results.needTwoStars') }}</p>
      <p class="res-score">{{ t('results.score', { correct: result.correct_count, total: result.total }) }}</p>

      <div class="res-grid">
        <div class="res-tile xp">
          <span class="res-big" aria-hidden="true">{{ t('results.xpGained', { xp: xpShown }) }}</span>
          <span class="sr-only">{{ t('results.xpGained', { xp: result.xp_gained }) }}</span>
          <span class="res-small">{{ t('results.totalXp', { xp: result.total_xp }) }}</span>
        </div>
        <div class="res-tile lvl" :class="{ up: result.level_up }">
          <span v-if="result.level_up" class="res-badge">{{ t('results.levelUp') }}</span>
          <span class="res-big">{{ t('results.level', { n: result.level }) }}</span>
        </div>
        <div v-if="duration !== null" class="res-tile time" :class="{ record: newRecord }">
          <span v-if="newRecord" class="res-badge">{{ t('results.newRecord') }}</span>
          <span class="res-big" aria-hidden="true">⏱ {{ formatDuration(duration) }}</span>
          <span class="sr-only">{{ t('results.time', { time: spokenTime(duration) }) }}</span>
          <span v-if="newRecord" class="res-small">{{ t('results.newRecordHint') }}</span>
          <span v-else-if="bestAfter !== null" class="res-small">
            <span aria-hidden="true">{{ t('results.bestTime', { time: formatDuration(bestAfter) }) }}</span>
            <span class="sr-only">{{ t('results.bestTime', { time: spokenTime(bestAfter) }) }}</span>
          </span>
        </div>
        <div class="res-tile streak">
          <span class="res-big" aria-hidden="true">🔥 {{ result.streak_days }}</span>
          <span class="res-small">{{ t('results.streak', { days: t('common.days', result.streak_days) }) }}</span>
          <ShieldCount :n="shields" class="res-shields" />
        </div>
      </div>
      <!-- cycle 36: the weekly goal was reached by this session -->
      <GoalCelebrationCard v-if="goalCele" :celebration="goalCele" class="res-goal" @close="closeGoalCele" />

      <div v-if="result.unlocked_skill_ids?.length" class="unlocked">
        <p class="unlocked-title">🔓 {{ t('results.unlocked') }}</p>
        <ul v-if="unlockedSkills.length">
          <li v-for="s in unlockedSkills" :key="s.id">
            <RouterLink :to="{ name: 'practice', params: { skillId: s.id } }">{{ l(s.title) }}</RouterLink>
          </li>
        </ul>
      </div>

      <NewBadgesBox
        :title="t('newBadges.title', newBadges.length)"
        :badges="newBadges"
        :open="badgesOpen"
        :fallback-focus="resTitleEl"
        @close="badgesOpen = false"
      />

      <ReviewSection :items="mistakes" :loading="reviewLoading">
        <template #empty>
          <p class="review-empty"><span aria-hidden="true">🌟</span> {{ t('review.empty') }}</p>
        </template>
        <RouterLink :to="{ name: 'lesson', params: { skillId } }" class="btn btn-ghost review-lesson">
          <span aria-hidden="true">📖</span> {{ t('review.lesson') }}
        </RouterLink>
      </ReviewSection>

      <div class="row res-actions">
        <!-- cycle 32: the same route as tapping the skill on the map (lesson first if never seen) -->
        <RouterLink
          v-if="nextTopic"
          :to="{ name: 'practice', params: { skillId: nextTopic.id } }"
          class="btn btn-lg btn-green next-topic"
          data-testid="next-topic"
        >
          {{ t('results.nextTopic', { skill: l(nextTopic.title) }) }}
        </RouterLink>
        <button type="button" class="btn btn-lg btn-ghost" @click="start">{{ t('results.again') }}</button>
        <RouterLink to="/learn" class="btn btn-lg btn-yellow">{{ t('results.backToMap') }}</RouterLink>
      </div>
    </section>

    <LessonDialog
      v-if="session"
      :skill-id="activeSkillId"
      :open="lessonOpen"
      :fallback-focus="lessonBtn?.$el ?? resTitleEl"
      @close="closeLesson"
    />
  </div>
</template>

<style scoped src="@/styles/play.css"></style>
<style scoped src="@/styles/play-feedback.css"></style>
<style scoped>
.practice {
  max-width: 640px;
  margin: 0 auto;
}
.score-pill {
  background: var(--c-green-soft);
  color: var(--c-success);
  font-size: 1rem;
}
.skill-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  margin: 0.6rem 0 0.75rem;
}
.skill-name {
  margin: 0;
  min-width: 0;
  font-weight: 800;
  color: var(--c-ink-soft);
}
.stuck {
  margin-top: 0.75rem;
  padding: 0.6rem 0.75rem;
  border-radius: var(--radius-sm);
  background: var(--c-card);
  color: var(--c-ink);
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 0.75rem;
}
.stuck-text {
  margin: 0;
  flex: 1 1 12rem;
  font-weight: 700;
}
.stuck-btn {
  flex: none;
}
.shake-wrap.shake {
  animation: shake 0.45s ease both;
}

.feedback-slot {
  min-height: 1px;
}
.fb-wide .fb-text {
  flex-basis: 100%;
}
.fb-wide > .btn {
  margin-left: auto;
}
@media (max-width: 520px) {
  .fb-wide > .btn {
    width: 100%;
  }
}
.fb-title {
  flex-wrap: wrap;
  position: relative;
}
.fb-icon {
  animation: pop 0.4s ease both;
}
.fb-detail :deep(.m-frac) {
  font-size: 0.9em;
}
.xp-float {
  flex: none;
  white-space: nowrap;
  font-size: 0.95rem;
  color: var(--c-yellow-ink);
  background: var(--c-yellow-soft);
  border-radius: 999px;
  padding: 0 0.5rem;
  animation: xp-up 1.1s ease both;
}
@keyframes xp-up {
  0% {
    opacity: 0;
    transform: translateY(10px);
  }
  30% {
    opacity: 1;
    transform: translateY(0);
  }
  100% {
    opacity: 1;
  }
}

.topic-row {
  margin: 0.4rem 0 0;
  padding: 0.45rem 0.8rem;
  border-radius: var(--radius);
  background: var(--c-green-soft);
  border: 2px solid var(--c-green-line);
  color: var(--c-green-ink);
}
.topic-kicker {
  margin: 0;
  font-size: 0.75rem;
  font-weight: 900;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}
.topic-name {
  margin: 0.1rem 0 0;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.2rem 0.6rem;
  font-weight: 800;
  overflow-wrap: anywhere;
}
.topic-name > span:first-child {
  min-width: 0;
}
.topic-dots {
  font-size: 1.2rem;
  letter-spacing: 0.08em;
  line-height: 1;
}
.topic-dots.fixed {
  font-weight: 900;
}
.fixed-cheer {
  margin: 0.2rem 0 0.4rem;
  font-weight: 900;
  font-size: 1.15rem;
  animation: bounce-in 0.35s ease both;
}
.fixed-list {
  margin: 1rem auto 0;
  max-width: 28rem;
  padding: 0.8rem 1rem;
  border-radius: var(--radius);
  background: var(--c-green-soft);
  border: 2px solid var(--c-green-line);
  color: var(--c-green-ink);
  text-align: left;
}
.fixed-list ul {
  list-style: none;
  margin: 0.4rem 0 0;
  padding: 0;
  display: grid;
  gap: 0.4rem;
}
.fixed-item {
  display: flex;
  align-items: flex-start;
  gap: 0.5rem;
}
.fixed-check {
  flex: none;
  display: grid;
  place-items: center;
  width: 1.5rem;
  height: 1.5rem;
  border-radius: 50%;
  background: var(--c-green-strong, var(--c-green));
  color: #fff;
  font-weight: 900;
}
.fixed-text {
  display: flex;
  flex-direction: column;
  min-width: 0;
  overflow-wrap: anywhere;
}
.fixed-text .muted {
  font-size: 0.9rem;
}
.results {
  position: relative;
  isolation: isolate;
  text-align: center;
  padding: 2rem 1.25rem;
  animation: bounce-in 0.35s ease both;
}
.res-kicker {
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--c-primary-dark);
  margin: 0;
}
.res-title {
  font-size: clamp(2rem, 8vw, 2.8rem);
}
.best-time {
  white-space: nowrap;
}
.unlock-hint {
  display: inline-block;
  margin: 0 0 0.5rem;
  padding: 0.4rem 0.9rem;
  border-radius: 999px;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  font-weight: 800;
}
.res-stars {
  margin: 0.5rem 0 0.75rem;
}
.res-score {
  font-size: 1.25rem;
  font-weight: 800;
}
.res-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 0.75rem;
  margin: 1.25rem 0;
}
.res-tile {
  border-radius: 16px;
  padding: 1rem 0.75rem;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.2rem;
  position: relative;
}
.res-tile.xp {
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
}
.res-tile.lvl {
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
}
.res-tile.lvl.up {
  background: linear-gradient(135deg, var(--c-primary), var(--c-pink));
  color: #fff;
  animation: pop 0.6s 0.9s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
.res-tile.time {
  background: var(--c-teal-soft);
  color: var(--c-teal-ink);
}
.res-tile.time.record {
  background: linear-gradient(135deg, #0a7d73, #0b6b35);
  color: #fff;
  animation: pop 0.6s 0.9s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
.res-tile.streak {
  background: var(--c-orange-soft);
  color: var(--c-orange-ink);
}
.res-shields {
  align-self: center;
  margin-top: 0.2rem;
}
.res-goal {
  margin: 1rem 0 0;
}
.res-big {
  font-size: 1.6rem;
  font-weight: 900;
  font-family: var(--font-num);
}
.res-small {
  font-weight: 700;
  font-size: 0.92rem;
}
.res-badge {
  font-weight: 900;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  font-size: 0.8rem;
  background: var(--c-yellow);
  color: var(--c-on-yellow);
  padding: 0.1rem 0.6rem;
  border-radius: 999px;
}
.unlocked {
  background: var(--c-green-soft);
  border-radius: 16px;
  padding: 0.9rem;
  margin-bottom: 1rem;
  animation: bounce-in 0.4s 1.2s ease both;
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
.review-empty {
  text-align: center;
  font-weight: 800;
  background: var(--c-green-soft);
  color: var(--c-green-ink);
  border-radius: var(--radius-sm);
  padding: 0.75rem 1rem;
  margin: 0 0 0.75rem;
}
.review-lesson {
  display: flex;
  width: fit-content;
  margin: 0 auto;
}
.fb-arr-title {
  margin: 0;
}

/* results buttons (cycle 32): long skill names wrap inside the button; ≤380px they stack */
.res-actions .btn {
  max-width: 100%;
  text-align: center;
  overflow-wrap: anywhere;
}
@media (max-width: 380px) {
  .res-actions {
    flex-direction: column;
    align-items: stretch;
  }
  .res-actions .btn {
    width: 100%;
    padding-left: 1rem;
    padding-right: 1rem;
  }
}

/* ---- low-resolution screens (cycle 31): 320 / 360 / 375 px wide, up to 640 px tall ----
   text shrinks or wraps, nothing is cut, the buttons stay in reach */
</style>
