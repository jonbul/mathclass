<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { flameTier } from '@/utils/daily'

/**
 * The daily-challenge streak flame (cycle 14): grows with the streak (out → spark → flame → blaze →
 * inferno), flickers gently (no motion with reduced motion) and shows the number of days on it.
 * Pure SVG + classes (CSP-safe). `lit`: today is already done (brighter flame, a little pop).
 */
const props = withDefaults(defineProps<{ streak: number; size?: number; lit?: boolean; pop?: boolean }>(), {
  size: 56,
  lit: false,
  pop: false,
})
const { t } = useI18n()
const days = computed(() => Math.max(0, Math.floor(Number.isFinite(props.streak) ? props.streak : 0)))
const tier = computed(() => flameTier(days.value))
</script>

<template>
  <span
    class="flame"
    :class="[`flame-${tier}`, { lit, pop }]"
    role="img"
    :aria-label="t('daily.streakLabel', { n: days }, days)"
    :data-tier="tier"
    data-testid="streak-flame"
  >
    <svg :width="size" :height="size" viewBox="0 0 64 64" aria-hidden="true" focusable="false">
      <g class="fl-body">
        <path
          class="fl-outer"
          d="M32 4c4 9 14 15 16 27 2 13-6 25-16 25S14 50 15 38c1-8 6-12 8-18 2 5 4 8 7 9 2-8 3-16 2-25z"
        />
        <path class="fl-mid" d="M32 22c3 6 10 10 10 19 0 8-5 13-10 13s-10-5-10-12c0-5 3-8 5-12 1 3 3 5 5 6 1-4 1-9 0-14z" />
        <path class="fl-core" d="M32 36c2 3 5 5 5 9 0 4-2 6-5 6s-5-2-5-6c0-3 2-5 5-9z" />
      </g>
      <g v-if="tier === 'inferno'" class="fl-sparks">
        <circle cx="12" cy="20" r="2.2" />
        <circle cx="52" cy="14" r="1.8" />
        <circle cx="50" cy="30" r="1.4" />
      </g>
    </svg>
    <span class="fl-num" aria-hidden="true">{{ days }}</span>
  </span>
</template>

<style scoped>
.flame {
  position: relative;
  display: inline-grid;
  place-items: center;
  flex: none;
  --fl-outer: #ff8a1f;
  --fl-mid: #ffb21f;
  --fl-core: #fff1a8;
}
.flame svg {
  display: block;
  overflow: visible;
}
.fl-outer {
  fill: var(--fl-outer);
}
.fl-mid {
  fill: var(--fl-mid);
}
.fl-core {
  fill: var(--fl-core);
}
.fl-sparks circle {
  fill: #ffc61a;
  animation: fl-spark 1.6s ease-in-out infinite;
}
.fl-sparks circle:nth-child(2) {
  animation-delay: 0.5s;
}
.fl-sparks circle:nth-child(3) {
  animation-delay: 1s;
}
.fl-body {
  transform-origin: 32px 58px;
  transform-box: view-box;
  animation: fl-flicker 2.4s ease-in-out infinite;
}
.fl-num {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 8%;
  text-align: center;
  font-family: var(--font-num);
  font-weight: 900;
  font-size: 0.95rem;
  line-height: 1;
  color: #5a1d00;
}
/* tiers: the flame grows and warms up */
.flame-out {
  --fl-outer: var(--c-locked);
  --fl-mid: var(--c-locked-soft);
  --fl-core: var(--c-card);
}
.flame-out .fl-body {
  animation: none;
  transform: scale(0.82);
}
.flame-out .fl-num {
  color: var(--c-locked-ink);
}
.flame-spark .fl-body {
  transform: scale(0.85);
}
.flame-blaze {
  --fl-outer: #ff5a1f;
  --fl-mid: #ff9f1a;
  --fl-core: #fff6c2;
}
.flame-inferno {
  --fl-outer: #e8331a;
  --fl-mid: #ff7a1a;
  --fl-core: #ffe066;
}
.flame-blaze .fl-body,
.flame-inferno .fl-body {
  filter: drop-shadow(0 0 4px rgba(255, 138, 31, 0.55));
}
.lit .fl-body {
  filter: drop-shadow(0 0 6px rgba(255, 170, 40, 0.8));
}
.pop {
  animation: pop 0.6s 0.15s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
@keyframes fl-flicker {
  0%,
  100% {
    transform: scale(1, 1) rotate(0deg);
  }
  30% {
    transform: scale(0.97, 1.04) rotate(-1.5deg);
  }
  60% {
    transform: scale(1.02, 0.97) rotate(1.2deg);
  }
}
.flame-spark .fl-body {
  animation-name: fl-flicker-sm;
}
@keyframes fl-flicker-sm {
  0%,
  100% {
    transform: scale(0.85);
  }
  50% {
    transform: scale(0.83, 0.88);
  }
}
@keyframes fl-spark {
  0%,
  100% {
    opacity: 0.2;
    transform: translateY(0);
  }
  50% {
    opacity: 1;
    transform: translateY(-4px);
  }
}
@media (prefers-reduced-motion: reduce) {
  .fl-body,
  .fl-sparks circle {
    animation: none;
  }
}
</style>
