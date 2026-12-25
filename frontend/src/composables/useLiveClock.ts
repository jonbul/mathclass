import { computed, onBeforeUnmount, ref, type Ref } from 'vue'

/** Milliseconds and whole seconds left until `endsAt` (on the `performance.now()` clock). */
export function useLiveClock(endsAt: Ref<number | null>) {
  const now = ref(performance.now())
  const timer = setInterval(() => (now.value = performance.now()), 200)
  onBeforeUnmount(() => clearInterval(timer))
  // right after a change `now` may be a little old: never show more than there is
  const left = computed(() => (endsAt.value == null ? 0 : Math.max(0, endsAt.value - Math.max(now.value, performance.now()))))
  const seconds = computed(() => Math.ceil(left.value / 1000))
  return { left, seconds }
}
