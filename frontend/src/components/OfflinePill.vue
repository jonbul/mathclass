<script lang="ts">
import { watch as watchOutside } from 'vue'
import { isOffline as offlineNow } from '@/offline/connectivity'

/** Announced once per time offline, also when the pill is re-mounted on another Learn view. */
let announced = false
watchOutside(offlineNow, (off) => {
  if (!off) announced = false
})
</script>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { announce } from '@/composables/useAnnouncer'
import { isOffline } from '@/offline/connectivity'
import { prefersReducedMotion } from '@/utils/motion'

/**
 * A small "You're offline" sign that stays just under the header while the Learn page scrolls:
 * the offline banner sits at the top, far above the current planet. Tapping it goes there; the
 * page never scrolls by itself.
 */
const { t } = useI18n()

/** Where it sticks: below the sticky header, or at the very top when the header scrolls away. */
const top = ref(0)
function measure() {
  const header = document.querySelector<HTMLElement>('.header')
  top.value = header && getComputedStyle(header).position === 'sticky' ? header.offsetHeight : 0
}
let observer: ResizeObserver | null = null
onMounted(() => {
  window.addEventListener('resize', measure)
  const header = document.querySelector('.header')
  if (header && typeof ResizeObserver === 'function') {
    observer = new ResizeObserver(measure)
    observer.observe(header)
  }
})
onBeforeUnmount(() => {
  window.removeEventListener('resize', measure)
  observer?.disconnect()
})

watch(
  isOffline,
  (off) => {
    if (!off) return
    measure()
    if (announced) return
    announced = true
    announce(t('offline.bannerTitle'))
  },
  { immediate: true },
)

function goToBanner() {
  const banner = document.getElementById('offline-banner')
  if (!banner) return
  measure()
  // clear of the header and of this pill
  const y = banner.getBoundingClientRect().top + window.scrollY - top.value - 60
  window.scrollTo({ top: Math.max(0, y), behavior: prefersReducedMotion() ? 'auto' : 'smooth' })
  banner.focus({ preventScroll: true })
}
</script>

<template>
  <div v-if="isOffline" class="opill-wrap" :style="{ top: `${top}px` }">
    <button type="button" class="opill" data-testid="offline-sticky-pill" @click="goToBanner">
      <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
        <path d="M2 8.5a15 15 0 0 1 20 0M5.5 12a10 10 0 0 1 13 0M9 15.5a5 5 0 0 1 6 0M3 3l18 18" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
        <circle cx="12" cy="19" r="1.6" fill="currentColor" />
      </svg>
      <span>{{ t('offline.bannerTitle') }}</span>
    </button>
  </div>
</template>

<style scoped>
/* sticky, not fixed: at the top of the page it takes its own room and covers nothing */
.opill-wrap {
  position: sticky;
  z-index: 15;
  display: flex;
  justify-content: center;
  padding: 0.25rem 0;
  margin-bottom: 0.5rem;
  pointer-events: none;
}
.opill {
  pointer-events: auto;
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  min-height: 44px;
  max-width: 100%;
  padding: 0.3rem 0.9rem;
  border: 2px solid var(--c-teal);
  border-radius: 999px;
  background: var(--c-card);
  color: var(--c-ink);
  font: inherit;
  font-weight: 800;
  font-size: 0.95rem;
  cursor: pointer;
  box-shadow: 0 4px 12px rgba(var(--shadow-rgb), 0.2);
}
.opill:focus-visible {
  outline: none;
  box-shadow: var(--focus);
}
</style>
