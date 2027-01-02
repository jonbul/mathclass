<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { ExamStatus } from '@/api/types'
import { countdownParts, examCardState, formatCountdown, msUntil } from '@/utils/exam'

/**
 * "Skip with an exam" card under a world's header on the map (cycle 11): availability, a live
 * cooldown countdown, a running exam, "Passed ✓", or why it is not available yet. The rules are
 * explained in short here and in full on the exam's start screen.
 */
const props = defineProps<{
  exam: ExamStatus
  /** 1-based number of this world. */
  worldNumber: number
  /** Number of the world whose exam is running (other_in_progress), if known. */
  otherWorldNumber?: number | null
}>()
const emit = defineEmits<{ expired: [] }>()
const { t } = useI18n()

const state = computed(() => examCardState(props.exam))
const now = ref(Date.now())
let timer: ReturnType<typeof setInterval> | undefined

const target = computed(() =>
  state.value === 'cooldown' ? props.exam.retry_at : state.value === 'in_progress' ? props.exam.active_exam?.expires_at ?? null : null,
)
const left = computed(() => msUntil(target.value, now.value))

function tick() {
  now.value = Date.now()
  if (target.value && left.value <= 0) {
    stop()
    emit('expired')
  }
}
function stop() {
  clearInterval(timer)
  timer = undefined
}
watch(
  target,
  (v) => {
    stop()
    if (v) {
      now.value = Date.now()
      timer = setInterval(tick, 1000)
    }
  },
  { immediate: true },
)
onBeforeUnmount(stop)

const spoken = computed(() => {
  const p = countdownParts(left.value)
  return t('exam.spokenCountdown', { h: p.h, m: p.m })
})
const total = computed(() => props.exam.total || 12)
const minutes = computed(() => props.exam.time_limit_minutes || 30)
</script>

<template>
  <div v-if="state !== 'hidden'" class="exam-card" :class="`exam-${state}`" :data-exam-state="state">
    <div class="exam-icon" aria-hidden="true">{{ state === 'passed' ? '✓' : '🎓' }}</div>
    <div class="exam-body">
      <template v-if="state === 'passed'">
        <p class="exam-title">{{ t('exam.cardPassed') }}</p>
        <p class="exam-text">{{ t('exam.cardPassedText') }}</p>
        <RouterLink v-if="exam.review" :to="{ name: 'exam', params: { worldKey: exam.world_key } }" class="btn btn-ghost exam-btn" data-testid="exam-repeat">
          {{ t('exam.review.button') }}
        </RouterLink>
      </template>

      <template v-else-if="state === 'review'">
        <p class="exam-title">{{ t('exam.review.cardTitle') }}</p>
        <p class="exam-text">{{ t('exam.review.cardText', { total }) }}</p>
        <RouterLink :to="{ name: 'exam', params: { worldKey: exam.world_key } }" class="btn btn-ghost exam-btn" data-testid="exam-repeat">
          {{ t('exam.review.button') }}
        </RouterLink>
      </template>

      <template v-else-if="state === 'available'">
        <p class="exam-title">{{ t('exam.cardTitle') }}</p>
        <p class="exam-text">{{ t('exam.cardText', { total }) }}</p>
        <ul class="exam-chips" :aria-label="t('exam.rulesTitle')">
          <li>{{ t('exam.chipQuestions', { total }) }}</li>
          <li>{{ t('exam.chipPerfect', { total }) }}</li>
          <li>{{ t('exam.chipTime', { min: minutes }) }}</li>
        </ul>
        <RouterLink :to="{ name: 'exam', params: { worldKey: exam.world_key } }" class="btn exam-btn">
          {{ t('exam.cardButton') }}
        </RouterLink>
      </template>

      <template v-else-if="state === 'cooldown'">
        <p class="exam-title">{{ t('exam.cardTitle') }}</p>
        <p class="exam-text">
          {{ t('exam.cooldownLead') }}
          <span class="countdown" aria-hidden="true">{{ formatCountdown(left) }}</span>
          <span class="sr-only">{{ spoken }}</span>
        </p>
        <p class="exam-text soft">{{ t('exam.cooldownHint') }}</p>
      </template>

      <template v-else-if="state === 'in_progress'">
        <p class="exam-title">{{ t('exam.cardRunning') }}</p>
        <p class="exam-text">
          {{ t('exam.timeLeftLead') }}
          <span class="countdown" aria-hidden="true">{{ formatCountdown(left) }}</span>
          <span class="sr-only">{{ spoken }}</span>
        </p>
        <RouterLink :to="{ name: 'exam', params: { worldKey: exam.world_key } }" class="btn btn-green exam-btn">
          {{ t('exam.resume') }}
        </RouterLink>
      </template>

      <template v-else-if="state === 'other_in_progress'">
        <p class="exam-title">{{ t('exam.cardTitle') }}</p>
        <p class="exam-text">
          {{ otherWorldNumber ? t('exam.otherRunning', { n: otherWorldNumber }) : t('exam.otherRunningAny') }}
        </p>
        <RouterLink
          v-if="exam.active_exam"
          :to="{ name: 'exam', params: { worldKey: exam.active_exam.world_key } }"
          class="btn btn-ghost exam-btn"
        >
          {{ t('exam.goToRunning') }}
        </RouterLink>
      </template>

      <template v-else>
        <p class="exam-title">{{ t('exam.cardTitle') }}</p>
        <p class="exam-text soft">
          {{ t('exam.notAvailable') }}
        </p>
      </template>
    </div>
  </div>
</template>

<style scoped>
.exam-card {
  position: relative;
  z-index: 1;
  display: flex;
  gap: 0.75rem;
  align-items: flex-start;
  margin: 0.75rem 1rem 0.25rem;
  padding: 0.75rem 0.9rem;
  border-radius: 16px;
  background: var(--c-card);
  border: 2px dashed var(--w-main, var(--c-primary));
  color: var(--c-ink);
}
.exam-available {
  border-style: solid;
  box-shadow: 0 4px 0 var(--w-soft, var(--c-primary-soft));
}
.exam-passed {
  border-style: solid;
  border-color: var(--c-green);
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.exam-not_available {
  border-color: var(--c-line);
}
.exam-icon {
  flex: none;
  width: 40px;
  height: 40px;
  border-radius: 12px;
  display: grid;
  place-items: center;
  font-size: 1.35rem;
  font-weight: 900;
  background: var(--w-soft, var(--c-primary-soft));
  color: var(--w-dark, var(--c-primary-dark));
}
.exam-passed .exam-icon {
  background: var(--c-green);
  color: #fff;
}
.exam-body {
  min-width: 0;
  flex: 1;
}
.exam-title {
  margin: 0;
  font-weight: 900;
  font-size: 1.02rem;
}
.exam-text {
  margin: 0.2rem 0 0;
  font-weight: 600;
  font-size: 0.92rem;
  line-height: 1.4;
  overflow-wrap: anywhere;
}
.soft {
  color: var(--c-ink-soft);
}
.exam-passed .exam-text {
  color: inherit;
}
.countdown {
  font-family: var(--font-num);
  font-weight: 900;
  white-space: nowrap;
  color: var(--w-dark, var(--c-primary-dark));
}
.exam-chips {
  list-style: none;
  margin: 0.45rem 0 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.35rem;
}
.exam-chips li {
  font-size: 0.8rem;
  font-weight: 800;
  padding: 0.1rem 0.55rem;
  border-radius: 999px;
  background: var(--w-soft, var(--c-primary-soft));
  color: var(--w-dark, var(--c-primary-dark));
}
.exam-btn {
  margin-top: 0.6rem;
  min-height: 44px;
}
</style>
