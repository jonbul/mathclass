<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useSpokenCountdown } from '@/composables/usePlayClock'
import { URGENT_MS, formatCountdown } from '@/utils/exam'

/** The time left in an exam, a daily challenge or a duel. */
defineProps<{ ms: number }>()
const { t } = useI18n()
const spoken = useSpokenCountdown()
</script>

<template>
  <span class="pill timer" :class="{ urgent: ms <= URGENT_MS }" role="timer" :aria-label="t('exam.timeLeft', { time: spoken(ms) })">
    ⏱ {{ formatCountdown(ms) }}
  </span>
</template>

<style scoped>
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
</style>
