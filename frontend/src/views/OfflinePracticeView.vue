<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import type { OfflineAnswer, OfflinePackSession } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { announce } from '@/composables/useAnnouncer'
import { useLeaveGuard } from '@/composables/useLeaveGuard'
import { useOfflineStore } from '@/stores/offline'
import { useCurriculumStore } from '@/stores/curriculum'
import { isOffline } from '@/offline/connectivity'
import { negativesPossible } from '@/utils/answer'
import QuestionCard from '@/components/QuestionCard.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import LessonDialog from '@/components/LessonDialog.vue'
import LessonButton from '@/components/play/LessonButton.vue'
import PlayTop from '@/components/play/PlayTop.vue'

/**
 * An offline practice session (cycle 41): a session of the pack on this device, played with the
 * practice screen but **no right / wrong per question** — only "Answer saved" (the pack has no
 * answers). Finishing puts it in the sync queue; the server grades it when the device is online
 * again (summary toast + review). Quitting midway throws the answers away (the session stays
 * playable).
 */
const props = defineProps<{ skillId: number }>()

const { t } = useI18n()
const { l } = useL10n()
const router = useRouter()
const offline = useOfflineStore()
const curriculum = useCurriculumStore()

type Phase = 'loading' | 'none' | 'question' | 'saving' | 'done'
const phase = ref<Phase>('loading')
const session = ref<OfflinePackSession | null>(null)
const idx = ref(0)
const answers = ref<OfflineAnswer[]>([])
/** The current question's answer is saved: "Answer saved" + Next. */
const saved = ref(false)
const saveError = ref(false)
const lessonOpen = ref(false)
const hasLesson = ref(false)
let startedAt = 0

const cardEl = ref<InstanceType<typeof QuestionCard> | null>(null)
const nextBtn = ref<HTMLButtonElement | null>(null)
const doneTitle = ref<HTMLElement | null>(null)
const lessonBtn = ref<InstanceType<typeof LessonButton> | null>(null)

const question = computed(() => session.value?.questions[idx.value] ?? null)
const total = computed(() => session.value?.questions.length ?? 0)
const isLast = computed(() => idx.value >= total.value - 1)
const packSkill = computed(() => offline.pack?.skills[props.skillId] ?? null)
const known = computed(() => curriculum.findSkill(props.skillId))
const skillName = computed(() => {
  const title = packSkill.value?.title ?? known.value?.skill.title ?? null
  return title ? l(title) : t('offline.unknownSkill', { n: props.skillId })
})
const skillKey = computed(() => known.value?.skill.key)
const negatives = computed(() =>
  negativesPossible(packSkill.value?.world_key ?? known.value?.world.key, question.value?.expression ?? '', skillKey.value),
)
const moreLeft = computed(() => phase.value === 'done' && offline.hasSkill(props.skillId))

async function start() {
  phase.value = 'loading'
  idx.value = 0
  answers.value = []
  saved.value = false
  saveError.value = false
  await offline.ready()
  const s = offline.nextSession(props.skillId)
  if (!s) {
    session.value = null
    phase.value = 'none'
    return
  }
  session.value = s
  hasLesson.value = !!(await offline.cachedLesson(props.skillId))
  startedAt = Date.now()
  phase.value = 'question'
  focusQuestion()
}

function focusQuestion() {
  nextTick(() => cardEl.value?.focus())
}

function submit(answer: string) {
  const q = question.value
  if (!q || saved.value || phase.value !== 'question') return
  answers.value = [...answers.value.filter((a) => a.question_id !== q.id), { question_id: q.id, answer }]
  saved.value = true
  announce(`${t('offline.answerSaved')}. ${t('offline.answerSavedHint')}`)
  nextTick(() => nextBtn.value?.focus())
}

function next() {
  if (!saved.value) return
  if (isLast.value) {
    void finish()
    return
  }
  idx.value++
  saved.value = false
  focusQuestion()
  announce(t('practice.progress', { n: idx.value + 1, total: total.value }))
}

async function finish() {
  const s = session.value
  if (!s || phase.value === 'saving') return
  phase.value = 'saving'
  saveError.value = false
  try {
    await offline.saveResult(s, answers.value, startedAt, Date.now())
    phase.value = 'done'
    announce(t('offline.finishText'))
    nextTick(() => doneTitle.value?.focus({ preventScroll: true }))
  } catch (e) {
    console.error('[offline] could not save the session', e)
    saveError.value = true
    phase.value = 'question'
  }
}

// leaving midway asks first (the answers of this session would be lost)
const { quitOpen, confirmQuit, cancelQuit } = useLeaveGuard({
  ask: () => phase.value === 'question' && (answers.value.length > 0 || saved.value),
  home: () => ({ name: 'learn' }),
  sameScreen: true,
})
function again() {
  void start()
}

onMounted(start)
</script>

