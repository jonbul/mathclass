<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  onBeforeRouteLeave,
  onBeforeRouteUpdate,
  useRouter,
  type RouteLocationNormalized,
  type RouteLocationRaw,
} from 'vue-router'
import { api, ApiError } from '@/api/client'
import type { AnswerResult, FinishResult, PracticeSession, Skill } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import { useL10n } from '@/composables/useL10n'
import {
  TYPED_KEY,
  inputHintKey,
  inputMode,
  isSubmittable,
  keyLabel,
  keypadLayout,
  negativesPossible,
  editAnswer,
  sanitizeWithCaret,
} from '@/utils/answer'
import { errorKey } from '@/utils/errors'
import { decimalSeparator, durationParts, formatDuration } from '@/utils/format'
import { nextSkillAfter, showUnlockHint } from '@/utils/worlds'
import { xpPerCorrect } from '@/utils/level'
import { isCoarsePointer } from '@/utils/device'
import { needsLeaveConfirm } from '@/utils/leave'
import ProgressBar from '@/components/ProgressBar.vue'
import StarRow from '@/components/StarRow.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import ConfettiBurst from '@/components/ConfettiBurst.vue'
import MathText from '@/components/MathText.vue'
import NewBadgesDialog from '@/components/NewBadgesDialog.vue'
import BadgeIcon from '@/components/BadgeIcon.vue'
import { useBadgesStore } from '@/stores/badges'

const props = defineProps<{ skillId: number }>()

const { t } = useI18n()
const { l, locale } = useL10n()
const router = useRouter()
const auth = useAuthStore()
const curriculum = useCurriculumStore()
const badgesStore = useBadgesStore()

type Phase = 'loading' | 'error' | 'question' | 'finishing' | 'results'
const phase = ref<Phase>('loading')
const loadError = ref<unknown>(null)
const session = ref<PracticeSession | null>(null)
const idx = ref(0)
const input = ref('')
const inputHint = ref('')
const feedback = ref<AnswerResult | null>(null)
const chosen = ref<string | null>(null)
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
const unlockedSkills = ref<Skill[]>([])
const xpShown = ref(0)
const quitOpen = ref(false)
const badgesOpen = ref(false)
const newBadges = computed(() => result.value?.new_badges ?? [])
/** Stars the skill had when this session started (3 → replay gives reduced XP, see docs/API.md). */
const starsBefore = ref(0)
/** Best time on this skill when the session started (ms; null = none yet). */
const bestBefore = ref<number | null>(null)
/** The skill after this one, as known when the session started (for the 2-star hint). */
const nextAtStart = ref<Skill | null | undefined>(undefined)
const resTitleEl = ref<HTMLElement | null>(null)

const inputEl = ref<HTMLInputElement | null>(null)
const nextBtn = ref<HTMLButtonElement | null>(null)
const questionEl = ref<HTMLElement | null>(null)

const coarse = isCoarsePointer()
const showKeypad = ref(coarse)
const decimalKey = computed(() => decimalSeparator(locale.value))
const answerXp = computed(() => xpPerCorrect(starsBefore.value))

const skillInfo = computed(() => curriculum.findSkill(props.skillId))
const question = computed(() => session.value?.questions[idx.value] ?? null)
const total = computed(() => session.value?.total ?? session.value?.questions.length ?? 0)
const isLast = computed(() => idx.value >= (session.value?.questions.length ?? 0) - 1)
const answeredCount = computed(() => outcomes.value.length)
const correctSoFar = computed(() => outcomes.value.filter(Boolean).length)
const choices = computed(() => question.value?.choices ?? [])
const isChoice = computed(() => question.value?.kind === 'choice' && choices.value.length > 0)
const inputType = computed(() => question.value?.input ?? null)
const negatives = computed(() => negativesPossible(skillInfo.value?.world.key, question.value?.expression ?? ''))
const keypadInfo = computed(() =>
  keypadLayout({ input: inputType.value, decimal: decimalKey.value, negatives: negatives.value }),
)
const hintText = computed(() => {
  const example = `3${decimalKey.value}5`
  return t(inputHintKey(inputType.value, negatives.value), { decimal: example, example })
})
const answerInputMode = computed(() => (showKeypad.value ? 'none' : inputMode(inputType.value, negatives.value)))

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
  resetQuestion()
  try {
    const [, s] = await Promise.all([curriculum.load().catch(() => null), api.startSession(props.skillId)])
    const found = curriculum.findSkill(props.skillId)?.skill
    starsBefore.value = found?.stars ?? 0
    bestBefore.value = found?.best_time_ms ?? null
    nextAtStart.value = curriculum.data ? nextSkillAfter(curriculum.data.worlds, props.skillId) : undefined
    s.questions.sort((a, b) => a.index - b.index)
    session.value = s
    phase.value = 'question'
    focusQuestion()
  } catch (e) {
    loadError.value = e
    phase.value = 'error'
  }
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

