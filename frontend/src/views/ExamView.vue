<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { onBeforeRouteLeave, useRouter, type RouteLocationRaw } from 'vue-router'
import { api, ApiError } from '@/api/client'
import type {
  AnswerResult,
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
import {
  TYPED_KEY,
  editAnswer,
  inputHintKey,
  inputMode,
  isSubmittable,
  keyLabel,
  keypadLayout,
  negativesPossible,
  sanitizeWithCaret,
} from '@/utils/answer'
import { errorKey } from '@/utils/errors'
import { decimalSeparator, formatDateTime, formatDuration } from '@/utils/format'
import { URGENT_MS, countdownParts, forgetExam, formatCountdown, loadExam, msUntil, saveExam } from '@/utils/exam'
import { mistakesOf } from '@/utils/review'
import { isCoarsePointer } from '@/utils/device'
import ProgressBar from '@/components/ProgressBar.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import ConfettiBurst from '@/components/ConfettiBurst.vue'
import MathText from '@/components/MathText.vue'
import FigureView from '@/components/FigureView.vue'
import NewBadgesDialog from '@/components/NewBadgesDialog.vue'
import BadgeIcon from '@/components/BadgeIcon.vue'

/**
 * A world's skip exam (cycle 11, docs/API.md "World exams"): rules first, then 12 questions with
 * the practice keypad and figures but no lesson, "Why?", explanations or XP; a clear
 * "Exam — 3/12" header and the clock. Results: a celebration and "World N unlocked!" on 12/12,
 * otherwise the score, the review with diagnoses, when to retry and a nudge to practise.
 */
const props = defineProps<{ worldKey: string }>()

const { t } = useI18n()
const { l, locale } = useL10n()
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
const idx = ref(0)
const input = ref('')
const inputHint = ref('')
const feedback = ref<AnswerResult | null>(null)
const chosen = ref<string | null>(null)
const submitting = ref(false)
const starting = ref(false)
const actionError = ref<unknown>(null)
/** Outcome of each question by index (null = not answered yet). */
const outcomes = ref<(boolean | null)[]>([])
const result = ref<ExamFinishResult | null>(null)
const answers = ref<ReviewQuestion[]>([])
const review = ref<ReviewQuestion[] | null>(null)
const reviewLoading = ref(false)
const unlockedSkills = ref<Skill[]>([])
const badgesOpen = ref(false)
const quitOpen = ref(false)
const resTitleEl = ref<HTMLElement | null>(null)
const inputEl = ref<HTMLInputElement | null>(null)
const nextBtn = ref<HTMLButtonElement | null>(null)
const questionEl = ref<HTMLElement | null>(null)
const now = ref(Date.now())
let clock: ReturnType<typeof setInterval> | undefined

const coarse = isCoarsePointer()
const showKeypad = ref(coarse)
const decimalKey = computed(() => decimalSeparator(locale.value))

const worldIndex = computed(() => curriculum.data?.worlds.findIndex((w) => w.key === props.worldKey) ?? -1)
const world = computed(() => (worldIndex.value >= 0 ? curriculum.data!.worlds[worldIndex.value] : null))
const worldNumber = computed(() => worldIndex.value + 1)
const prevWorld = computed(() => (worldIndex.value > 0 ? curriculum.data!.worlds[worldIndex.value - 1] : null))
const worldName = computed(() => (world.value ? l(world.value.title) : ''))

const question = computed<ExamQuestion | null>(() => exam.value?.questions[idx.value] ?? null)
const total = computed(() => exam.value?.total ?? exam.value?.questions.length ?? status.value?.total ?? 12)
const answeredCount = computed(() => outcomes.value.filter((o) => o !== null).length)
const missed = computed(() => outcomes.value.filter((o) => o === false).length)
const isLast = computed(() => outcomes.value.every((o, i) => o !== null || i === idx.value))
const choices = computed(() => question.value?.choices ?? [])
const isChoice = computed(() => question.value?.kind === 'choice' && choices.value.length > 0)
const inputType = computed(() => question.value?.input ?? null)
const skillOf = computed(() => (question.value?.skill_id != null ? curriculum.findSkill(question.value.skill_id)?.skill ?? null : null))
const negatives = computed(() => negativesPossible(props.worldKey, question.value?.expression ?? '', skillOf.value?.key))
const keypadInfo = computed(() => keypadLayout({ input: inputType.value, decimal: decimalKey.value, negatives: negatives.value }))
const hintText = computed(() => {
  const example = `3${decimalKey.value}5`
  return t(inputHintKey(inputType.value, negatives.value), { decimal: example, example })
})
const answerInputMode = computed(() => (showKeypad.value ? 'none' : inputMode(inputType.value, negatives.value)))

const timeLeft = computed(() => msUntil(exam.value?.expires_at, now.value))
const urgent = computed(() => timeLeft.value <= URGENT_MS)
const cooldownLeft = computed(() => msUntil(retryAt.value, now.value))
const minutes = computed(() => status.value?.time_limit_minutes || 30)
const cooldownHours = computed(() => status.value?.cooldown_hours || 24)
/** Wrong and unanswered questions (unanswered count as wrong in an exam), in question order. */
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
    await curriculum.load().catch(() => null)
    const s = await api.examStatus(props.worldKey)
    status.value = s
    if (s.reason === 'in_progress' && s.active_exam) {
      await resume(s.active_exam.exam_id)
      return
    }
    if (s.reason === 'cooldown' && s.retry_at) {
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
    const e = await api.startExam(props.worldKey)
    e.questions.sort((a, b) => a.index - b.index)
    saveExam(e)
    begin(e, [])
  } catch (e) {
    if (e instanceof ApiError && e.code === 'exam_cooldown') {
      retryAt.value = e.field('retry_at')
      phase.value = retryAt.value ? 'cooldown' : 'intro'
      if (!retryAt.value) actionError.value = e
    } else if (e instanceof ApiError && e.code === 'exam_in_progress' && e.field('exam_id')) {
      const w = e.field('world_key')
      if (!w || w === props.worldKey) await resume(e.field('exam_id')!)
      else router.replace({ name: 'exam', params: { worldKey: w } })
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

function begin(e: ExamSession, done: (boolean | null)[]) {
  exam.value = e
  outcomes.value = e.questions.map((_, i) => done[i] ?? null)
  const first = outcomes.value.findIndex((o) => o === null)
  idx.value = first < 0 ? 0 : first
  resetQuestion()
  startClock()
  phase.value = 'question'
  if (first < 0) finish()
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
    questions: qs.map((q: ExamReviewQuestion, i) => ({
      id: q.id ?? String(i),
      index: q.index ?? i,
      skill_id: q.skill_id,
      kind: q.kind === 'choice' && q.choices?.length ? 'choice' : 'numeric',
      input: q.input ?? null,
      prompt: q.prompt ?? { en: '', es: '', eu: '', ca: '', gl: '' },
      expression: q.expression,
      choices: q.choices ?? null,
      figure: q.figure ?? null,
    })),
  }
  e.expires_at = r.expires_at || e.expires_at
  e.questions.sort((a, b) => a.index - b.index)
  const byId = new Map(qs.map((q) => [q.id, q]))
  answers.value = []
  const done = e.questions.map((q) => {
    const rq = byId.get(q.id)
    if (!rq || rq.your_answer == null || rq.correct == null) return null
    answers.value.push({ ...rq, explanation: null, diagnosis: null })
    return rq.correct
  })
  begin(e, done)
}

function resetQuestion() {
  input.value = ''
  inputHint.value = ''
  feedback.value = null
  chosen.value = null
  actionError.value = null
}

function focusQuestion() {
  nextTick(() => {
    if (isChoice.value) questionEl.value?.focus()
    else inputEl.value?.focus({ preventScroll: true })
  })
}

function startClock() {
  clearInterval(clock)
  now.value = Date.now()
  clock = setInterval(() => {
    now.value = Date.now()
    if (phase.value === 'question' && exam.value && timeLeft.value <= 0 && !submitting.value) finish()
    if (phase.value === 'cooldown' && retryAt.value && cooldownLeft.value <= 0) {
      retryAt.value = null
      load()
    }
  }, 1000)
}

// ---------------------------------------------------------------- answering
async function submit(answer: string) {
  const q = question.value
  if (!q || !exam.value || feedback.value || submitting.value) return
  const value = answer.trim()
  if (!isChoice.value && !isSubmittable(value)) {
    inputHint.value = t('practice.empty')
    inputEl.value?.focus()
    return
  }
  submitting.value = true
  actionError.value = null
  chosen.value = isChoice.value ? answer : null
  try {
    const r = await api.examAnswer(exam.value.exam_id, { question_id: q.id, answer: value })
    feedback.value = r
    outcomes.value = outcomes.value.map((o, i) => (i === idx.value ? r.correct : o))
    answers.value = [
      ...answers.value,
      {
        id: q.id,
        index: q.index,
        prompt: q.prompt,
        expression: q.expression,
        figure: q.figure ?? null,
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
    chosen.value = null
    if (e instanceof ApiError && e.code === 'exam_expired') finish()
    else actionError.value = e
  } finally {
    submitting.value = false
  }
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
  resetQuestion()
  focusQuestion()
}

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

async function loadReview(id: string) {
  reviewLoading.value = true
  try {
    const r = await api.examReview(id)
    if (r.questions.length) review.value = r.questions
  } catch {
    /* the answers given on this device are shown instead */
  } finally {
    reviewLoading.value = false
  }
}

// ---------------------------------------------------------------- input
function setCaret(el: HTMLInputElement, pos: number) {
  try {
    el.setSelectionRange(pos, pos)
  } catch {
    /* some input types refuse selection APIs */
  }
}
function onInput(e: Event) {
  const el = e.target as HTMLInputElement
  const { value, caret } = sanitizeWithCaret(el.value, el.selectionStart)
  if (value !== el.value) {
    el.value = value
    setCaret(el, caret)
  }
  input.value = value
  inputHint.value = ''
}
function keypad(k: string) {
  if (feedback.value || submitting.value) return
  inputHint.value = ''
  const el = inputEl.value
  const cur = el ? el.value : input.value
  const { value, caret } = editAnswer(cur, el?.selectionStart ?? null, el?.selectionEnd ?? null, k)
  input.value = value
  if (el) {
    el.value = value
    if (document.activeElement !== el) el.focus({ preventScroll: true })
    setCaret(el, caret)
  }
}
function onKey(e: KeyboardEvent) {
  if (phase.value !== 'question' || quitOpen.value || e.ctrlKey || e.metaKey || e.altKey) return
  const tag = (e.target as HTMLElement | null)?.tagName
  const interactive = tag === 'INPUT' || tag === 'BUTTON' || tag === 'A' || tag === 'TEXTAREA'
  if (e.key === 'Enter') {
    if (interactive) return
    e.preventDefault()
    if (feedback.value) next()
    else if (!isChoice.value) submit(input.value)
    return
  }
  if (feedback.value || tag === 'INPUT') return
  if (isChoice.value && /^[1-9]$/.test(e.key)) {
    const c = choices.value[Number(e.key) - 1]
    if (c !== undefined) {
      e.preventDefault()
      submit(c)
    }
  } else if (!isChoice.value && TYPED_KEY.test(e.key)) {
    e.preventDefault()
    keypad(e.key)
    inputEl.value?.focus()
  } else if (!isChoice.value && e.key === 'Backspace') {
    e.preventDefault()
    keypad('back')
  }
}
function choiceState(c: string): string {
  if (!feedback.value) return chosen.value === c ? 'pending' : ''
  if (c === chosen.value) return feedback.value.correct ? 'right' : 'wrong'
  return 'dim'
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
function goToWorld() {
  router.push({ name: 'learn', query: { world: props.worldKey } })
}

const isForbidden = computed(() => loadError.value instanceof ApiError && (loadError.value.code === 'forbidden' || loadError.value.code === 'not_found'))
const introReason = computed(() => status.value?.reason ?? null)

onMounted(() => {
  window.addEventListener('keydown', onKey)
  startClock()
  load()
})
watch(
  () => props.worldKey,
  (n, o) => {
    if (n !== o) load()
  },
)
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  clearInterval(clock)
})
</script>

<template>
  <div class="exam">
    <div v-if="phase === 'loading'" class="loading"><span class="spinner" />{{ t('exam.loading') }}</div>

    <div v-else-if="phase === 'error'" class="card center">
      <p class="big-emoji" aria-hidden="true">{{ isForbidden ? '🔒' : '😕' }}</p>
      <p role="alert" class="err-text">{{ isForbidden ? t('exam.notAvailableAny') : t(errorKey(loadError)) }}</p>
      <div class="row">
        <RouterLink to="/learn" class="btn btn-ghost">{{ t('results.backToMap') }}</RouterLink>
        <button v-if="!isForbidden" type="button" class="btn" @click="load">{{ t('common.retry') }}</button>
      </div>
    </div>

    <!-- Rules first -->
    <section v-else-if="phase === 'intro'" class="intro card" aria-labelledby="exam-title">
      <p class="kicker">{{ t('exam.kicker', { n: worldNumber }) }}</p>
      <h1 id="exam-title" class="intro-title">
        <span aria-hidden="true">🎓</span> {{ t('exam.introTitle', { world: worldName }) }}
      </h1>
      <template v-if="status?.available">
        <p class="intro-lead">{{ t('exam.introLead', { total }) }}</p>
        <h2 class="rules-title">{{ t('exam.rulesTitle') }}</h2>
        <ul class="rules">
          <li><span class="rule-icon" aria-hidden="true">🧩</span> {{ t('exam.ruleMix', { total }) }}</li>
          <li><span class="rule-icon" aria-hidden="true">🎯</span> {{ t('exam.rulePerfect', { total }) }}</li>
          <li><span class="rule-icon" aria-hidden="true">🙈</span> {{ t('exam.ruleNoHelp') }}</li>
          <li><span class="rule-icon" aria-hidden="true">⏱</span> {{ t('exam.ruleTime', { min: minutes }) }}</li>
          <li><span class="rule-icon" aria-hidden="true">🔁</span> {{ t('exam.ruleRetry', { h: cooldownHours }) }}</li>
          <li><span class="rule-icon" aria-hidden="true">⭐</span> {{ t('exam.ruleNoStars') }}</li>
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
                  : worldNumber > 2
                    ? t('exam.notAvailable', { n: worldNumber - 1 })
                    : t('exam.notAvailableAny')
          }}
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
      <div class="top">
        <button type="button" class="quit" :aria-label="t('exam.leave')" @click="router.push({ name: 'learn' })">
          <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true">
            <path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
          </svg>
        </button>
        <ProgressBar class="grow" :value="answeredCount" :max="total" :label="t('exam.header', { n: idx + 1, total })" />
        <span class="pill timer" :class="{ urgent }" role="timer" :aria-label="t('exam.timeLeft', { time: spoken(timeLeft) })">
          ⏱ {{ formatCountdown(timeLeft) }}
        </span>
      </div>
      <div class="exam-row">
        <h2 class="exam-header" data-testid="exam-header">
          <span class="exam-badge">{{ t('exam.badge') }}</span>
          {{ t('exam.headerShort', { n: idx + 1, total }) }}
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
      <p class="world-line muted">{{ worldName }}<template v-if="skillOf"> · {{ l(skillOf.title) }}</template></p>

      <section :key="`q-${idx}`" class="qcard card" :class="{ ok: feedback?.correct, bad: feedback && !feedback.correct }">
        <h1 ref="questionEl" class="prompt" tabindex="-1"><MathText :text="l(question.prompt)" /></h1>
        <FigureView v-if="question.figure" :figure="question.figure" :locale="locale" />
        <p class="expression"><MathText :text="question.expression" :locale="locale" /></p>

        <div v-if="isChoice" class="choices" role="group" :aria-label="t('practice.chooseAnswer')">
          <button
            v-for="(c, ci) in choices"
            :key="c + ci"
            type="button"
            class="choice"
            :class="choiceState(c)"
            :disabled="!!feedback || submitting"
            @click="submit(c)"
          >
            <span v-if="!coarse" class="kbd" aria-hidden="true">{{ ci + 1 }}</span>
            <span class="choice-val"><MathText :text="c" :locale="locale" /></span>
          </button>
        </div>

        <form v-else class="answer-form" novalidate @submit.prevent="submit(input)">
          <label for="exam-answer" class="sr-only">{{ t('practice.yourAnswer') }}</label>
          <input
            id="exam-answer"
            ref="inputEl"
            :value="input"
            class="answer-input"
            :class="{ ok: feedback?.correct, bad: feedback && !feedback.correct }"
            type="text"
            :inputmode="answerInputMode"
            autocomplete="off"
            autocorrect="off"
            autocapitalize="off"
            spellcheck="false"
            enterkeyhint="done"
            maxlength="24"
            placeholder="?"
            :readonly="!!feedback || submitting"
            aria-describedby="exam-answer-hint"
            @input="onInput"
          />
          <button v-if="!feedback" type="submit" class="btn btn-lg btn-green check" :disabled="submitting">
            {{ t('practice.check') }}
          </button>
          <p id="exam-answer-hint" class="hint" :class="{ warn: inputHint }">{{ inputHint || hintText }}</p>
          <div v-if="showKeypad && !feedback" class="keypad" role="group" :aria-label="t('practice.keypad')">
            <button
              v-for="k in keypadInfo.keys"
              :key="k"
              type="button"
              class="key"
              :data-key="k"
              @pointerdown.prevent
              @click="keypad(k)"
            >
              {{ keyLabel(k) }}
            </button>
            <button
              type="button"
              class="key key-back"
              :class="`span-${keypadInfo.backSpan}`"
              :aria-label="t('practice.backspace')"
              @pointerdown.prevent
              @click="keypad('back')"
            >
              ⌫
            </button>
          </div>
        </form>
      </section>

      <ErrorAlert :error="actionError" class="mt" />

      <!-- Right / wrong only: no correct answer, explanation, "Why?" or XP until the end -->
      <div class="feedback-slot" aria-live="assertive">
        <div v-if="feedback" class="feedback" :class="feedback.correct ? 'fb-ok' : 'fb-bad'" data-testid="exam-feedback">
          <div class="fb-text">
            <p class="fb-title">
              <span class="fb-icon" aria-hidden="true">{{ feedback.correct ? '✓' : '✗' }}</span>
              {{ feedback.correct ? t('exam.right') : t('exam.wrong') }}
            </p>
            <p v-if="!feedback.correct && missed === 1" class="fb-detail">{{ t('exam.wrongHint') }}</p>
          </div>
          <button
            ref="nextBtn"
            type="button"
            class="btn btn-lg"
            :class="feedback.correct ? 'btn-green' : 'btn-red'"
            :disabled="phase === 'finishing'"
            @click="next"
          >
            {{ phase === 'finishing' ? t('common.loading') : isLast ? t('exam.finish') : t('practice.next') }}
          </button>
        </div>
      </div>

      <p v-if="!coarse" class="kbd-hint">
        {{ isChoice ? t('practice.keyboardHintChoice', { n: choices.length }) : t('practice.keyboardHint') }}
      </p>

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
      <p class="kicker">{{ t('exam.kicker', { n: worldNumber }) }}</p>
      <template v-if="passed">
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
        <p class="encourage">{{ t('exam.failText', { total: result.total }) }}</p>
        <p v-if="retryAt" class="retry">
          <span aria-hidden="true">⏳</span> {{ t('exam.cooldownLead') }}
          <span class="countdown" aria-hidden="true" data-testid="retry-countdown">{{ formatCountdown(cooldownLeft) }}</span>
          <span class="sr-only">{{ spoken(cooldownLeft) }}</span>
          <span class="muted"> ({{ formatDateTime(retryAt, locale) }})</span>
        </p>
      </template>
      <p v-if="result.duration_ms != null" class="muted">{{ t('results.time', { time: formatDuration(result.duration_ms) }) }}</p>

      <div v-if="result.new_badges?.length" class="new-badges">
        <ul>
          <li v-for="b in result.new_badges" :key="b.key">
            <RouterLink to="/badges" class="nb-link">
              <BadgeIcon :icon="b.icon" :badge-key="b.key" :category="b.category" :size="40" />
              <span>{{ l(b.title) }}</span>
            </RouterLink>
          </li>
        </ul>
      </div>
      <NewBadgesDialog
        v-if="result.new_badges?.length"
        :badges="result.new_badges"
        :open="badgesOpen"
        :fallback-focus="resTitleEl"
        @close="badgesOpen = false"
      />

      <section v-if="!passed" class="review" aria-labelledby="review-title">
        <h2 id="review-title" class="review-title">{{ t('review.title') }}</h2>
        <div v-if="reviewLoading && !mistakes.length" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
        <ol v-else class="review-list">
          <li v-for="(m, mi) in mistakes" :key="m.id ?? mi" class="review-item">
            <p v-if="m.prompt && l(m.prompt)" class="ri-prompt"><MathText :text="l(m.prompt)" /></p>
            <FigureView v-if="m.figure" :figure="m.figure" :locale="locale" size="sm" />
            <p class="ri-expr"><MathText :text="m.expression" :locale="locale" /></p>
            <dl class="ri-answers">
              <div class="ri-yours">
                <dt>{{ t('review.yourAnswer') }}</dt>
                <dd :class="{ struck: !!m.your_answer }">
                  <MathText v-if="m.your_answer" :text="m.your_answer" :locale="locale" />
                  <span v-else class="muted">{{ t('review.noAnswer') }}</span>
                </dd>
              </div>
              <div class="ri-correct">
                <dt>{{ t('review.correctAnswer') }}</dt>
                <dd><MathText :text="m.correct_answer ?? '—'" :locale="locale" /></dd>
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
        <template v-if="passed">
          <button type="button" class="btn btn-lg btn-green" data-testid="go-to-world" @click="goToWorld">
            {{ t('exam.goToWorld', { n: worldNumber }) }}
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

<style scoped>
.exam {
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
  color: var(--c-primary-dark);
  margin: 0;
  text-align: center;
}

/* rules */
.intro {
  padding: 1.5rem 1.25rem;
  animation: bounce-in 0.3s ease both;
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
.countdown.big {
  display: block;
  font-size: clamp(2.2rem, 10vw, 3rem);
  margin-top: 0.25rem;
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
  align-items: center;
  gap: 0.5rem;
}
.exam-badge {
  font-size: 0.78rem;
  font-weight: 900;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  padding: 0.15rem 0.6rem;
  border-radius: 999px;
  background: var(--c-yellow);
  color: var(--c-on-yellow);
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
.qcard {
  text-align: center;
  padding: 1.5rem 1.25rem;
  border-width: 3px;
  animation: bounce-in 0.3s ease both;
}
.qcard.ok {
  border-color: var(--c-green);
}
.qcard.bad {
  border-color: var(--c-red);
}
.prompt {
  font-size: 1.15rem;
  font-weight: 800;
  color: var(--c-ink-soft);
  margin: 0 0 0.5rem;
}
.prompt:focus {
  outline: none;
}
.prompt:focus-visible {
  box-shadow: var(--focus);
}
.expression {
  font-family: var(--font-num);
  font-size: clamp(2.2rem, 10vw, 3.4rem);
  font-weight: 900;
  margin: 0.25rem 0 1.25rem;
  color: var(--c-ink);
  letter-spacing: 0.02em;
  word-break: break-word;
}
.choices {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
  gap: 0.75rem;
}
.choice {
  position: relative;
  min-height: 72px;
  border-radius: 16px;
  border: 3px solid var(--c-line);
  background: var(--c-card);
  font: inherit;
  font-family: var(--font-num);
  font-size: 1.7rem;
  font-weight: 900;
  color: var(--c-ink);
  cursor: pointer;
  box-shadow: 0 4px 0 var(--c-line);
  touch-action: manipulation;
}
.choice:hover:not(:disabled) {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
}
.choice:disabled {
  cursor: default;
}
.choice.pending {
  border-color: var(--c-primary);
}
.choice.right {
  border-color: var(--c-green);
  background: var(--c-green-soft);
  box-shadow: 0 4px 0 var(--c-green);
}
.choice.wrong {
  border-color: var(--c-red);
  background: var(--c-red-soft);
  box-shadow: 0 4px 0 var(--c-red);
}
.choice.dim {
  opacity: 0.55;
}
.kbd {
  position: absolute;
  top: 6px;
  left: 8px;
  font-size: 0.75rem;
  font-weight: 800;
  color: var(--c-muted);
  border: 1.5px solid var(--c-line);
  border-radius: 6px;
  padding: 0 0.3rem;
  font-family: var(--font);
}
.answer-form {
  display: grid;
  gap: 0.75rem;
  justify-items: center;
}
.answer-input {
  width: min(100%, 280px);
  min-height: 72px;
  text-align: center;
  font-family: var(--font-num);
  font-size: 2.2rem;
  font-weight: 900;
  color: var(--c-ink);
  border: 3px solid var(--c-line);
  border-radius: 18px;
  background: var(--c-surface-2);
  caret-color: var(--c-primary);
}
.answer-input:focus {
  outline: none;
  border-color: var(--c-primary);
  box-shadow: 0 0 0 5px color-mix(in srgb, var(--c-primary) 28%, transparent);
}
.answer-input.ok {
  border-color: var(--c-green);
  background: var(--c-green-soft);
}
.answer-input.bad {
  border-color: var(--c-red);
  background: var(--c-red-soft);
  text-decoration: line-through;
}
.check {
  width: min(100%, 280px);
}
.hint {
  margin: 0;
  font-size: 0.9rem;
  color: var(--c-muted);
}
.hint.warn {
  color: var(--c-danger);
  font-weight: 800;
}
.keypad {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 0.5rem;
  width: min(100%, 300px);
}
.key {
  min-height: 56px;
  border-radius: 14px;
  border: 2px solid var(--c-line);
  background: var(--c-card);
  font: inherit;
  font-family: var(--font-num);
  font-size: 1.5rem;
  font-weight: 900;
  color: var(--c-ink);
  box-shadow: 0 3px 0 var(--c-line);
  cursor: pointer;
  touch-action: manipulation;
}
.key:active {
  transform: translateY(2px);
  box-shadow: 0 1px 0 var(--c-line);
  background: var(--c-primary-soft);
}
.key-back {
  color: var(--c-danger);
}
.key-back.span-2 {
  grid-column: span 2;
}
.key-back.span-3 {
  grid-column: span 3;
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
  .kbd-hint,
  .kbd {
    display: none;
  }
}

/* results */
.results {
  position: relative;
  overflow: hidden;
  text-align: center;
  padding: 2rem 1.25rem;
  animation: bounce-in 0.35s ease both;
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
}
.expired-note,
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
  overflow-wrap: anywhere;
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
