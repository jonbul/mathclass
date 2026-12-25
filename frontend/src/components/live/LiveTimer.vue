<script setup lang="ts">
import { toRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { announce } from '@/composables/useAnnouncer'
import { useLiveClock } from '@/composables/useLiveClock'

/**
 * The time left: whole seconds and a quiet bar, no flashing. Screen readers hear it once, at 10
 * seconds (not when `quiet`: the player has finished, or has just heard the new time).
 */
const props = defineProps<{ endsAt: number | null; total: number; quiet?: boolean }>()
const { t } = useI18n()
const { left, seconds } = useLiveClock(toRef(props, 'endsAt'))
watch(seconds, (now, before) => {
  if (!props.quiet && before > 10 && now <= 10 && now > 0) void announce(t('live.timeLeft', { n: now }, now))
})
</script>

<template>
  <span class="timer" role="timer" :aria-label="t('live.timeLeft', { n: seconds }, seconds)" data-testid="live-timer">
    <span class="n" aria-hidden="true">⏱ {{ seconds }}</span>
    <span class="bar" aria-hidden="true"><span class="fill" :style="{ width: `${Math.min(100, left / (total * 10))}%` }" /></span>
  </span>
</template>

<style scoped>
.timer {
  flex: none;
  display: grid;
  gap: 0.2rem;
  min-width: 4.6rem;
  text-align: center;
}
.n {
  font-family: var(--font-num);
  font-variant-numeric: tabular-nums;
  font-weight: 900;
  font-size: 1.2em;
  line-height: 1.1;
  white-space: nowrap;
}
.bar {
  display: block;
  height: 6px;
  border-radius: 999px;
  background: var(--c-line-strong);
  overflow: hidden;
}
.fill {
  display: block;
  height: 100%;
  border-radius: 999px;
  background: var(--c-primary);
  transition: width 0.2s linear;
}
</style>
