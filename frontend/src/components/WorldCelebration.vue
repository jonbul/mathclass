<script setup lang="ts">
import { computed } from 'vue'
import { reducedMotion } from '@/utils/motion'
import { CELEBRATION_STYLE, rewardFor } from '@/utils/rewards'
import RewardIcon from '@/components/RewardIcon.vue'

/**
 * A small celebration on the results screen, themed by world (cycle 21): the world's reward icons
 * rise (drops, shells, cupcakes), fall (flowers, apples, bricks), spin (coins, gears, planets),
 * twinkle (stars, gems, bolts), roll (dice, cycle 24) swing to a stop (compasses, cycle 27) grow by doubling (snowflakes, cycle 28) sail along a curve, bow on the tangent (paper boats, cycle 29) or flip over like a switch, true / false (castle shields, cycle 30) once inside the results card. Decorative only; not rendered at all
 * under prefers-reduced-motion.
 */
const props = withDefaults(defineProps<{ world?: string | null; count?: number }>(), { world: null, count: 12 })
const kind = computed(() => rewardFor(props.world))
const style = computed(() => CELEBRATION_STYLE[kind.value])
const pieces = computed(() =>
  Array.from({ length: props.count }, (_, i) => ({
    left: 4 + ((i * 37) % 92),
    top: 8 + ((i * 53) % 70),
    delay: ((i * 29) % 90) / 100,
    size: 16 + ((i * 7) % 3) * 6,
  })),
)
</script>

<template>
  <div v-if="!reducedMotion" class="world-cele" :class="`cele-${style}`" aria-hidden="true" data-testid="world-celebration" :data-reward="kind">
    <span
      v-for="(p, i) in pieces"
      :key="i"
      class="piece"
      :style="{ left: `${p.left}%`, top: `${p.top}%`, animationDelay: `${p.delay}s` }"
    >
      <RewardIcon :kind="kind" :size="p.size" />
    </span>
  </div>
</template>

<style scoped>
.world-cele {
  position: absolute;
  inset: 0;
  overflow: hidden;
  pointer-events: none;
  border-radius: inherit;
  z-index: -1;
}
.piece {
  position: absolute;
  opacity: 0;
  animation-duration: 1.8s;
  animation-timing-function: ease-out;
  animation-fill-mode: forwards;
}
.cele-rise .piece {
  animation-name: cele-rise;
}
.cele-fall .piece {
  animation-name: cele-fall;
}
.cele-spin .piece {
  animation-name: cele-spin;
}
.cele-twinkle .piece {
  animation-name: cele-twinkle;
}
.cele-roll .piece {
  animation-name: cele-roll;
}
.cele-swing .piece {
  animation-name: cele-swing;
}
.cele-grow .piece {
  animation-name: cele-grow;
  animation-timing-function: linear;
}
.cele-sail .piece {
  animation-name: cele-sail;
  animation-timing-function: linear;
}
.cele-flip .piece {
  animation-name: cele-flip;
  animation-timing-function: ease-in-out;
}
@keyframes cele-rise {
  0% { opacity: 0; transform: translateY(40px) scale(0.6); }
  25% { opacity: 0.9; }
  100% { opacity: 0; transform: translateY(-60px) scale(1); }
}
@keyframes cele-fall {
  0% { opacity: 0; transform: translateY(-50px) rotate(-30deg); }
  25% { opacity: 0.9; }
  100% { opacity: 0; transform: translateY(60px) rotate(40deg); }
}
@keyframes cele-spin {
  0% { opacity: 0; transform: scale(0.3) rotate(0deg); }
  30% { opacity: 0.9; }
  100% { opacity: 0; transform: scale(1.1) rotate(360deg); }
}
@keyframes cele-twinkle {
  0% { opacity: 0; transform: scale(0.2); }
  40% { opacity: 1; transform: scale(1.2); }
  70% { opacity: 0.7; transform: scale(0.9); }
  100% { opacity: 0; transform: scale(1); }
}
/* dice (cycle 24): thrown in from the left, tumbling, a little bounce as they land */
@keyframes cele-roll {
  0% { opacity: 0; transform: translate(-70px, -30px) rotate(-200deg); }
  25% { opacity: 0.95; }
  60% { transform: translate(0, 6px) rotate(0deg); }
  75% { transform: translate(6px, -6px) rotate(20deg); }
  100% { opacity: 0; transform: translate(10px, 0) rotate(0deg); }
}
/* compasses (cycle 27): appear, swing like a needle finding north, settle and fade */
@keyframes cele-swing {
  0% { opacity: 0; transform: scale(0.6) rotate(-70deg); }
  20% { opacity: 0.95; transform: scale(1) rotate(45deg); }
  40% { transform: rotate(-25deg); }
  60% { transform: rotate(12deg); }
  80% { opacity: 0.8; transform: rotate(-4deg); }
  100% { opacity: 0; transform: rotate(0deg); }
}
/* snowflakes (cycle 28): exponential growth — the size doubles at every equal time step */
@keyframes cele-grow {
  0% { opacity: 0; transform: scale(0.25); }
  10% { opacity: 0.95; }
  25% { transform: scale(0.5); }
  50% { transform: scale(1); }
  75% { opacity: 0.9; transform: scale(2); }
  100% { opacity: 0; transform: scale(2) rotate(30deg); }
}
/* paper boats (cycle 29): along the arc y = −4·28·t(1 − t) over 60px, turned to the tangent
   (utils/rewards.ts sailKeyframes; a test keeps the two in step) */
@keyframes cele-sail {
  0% { opacity: 0; transform: translate(0px, 0px) rotate(-62deg); }
  25% { opacity: 0.95; transform: translate(15px, -21px) rotate(-43deg); }
  50% { transform: translate(30px, -28px) rotate(0deg); }
  75% { opacity: 0.9; transform: translate(45px, -21px) rotate(43deg); }
  100% { opacity: 0; transform: translate(60px, 0px) rotate(62deg); }
}
/* castle shields (cycle 30): half a turn per step, front (true) and back (false) in turn
   (utils/rewards.ts flipKeyframes; a test keeps the two in step) */
@keyframes cele-flip {
  0% { opacity: 0; transform: rotateY(0deg); }
  25% { opacity: 0.95; transform: rotateY(180deg); }
  50% { transform: rotateY(360deg); }
  75% { opacity: 0.9; transform: rotateY(540deg); }
  100% { opacity: 0; transform: rotateY(720deg); }
}
@media (prefers-reduced-motion: reduce) {
  .world-cele {
    display: none;
  }
}
</style>