<template>
  <div class="practice offline-practice" data-testid="offline-practice">
    <div v-if="phase === 'loading'" class="loading"><span class="spinner" />{{ t('practice.loading') }}</div>

    <div v-else-if="phase === 'none'" class="card center" data-testid="offline-none">
      <p class="big-emoji" aria-hidden="true">📦</p>
      <p role="status" class="err-text">{{ offline.pack?.skills[skillId] ? t('offline.noSessionLeft') : t('offline.notInPack') }}</p>
      <div class="row">
        <RouterLink to="/learn" class="btn btn-yellow">{{ t('results.backToMap') }}</RouterLink>
      </div>
    </div>

    <template v-else-if="(phase === 'question' || phase === 'saving') && session && question">
      <PlayTop
        :quit-label="t('practice.quit')"
        :value="answers.length"
        :max="total"
        :label="t('practice.progress', { n: idx + 1, total })"
        @quit="router.push({ name: 'learn' })"
      >
        <span class="pill offline-pill" data-testid="offline-pill">
          <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false">
            <path d="M5.5 12a10 10 0 0 1 13 0M9 15.5a5 5 0 0 1 6 0M3 3l18 18" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" />
          </svg>
          {{ t('offline.pill') }}
        </span>
      </PlayTop>
      <div class="skill-row">
        <p class="skill-name">
          {{ skillName }} <span class="muted">· {{ t('practice.progress', { n: idx + 1, total }) }}</span>
        </p>
        <LessonButton v-if="hasLesson" ref="lessonBtn" @click="lessonOpen = true" />
      </div>

      <QuestionCard
        :key="`oq-${session.offline_session_id}-${idx}`"
        ref="cardEl"
        :question="question"
        :feedback="null"
        :submitting="saved || phase === 'saving'"
        :saved="saved"
        :negatives="negatives"
        :skill-key="skillKey"
        :active="phase === 'question' && !saved && !quitOpen && !lessonOpen"
        input-id="offline-answer"
        @submit="submit"
      />

      <p v-if="saveError" class="save-error" role="alert">{{ t('offline.saveFailed') }}</p>

      <div class="feedback-slot">
        <Transition name="fb">
          <div v-if="saved" class="feedback fb-saved" data-testid="offline-saved">
            <div class="fb-text">
              <p class="fb-title"><span class="fb-icon" aria-hidden="true">✓</span> {{ t('offline.answerSaved') }}</p>
              <p class="fb-detail">{{ t('offline.answerSavedHint') }}</p>
            </div>
            <button ref="nextBtn" type="button" class="btn btn-lg" :disabled="phase === 'saving'" data-testid="offline-next" @click="next">
              {{ phase === 'saving' ? t('common.loading') : isLast ? t('practice.seeResults') : t('practice.next') }}
            </button>
          </div>
        </Transition>
      </div>

      <ConfirmDialog
        :open="quitOpen"
        :title="t('practice.quitTitle')"
        :message="t('offline.quitConfirm')"
        :confirm-label="t('practice.quit')"
        danger
        @confirm="confirmQuit"
        @cancel="cancelQuit"
      />
    </template>

    <section v-else-if="phase === 'done'" class="results card" aria-labelledby="off-done-title" data-testid="offline-done">
      <p class="res-kicker">{{ t('offline.finishKicker') }}</p>
      <p class="big-emoji" aria-hidden="true">💾</p>
      <h1 id="off-done-title" ref="doneTitle" class="res-title" tabindex="-1">{{ t('offline.finishTitle') }}</h1>
      <p class="res-text">{{ t('offline.finishText') }}</p>
      <p class="res-score">{{ t('offline.finishCount', { n: answers.filter((a) => a.answer !== '').length, total }) }}</p>
      <p v-if="!isOffline && offline.syncing" class="muted" role="status">{{ t('offline.finishOnline') }}</p>
      <div class="row">
        <button v-if="moreLeft" type="button" class="btn btn-lg btn-green" data-testid="offline-again" @click="again">{{ t('offline.again') }}</button>
        <RouterLink to="/learn" class="btn btn-lg btn-yellow" data-testid="offline-back">{{ t('results.backToMap') }}</RouterLink>
      </div>
    </section>

    <LessonDialog v-if="hasLesson" :skill-id="skillId" :open="lessonOpen" :fallback-focus="lessonBtn?.$el" @close="lessonOpen = false" />
  </div>
</template>

<style scoped src="@/styles/play.css"></style>
<style scoped src="@/styles/play-feedback.css"></style>
<style scoped>
.practice {
  max-width: 640px;
  margin: 0 auto;
}
.offline-pill {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  background: var(--c-teal-soft);
  color: var(--c-teal-ink);
  font-size: 0.9rem;
}
.skill-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin: 0.6rem 0 0.75rem;
}
.skill-name {
  margin: 0;
  min-width: 0;
  font-weight: 800;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
.save-error {
  margin: 0.75rem 0 0;
  color: var(--c-danger);
  font-weight: 800;
}
.feedback-slot {
  min-height: 1px;
}
/* neutral: the answer is not judged yet */
.fb-saved .fb-icon {
  background: var(--c-teal-ink);
}
.fb-saved {
  background: var(--c-teal-soft);
  border: 3px solid var(--c-teal);
  color: var(--c-teal-ink);
}
.fb-title {
  flex-wrap: wrap;
}
.fb-saved .btn {
  max-width: 100%;
}
@media (max-width: 520px) {
  .fb-saved .btn {
    width: 100%;
  }
}
.results {
  text-align: center;
  padding: 2rem 1.25rem;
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
  margin: 0.25rem 0;
}
.res-text {
  font-weight: 700;
  margin: 0.25rem 0;
}
.res-score {
  font-size: 1.15rem;
  font-weight: 800;
}
@media (prefers-reduced-motion: reduce) {
  .fb-enter-active {
    animation: none;
  }
}
</style>
