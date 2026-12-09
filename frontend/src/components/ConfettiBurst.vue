<script setup lang="ts">
import { reducedMotion } from '@/utils/motion'

// Pure-CSS confetti; decorative only. Not rendered at all under prefers-reduced-motion (cycle 20).
const COLORS = ['#ffc61a', '#ff4f8b', '#5b3df5', '#0fb5a6', '#ff8a1f', '#12a150']
const pieces = Array.from({ length: 36 }, (_, i) => ({
  left: (i * 97) % 100,
  delay: ((i * 37) % 60) / 100,
  dur: 1.6 + ((i * 13) % 10) / 10,
  color: COLORS[i % COLORS.length],
  rot: (i * 47) % 360,
  round: i % 3 === 0,
}))
</script>

<template>
  <div v-if="!reducedMotion" class="confetti" aria-hidden="true" data-testid="confetti">
    <span
      v-for="(p, i) in pieces"
      :key="i"
      :style="{
        left: `${p.left}%`,
        background: p.color,
        animationDelay: `${p.delay}s`,
        animationDuration: `${p.dur}s`,
        transform: `rotate(${p.rot}deg)`,
        borderRadius: p.round ? '50%' : '2px',
      }"
    />
  </div>
</template>

<style scoped>
.confetti {
  position: fixed;
  inset: 0;
  pointer-events: none;
  overflow: hidden;
  z-index: 50;
}
.confetti span {
  position: absolute;
  top: -20px;
  width: 10px;
  height: 14px;
  opacity: 0;
  animation-name: fall;
  animation-timing-function: cubic-bezier(0.25, 0.6, 0.5, 1);
  animation-fill-mode: forwards;
}
@keyframes fall {
  0% {
    opacity: 1;
    transform: translateY(0) rotate(0deg);
  }
  100% {
    opacity: 0;
    transform: translateY(105vh) rotate(720deg);
  }
}
@media (prefers-reduced-motion: reduce) {
  .confetti {
    display: none;
  }
}
</style>
