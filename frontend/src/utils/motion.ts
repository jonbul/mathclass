import { ref } from 'vue'

/**
 * `prefers-reduced-motion` (cycle 20, WCAG 2.3.3): one place for the JS side of "no motion".
 * CSS already shortens every animation and transition in main.css; this covers what CSS cannot:
 * confetti is not rendered at all, counters jump to their value and scrolling is instant.
 */
export const REDUCED_MOTION_QUERY = '(prefers-reduced-motion: reduce)'

export function prefersReducedMotion(): boolean {
  try {
    return typeof window !== 'undefined' && !!window.matchMedia?.(REDUCED_MOTION_QUERY).matches
  } catch {
    return false
  }
}

/** Reactive flag, kept in sync with the OS setting (see `watchReducedMotion`). */
export const reducedMotion = ref(prefersReducedMotion())

let watching = false
/** Follow OS changes. Called once at startup; components may call it too (idempotent). */
export function watchReducedMotion() {
  reducedMotion.value = prefersReducedMotion()
  if (watching || typeof window === 'undefined' || !window.matchMedia) return
  let mq: MediaQueryList | undefined
  try {
    mq = window.matchMedia(REDUCED_MOTION_QUERY)
  } catch {
    return
  }
  if (!mq) return
  watching = true
  const onChange = () => (reducedMotion.value = prefersReducedMotion())
  if (typeof mq.addEventListener === 'function') mq.addEventListener('change', onChange)
  else if (typeof mq.addListener === 'function') mq.addListener(onChange)
}

/** `behavior` for scrollTo / scrollIntoView: instant when motion is reduced. */
export function scrollBehavior(): ScrollBehavior {
  return prefersReducedMotion() ? 'auto' : 'smooth'
}