async function submit(answer: string) {
  const q = question.value
  if (!q || !session.value || feedback.value || submitting.value) return
  const value = answer.trim()
  if (!isChoice.value && !isSubmittable(value)) {
    inputHint.value = t('practice.empty')
    doShake()
    inputEl.value?.focus()
    return
  }
  submitting.value = true
  actionError.value = null
  chosen.value = isChoice.value ? answer : null
  try {
    const r = await api.answer(session.value.session_id, { question_id: q.id, answer: value })
    feedback.value = r
    outcomes.value = [...outcomes.value, r.correct]
    if (r.correct) praiseKey.value = `p${Math.floor(Math.random() * 5)}`
    else doShake()
    await nextTick()
    nextBtn.value?.focus()
  } catch (e) {
    chosen.value = null
    actionError.value = e
  } finally {
    submitting.value = false
  }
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
}

async function finish() {
  if (!session.value || phase.value === 'finishing') return
  phase.value = 'finishing'
  actionError.value = null
  try {
    const r = await api.finish(session.value.session_id)
    result.value = r
    auth.patchProgress({ xp: r.total_xp, level: r.level, streak_days: r.streak_days })
    phase.value = 'results'
    animateXp(r.xp_gained)
    if (r.new_badges?.length) {
      badgesStore.award(r.new_badges)
      badgesOpen.value = true
    }
    if (r.unlocked_skill_ids?.length) {
      await curriculum.load(true)
      unlockedSkills.value = r.unlocked_skill_ids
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

let raf = 0
function animateXp(target: number) {
  cancelAnimationFrame(raf)
  const reduce = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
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

function setCaret(el: HTMLInputElement, pos: number) {
  try {
    el.setSelectionRange(pos, pos)
  } catch {
    /* some input types refuse selection APIs */
  }
}

function onInput(e: Event) {
  const el = e.target as HTMLInputElement
  // Typing in the middle is native; only re-place the caret when sanitising changed the text.
  const { value, caret } = sanitizeWithCaret(el.value, el.selectionStart)
  if (value !== el.value) {
    el.value = value
    setCaret(el, caret)
  }
  input.value = value
  inputHint.value = ''
}

/** On-screen keypad / typed key while focus is elsewhere: edit at the caret (or selection). */
function keypad(k: string) {
  if (feedback.value || submitting.value) return
  inputHint.value = ''
  const el = inputEl.value
  const cur = el ? el.value : input.value
  const { value, caret } = editAnswer(cur, el?.selectionStart ?? null, el?.selectionEnd ?? null, k)
  input.value = value
  if (el) {
    el.value = value
    // Keep focus in the box (inputmode="none" with the keypad: no phone keyboard pops up).
    if (document.activeElement !== el) el.focus({ preventScroll: true })
    setCaret(el, caret)
  }
}

function onKey(e: KeyboardEvent) {
  if (phase.value !== 'question' || quitOpen.value || e.ctrlKey || e.metaKey || e.altKey) return
  const target = e.target as HTMLElement | null
  const tag = target?.tagName
  const interactive = tag === 'INPUT' || tag === 'BUTTON' || tag === 'A' || tag === 'TEXTAREA'

  if (e.key === 'Enter') {
    if (interactive) return // native behaviour (form submit / button click)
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
  if (c === feedback.value.correct_answer) return 'right'
  if (c === chosen.value) return 'wrong'
  return 'dim'
}

// Any navigation away mid-session (quit button, header links, browser back) asks first.
// That includes going to another practice page (/practice/2 → /practice/1): the route record is
// the same, so vue-router calls the *update* guard instead of the leave guard.
let leaveConfirmed = false
let pendingLeave: RouteLocationRaw | null = null
function guardLeave(to: RouteLocationNormalized) {
  if (
    leaveConfirmed ||
    !needsLeaveConfirm({
      phase: phase.value,
      answered: answeredCount.value,
      hasFeedback: !!feedback.value,
      loggedIn: auth.isLoggedIn,
      toName: to.name,
    })
  )
    return true
  pendingLeave = to.fullPath
  quitOpen.value = true
  return false
}
onBeforeRouteLeave(guardLeave)
onBeforeRouteUpdate((to, from) => (to.path === from.path ? true : guardLeave(to)))
function requestQuit() {
  router.push({ name: 'learn' })
}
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

const resultTitle = computed(() => {
  const s = result.value?.stars ?? 0
  return s >= 3 ? t('results.perfect') : s === 2 ? t('results.great') : s === 1 ? t('results.good') : t('results.tryAgain')
})

const unlockHint = computed(() => !!result.value && showUnlockHint(result.value.stars, nextAtStart.value))
const duration = computed(() => (typeof result.value?.duration_ms === 'number' ? result.value.duration_ms : null))
const newRecord = computed(() => !!result.value?.new_record && duration.value !== null)
/** Best time after this session: the new record, or the previous best. */
const bestAfter = computed(() => (newRecord.value ? duration.value : bestBefore.value))
function spokenTime(ms: number) {
  return t('time.spoken', durationParts(ms))
}

const isLocked = computed(() => loadError.value instanceof ApiError && loadError.value.code === 'forbidden')

onMounted(() => {
  window.addEventListener('keydown', onKey)
  start()
})
// Reused instance on another skill (e.g. after confirming /practice/2 → /practice/1): start over.
watch(
  () => props.skillId,
  (n, o) => {
    if (n !== o) start()
  },
)
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  cancelAnimationFrame(raf)
  clearTimeout(shakeTimer)
})
</script>

<template>
  <div class="practice">
    <!-- Loading -->
    <div v-if="phase === 'loading'" class="loading"><span class="spinner" />{{ t('practice.loading') }}</div>

    <!-- Could not start -->
    <div v-else-if="phase === 'error'" class="card center">
      <p class="big-emoji" aria-hidden="true">{{ isLocked ? '🔒' : '😕' }}</p>
      <p role="alert" class="err-text">{{ isLocked ? t('errors.skillLocked') : t(errorKey(loadError)) }}</p>
      <div class="row">
        <RouterLink to="/learn" class="btn btn-ghost">{{ t('results.backToMap') }}</RouterLink>
        <button v-if="!isLocked" type="button" class="btn" @click="start">{{ t('common.retry') }}</button>
      </div>
    </div>

    <!-- Questions -->
    <template v-else-if="(phase === 'question' || phase === 'finishing') && session && question">
      <div class="top">
        <button type="button" class="quit" :aria-label="t('practice.quit')" @click="requestQuit">
          <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true">
            <path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
          </svg>
        </button>
        <ProgressBar
          class="grow"
          :value="answeredCount"
          :max="total"
          :label="t('practice.progress', { n: idx + 1, total })"
        />
        <span class="pill score-pill">✓ {{ correctSoFar }}</span>
      </div>
      <p class="skill-name">
        {{ skillInfo ? l(skillInfo.skill.title) : '' }}
        <span class="muted">· {{ t('practice.progress', { n: idx + 1, total }) }}</span>
        <span v-if="bestBefore !== null" class="muted best-time">
          · <span aria-hidden="true">⏱ {{ t('practice.bestTime', { time: formatDuration(bestBefore) }) }}</span
          ><span class="sr-only">{{ t('practice.bestTime', { time: spokenTime(bestBefore) }) }}</span>
        </span>
      </p>

      <div class="shake-wrap" :class="{ shake: shaking }">
      <section
        :key="`q-${idx}`"
        class="qcard card"
        :class="{ ok: feedback?.correct, bad: feedback && !feedback.correct }"
      >
        <h1 ref="questionEl" class="prompt" tabindex="-1"><MathText :text="l(question.prompt)" /></h1>
        <p class="expression"><MathText :text="question.expression" :locale="locale" /></p>

        <!-- Multiple choice -->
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

        <!-- Numeric -->
        <form v-else class="answer-form" novalidate @submit.prevent="submit(input)">
          <label for="answer" class="sr-only">{{ t('practice.yourAnswer') }}</label>
          <input
            id="answer"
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
            :placeholder="'?'"
            :readonly="!!feedback || submitting"
            :aria-describedby="'answer-hint'"
            @input="onInput"
          />
          <button v-if="!feedback" type="submit" class="btn btn-lg btn-green check" :disabled="submitting">
            {{ t('practice.check') }}
          </button>
          <p id="answer-hint" class="hint" :class="{ warn: inputHint }">{{ inputHint || hintText }}</p>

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
      </div>

      <ErrorAlert :error="actionError" class="mt" />

      <!-- Feedback -->
      <div class="feedback-slot" aria-live="assertive">
        <Transition name="fb">
          <div v-if="feedback" class="feedback" :class="feedback.correct ? 'fb-ok' : 'fb-bad'">
            <div class="fb-text">
              <p class="fb-title">
                <span class="fb-icon" aria-hidden="true">{{ feedback.correct ? '✓' : '✗' }}</span>
                {{ feedback.correct ? t(`practice.praise.${praiseKey}`) : t('practice.incorrect') }}
                <span v-if="feedback.correct" class="xp-float" aria-hidden="true">{{ t('results.xpGained', { xp: answerXp }) }}</span>
              </p>
              <p v-if="!feedback.correct" class="fb-detail">
                <i18n-t keypath="practice.correctAnswer" tag="span" scope="global">
                  <template #answer><MathText :text="feedback.correct_answer" :locale="locale" /></template>
                </i18n-t>
              </p>
              <p v-if="feedback.explanation" class="fb-detail"><MathText :text="l(feedback.explanation)" :locale="locale" /></p>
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

      <p v-if="!coarse" class="kbd-hint">
        {{ isChoice ? t('practice.keyboardHintChoice', { n: choices.length }) : t('practice.keyboardHint') }}
      </p>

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

    <!-- Results -->
    <section v-else-if="phase === 'results' && result" class="results card" aria-labelledby="res-title">
      <ConfettiBurst v-if="result.level_up || result.stars >= 3 || newRecord" />
      <p class="res-kicker">{{ t('results.title') }}</p>
      <h1 id="res-title" ref="resTitleEl" class="res-title" tabindex="-1">{{ resultTitle }}</h1>
      <StarRow :stars="result.stars" :size="64" animate :delay="380" class="res-stars" />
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
        </div>
      </div>

      <div v-if="result.unlocked_skill_ids?.length" class="unlocked">
        <p class="unlocked-title">🔓 {{ t('results.unlocked') }}</p>
        <ul v-if="unlockedSkills.length">
          <li v-for="s in unlockedSkills" :key="s.id">
            <RouterLink :to="{ name: 'practice', params: { skillId: s.id } }">{{ l(s.title) }}</RouterLink>
          </li>
        </ul>
      </div>

      <div v-if="newBadges.length" class="new-badges">
        <p class="unlocked-title">{{ t('newBadges.title', newBadges.length) }}</p>
        <ul>
          <li v-for="b in newBadges" :key="b.key">
            <RouterLink to="/badges" class="nb-link">
              <BadgeIcon :icon="b.icon" :badge-key="b.key" :category="b.category" :size="40" />
              <span>{{ l(b.title) }}</span>
            </RouterLink>
          </li>
        </ul>
      </div>
      <NewBadgesDialog
        v-if="newBadges.length"
        :badges="newBadges"
        :open="badgesOpen"
        :fallback-focus="resTitleEl"
        @close="badgesOpen = false"
      />

      <div class="row">
        <button type="button" class="btn btn-lg btn-ghost" @click="start">{{ t('results.again') }}</button>
        <RouterLink to="/learn" class="btn btn-lg btn-yellow">{{ t('results.backToMap') }}</RouterLink>
      </div>
    </section>
  </div>
</template>

<style scoped>
.practice {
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
  background: #fff;
  color: var(--c-ink);
}
.score-pill {
  background: var(--c-green-soft);
  color: #0b6b35;
  font-size: 1rem;
}
.skill-name {
  margin: 0.6rem 0 0.75rem;
  font-weight: 800;
  color: var(--c-ink-soft);
}

.qcard {
  text-align: center;
  padding: 1.5rem 1.25rem;
  border-width: 3px;
  animation: bounce-in 0.3s ease both;
  transition: border-color 0.2s ease;
}
.qcard.ok {
  border-color: var(--c-green);
}
.qcard.bad {
  border-color: var(--c-red);
}
.shake-wrap.shake {
  animation: shake 0.45s ease both;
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
  background: #fff;
  font: inherit;
  font-family: var(--font-num);
  font-size: 1.7rem;
  font-weight: 900;
  color: var(--c-ink);
  cursor: pointer;
  box-shadow: 0 4px 0 var(--c-line);
  transition: transform 0.08s ease, border-color 0.15s ease, background 0.15s ease;
  touch-action: manipulation;
}
.choice:hover:not(:disabled) {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
}
.choice:active:not(:disabled) {
  transform: translateY(3px);
  box-shadow: 0 1px 0 var(--c-line);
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
  animation: pop 0.4s ease both;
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
  background: #fbfaff;
  caret-color: var(--c-primary);
}
.answer-input:focus {
  outline: none;
  border-color: var(--c-primary);
  box-shadow: 0 0 0 5px rgba(91, 61, 245, 0.22);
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
  color: var(--c-red);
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
  background: #fff;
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
  color: var(--c-red);
}
.key-back.span-2 {
  grid-column: span 2;
}
.key-back.span-3 {
  grid-column: span 3;
}

.feedback-slot {
  min-height: 1px;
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
}
.fb-ok {
  background: var(--c-green-soft);
  border: 3px solid #9fe3bb;
  color: #0b5a2d;
}
.fb-bad {
  background: var(--c-red-soft);
  border: 3px solid #ffb3c0;
  color: #7d0d22;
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
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  position: relative;
}
.fb-icon {
  display: inline-grid;
  place-items: center;
  width: 34px;
  height: 34px;
  border-radius: 50%;
  color: #fff;
  font-size: 1.2rem;
  animation: pop 0.4s ease both;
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
.fb-detail :deep(.m-frac) {
  font-size: 0.9em;
}
.xp-float {
  flex: none;
  white-space: nowrap;
  font-size: 0.95rem;
  color: #8a6100;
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
.fb-enter-active {
  animation: bounce-in 0.25s ease both;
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

.results {
  text-align: center;
  padding: 2rem 1.25rem;
  animation: bounce-in 0.35s ease both;
}
.res-kicker {
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--c-primary);
  margin: 0;
}
.res-title {
  font-size: clamp(2rem, 8vw, 2.8rem);
}
.res-title:focus {
  outline: none;
}
.res-title:focus-visible {
  box-shadow: var(--focus);
  border-radius: 12px;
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
  color: #6b4b00;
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
  background: #dcf6f3;
  color: #0a5c55;
}
.res-tile.time.record {
  background: linear-gradient(135deg, #0a7d73, #0b6b35);
  color: #fff;
  animation: pop 0.6s 0.9s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
.res-tile.streak {
  background: #ffe9dc;
  color: #8a3a00;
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
  color: var(--c-ink);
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
  color: #0b5a2d;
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
</style>
