import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { countdownParts, msUntil } from '@/utils/exam'
import { useTimeMilestones } from './useAnnouncer'

/**
 * The clock of the timed screens (exam, daily, duel): `now` once a second, the time left until
 * `deadline`, and `tick` after each second (the screen decides what running out means).
 */
export function usePlayClock(o: { deadline: () => string | null | undefined; asking: () => boolean; tick: () => void }) {
  const { t } = useI18n()
  const now = ref(Date.now())
  let clock: ReturnType<typeof setInterval> | undefined
  const timeLeft = computed(() => msUntil(o.deadline(), now.value))
  // Screen readers hear the time left only at 5 minutes and 1 minute (cycle 20), never every second.
  useTimeMilestones(timeLeft, computed(o.asking), (ms) => t(ms >= 5 * 60_000 ? 'a11y.timeLeft5' : 'a11y.timeLeft1'))

  function startClock() {
    clearInterval(clock)
    now.value = Date.now()
    clock = setInterval(() => {
      now.value = Date.now()
      o.tick()
    }, 1000)
  }
  onMounted(startClock)
  onBeforeUnmount(() => clearInterval(clock))
  return { now, timeLeft, startClock }
}

/** "2 hours 5 minutes" for screen readers, next to a ticking countdown. */
export function useSpokenCountdown() {
  const { t } = useI18n()
  return (ms: number) => {
    const p = countdownParts(ms)
    return t('exam.spokenCountdown', { h: p.h, m: p.m })
  }
}
