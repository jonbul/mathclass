<script setup lang="ts">
import { computed } from 'vue'
import type { MapScene } from '@/utils/worlds'
import type { PlanetState } from '@/utils/planets'
import { reducedMotion } from '@/utils/motion'

/**
 * One world drawn as a small planet (cycle 34): original SVG art made of simple shapes, coloured by
 * the world's map theme (--w-* variables from the parent's `theme-<name>` class) with a motif from
 * its map scene (meadow fields, river, bakery icing, function-city graph, castle tiles…). A
 * progress ring around it shows stars earned / max. Purely decorative (aria-hidden): the parent
 * link says everything in words. The current planet gets a small moon on an orbit and the player's
 * rocket in its top-right corner (outside the ring); neither moves when motion is reduced.
 */
const props = withDefaults(defineProps<{ scene: MapScene; state: PlanetState; percent: number; rocket?: boolean }>(), { rocket: false })

const R = 34
const C = 60
/** Rings drawn around the planet (back half behind the sphere, front half over it). */
const ringed = computed(() => ['observatory', 'fairground', 'summit', 'generic', 'market'].includes(props.scene))
const orbit = computed(() => props.state === 'current' && !reducedMotion.value)
const ring = computed(() => Math.max(0, Math.min(100, Math.round(props.percent))))
</script>

<template>
  <svg class="planet-art" :class="[`pa-${state}`]" viewBox="0 0 120 120" width="120" height="120" aria-hidden="true" focusable="false">
    <!-- progress ring: track + stars earned / max -->
    <circle class="pa-track" :cx="C" :cy="C" r="54" />
    <circle
      v-if="ring > 0"
      class="pa-progress"
      :cx="C"
      :cy="C"
      r="54"
      pathLength="100"
      :stroke-dasharray="`${ring} 100`"
      transform="rotate(-90 60 60)"
      data-testid="planet-progress"
    />
    <!-- back half of the ring -->
    <path v-if="ringed" class="pa-ring" d="M 14 62 A 46 12 -12 0 1 106 58" />
    <!-- the sphere -->
    <circle class="pa-body" :cx="C" :cy="C" :r="R" />
    <g class="pa-motif">
      <template v-if="scene === 'meadow'">
        <path class="pa-soft" d="M 30 52 q 8 -10 20 -6 q 10 4 6 12 q -10 6 -22 2 z" />
        <path class="pa-soft" d="M 62 72 q 12 -8 22 0 q 4 8 -6 12 q -12 2 -16 -12 z" />
        <circle class="pa-dot" cx="72" cy="44" r="3" />
        <circle class="pa-dot" cx="80" cy="52" r="2.5" />
        <circle class="pa-dot" cx="44" cy="78" r="2.5" />
      </template>
      <template v-else-if="scene === 'river'">
        <path class="pa-water" d="M 28 54 q 8 -6 16 0 t 16 0 t 16 0 t 16 0 v 10 q -8 6 -16 0 t -16 0 t -16 0 t -16 0 z" />
        <rect class="pa-dark" x="52" y="50" width="4" height="18" rx="1" />
        <rect class="pa-dark" x="64" y="50" width="4" height="18" rx="1" />
      </template>
      <template v-else-if="scene === 'orchard'">
        <circle v-for="p in [[44, 44], [60, 40], [76, 44], [40, 60], [56, 58], [72, 58], [84, 62], [48, 76], [64, 76], [76, 74]]" :key="`${p[0]}-${p[1]}`" class="pa-soft" :cx="p[0]" :cy="p[1]" r="4.5" />
      </template>
      <template v-else-if="scene === 'bakery'">
        <path class="pa-soft" d="M 27 52 a 34 34 0 0 1 66 0 q -4 8 -8 0 q -4 10 -9 1 q -5 9 -10 0 q -5 9 -10 0 q -5 9 -10 1 q -5 9 -9 -1 q -5 8 -10 -1 z" />
        <circle class="pa-dot" cx="48" cy="40" r="2" />
        <circle class="pa-dot" cx="66" cy="36" r="2" />
        <circle class="pa-dot" cx="76" cy="46" r="2" />
      </template>
      <template v-else-if="scene === 'market'">
        <path class="pa-soft" d="M 30 46 h 60 v 6 h -60 z" />
        <path class="pa-soft" d="M 27 62 h 66 v 6 h -66 z" />
        <path class="pa-soft" d="M 34 78 h 52 v 5 h -52 z" />
      </template>
      <template v-else-if="scene === 'mountain'">
        <path class="pa-dark" d="M 30 74 l 16 -24 l 10 14 l 12 -20 l 22 30 z" />
        <path class="pa-snow" d="M 64 50 l 4 -6 l 5 7 l -4 -2 z" />
        <path class="pa-water" d="M 28 76 h 64 a 34 34 0 0 1 -64 0 z" />
      </template>
      <template v-else-if="scene === 'workshop'">
        <circle class="pa-soft" cx="60" cy="60" r="13" />
        <circle class="pa-body" cx="60" cy="60" r="5" />
        <rect v-for="a in [0, 45, 90, 135, 180, 225, 270, 315]" :key="a" class="pa-soft" x="57" y="42" width="6" height="7" rx="1" :transform="`rotate(${a} 60 60)`" />
      </template>
      <template v-else-if="scene === 'builder'">
        <path class="pa-line" d="M 26 48 h 68 M 26 60 h 68 M 26 72 h 68 M 48 26 v 68 M 60 26 v 68 M 72 26 v 68" />
        <path class="pa-soft" d="M 50 70 l 10 -18 l 10 18 z" />
      </template>
      <template v-else-if="scene === 'city'">
        <path class="pa-line pa-thick" d="M 28 70 q 16 -2 24 -14 t 30 -18" />
        <rect class="pa-soft" x="40" y="72" width="7" height="14" />
        <rect class="pa-soft" x="51" y="66" width="7" height="22" />
        <rect class="pa-soft" x="62" y="70" width="7" height="18" />
        <rect class="pa-soft" x="73" y="62" width="7" height="22" />
      </template>
      <template v-else-if="scene === 'coast'">
        <path class="pa-water" d="M 26 64 q 6 -4 12 0 t 12 0 t 12 0 t 12 0 t 12 0 t 10 0 v 4 a 34 34 0 0 1 -68 0 z" />
        <rect class="pa-snow" x="62" y="40" width="6" height="22" />
        <path class="pa-soft" d="M 60 40 h 10 l -5 -6 z" />
      </template>
      <template v-else-if="scene === 'observatory'">
        <circle class="pa-dark" cx="46" cy="48" r="6" />
        <circle class="pa-dark" cx="72" cy="72" r="8" />
        <circle class="pa-soft" cx="70" cy="44" r="3" />
      </template>
      <template v-else-if="scene === 'fairground'">
        <path class="pa-soft" d="M 34 40 l 8 -6 l 46 46 l -6 8 z" />
        <path class="pa-soft" d="M 28 58 l 6 -8 l 40 40 l -8 6 z" />
        <rect class="pa-snow" x="62" y="38" width="10" height="10" rx="2" transform="rotate(15 67 43)" />
      </template>
      <template v-else-if="scene === 'harbour'">
        <path class="pa-water" d="M 27 66 h 66 a 34 34 0 0 1 -66 0 z" />
        <path class="pa-soft" d="M 60 36 l 4 10 l 10 4 l -10 4 l -4 10 l -4 -10 l -10 -4 l 10 -4 z" />
      </template>
      <template v-else-if="scene === 'summit'">
        <path class="pa-dark" d="M 28 72 l 20 -26 l 12 14 l 14 -22 l 18 34 z" />
        <path class="pa-snow" d="M 70 44 l 4 -6 l 5 9 l -5 -2 z" />
        <path class="pa-line pa-thick" d="M 34 84 q 26 0 50 -18" />
      </template>
      <template v-else-if="scene === 'delta'">
        <path class="pa-water-line" d="M 60 28 v 18 l -14 16 l -10 16 M 60 46 l 12 14 l 6 18 M 46 62 l 6 22 M 72 60 l 12 10" />
      </template>
      <template v-else-if="scene === 'castle'">
        <rect v-for="p in [[42, 52], [54, 52], [66, 52], [48, 64], [60, 64], [72, 64], [42, 76], [54, 76], [66, 76]]" :key="`${p[0]}-${p[1]}`" class="pa-soft" :x="p[0]" :y="p[1]" width="9" height="9" rx="1" />
        <path class="pa-dark" d="M 44 46 v -8 h 4 v 4 h 4 v -4 h 4 v 4 h 4 v -4 h 4 v 4 h 4 v -4 h 4 v 8 z" />
      </template>
      <template v-else-if="scene === 'mine'">
        <path class="pa-line pa-thick" d="M 38 62 l 6 -3 l 7 17 l 9 -34 h 24" />
        <path class="pa-soft" d="M 68 60 l 5 -8 l 5 8 l -5 14 z M 79 66 l 3 -5 l 3 5 l -3 9 z" />
      </template>
      <template v-else-if="scene === 'gliders'">
        <path class="pa-line pa-thick" d="M 32 74 Q 46 36 58 60 T 86 50" />
        <path class="pa-soft" d="M 62 40 L 88 28 L 78 52 L 72 43 z" />
      </template>
      <template v-else>
        <circle class="pa-dark" cx="48" cy="50" r="6" />
        <circle class="pa-dark" cx="70" cy="68" r="7" />
        <circle class="pa-dark" cx="54" cy="76" r="3.5" />
      </template>
    </g>
    <!-- light from the top left, shade to the bottom right -->
    <circle class="pa-shine" cx="48" cy="46" r="9" />
    <path class="pa-shade" d="M 86 46 A 34 34 0 0 1 46 92 A 30 30 0 0 0 86 46 z" />
    <!-- front half of the ring -->
    <path v-if="ringed" class="pa-ring" d="M 106 58 A 46 12 -12 0 1 14 62" />
    <!-- the player's rocket, flying on towards the next planet -->
    <g v-if="rocket" class="pa-rocket" data-testid="planet-rocket">
      <g transform="translate(104 16) rotate(45)">
        <path class="rk-flame" d="M -4 11 L 0 20 L 4 11 Z" />
        <path class="rk-body" d="M 0 -13 C 6 -7 6 4 5 11 L -5 11 C -6 4 -6 -7 0 -13 Z" />
        <circle class="rk-window" cx="0" cy="-2" r="2.6" />
        <path class="rk-fin" d="M -5 5 L -9 12 L -5 11 Z M 5 5 L 9 12 L 5 11 Z" />
      </g>
    </g>
    <g v-if="orbit" class="pa-orbit" data-testid="planet-orbit">
      <circle class="pa-moon" cx="60" cy="12" r="5" />
    </g>
  </svg>
</template>

<style scoped>
.planet-art {
  display: block;
  width: 100%;
  max-width: 120px;
  height: auto;
  overflow: visible;
}
.pa-track {
  fill: none;
  stroke: var(--w-soft);
  stroke-width: 6;
}
.pa-progress {
  fill: none;
  stroke: var(--c-yellow);
  stroke-width: 6;
  stroke-linecap: round;
}
.pa-body {
  fill: var(--w-node);
}
.pa-soft {
  fill: var(--w-soft);
  opacity: 0.85;
}
.pa-dot {
  fill: var(--w-shadow);
  opacity: 0.6;
}
.pa-dark {
  fill: var(--w-shadow);
  opacity: 0.55;
}
.pa-snow {
  fill: #fff;
  opacity: 0.9;
}
.pa-water {
  fill: #7cc4f0;
  opacity: 0.75;
}
.pa-water-line {
  fill: none;
  stroke: #9ad6f5;
  stroke-width: 3.5;
  stroke-linecap: round;
  stroke-linejoin: round;
  opacity: 0.85;
}
.pa-line {
  fill: none;
  stroke: var(--w-soft);
  stroke-width: 1.5;
  opacity: 0.6;
}
.pa-line.pa-thick {
  stroke-width: 3.5;
  stroke-linecap: round;
  opacity: 0.9;
}
.pa-ring {
  fill: none;
  stroke: var(--w-main);
  stroke-width: 4;
  stroke-linecap: round;
  opacity: 0.85;
}
.pa-shine {
  fill: #fff;
  opacity: 0.22;
}
.pa-shade {
  fill: #000;
  opacity: 0.16;
}
.pa-moon {
  fill: var(--c-yellow);
  stroke: var(--c-card);
  stroke-width: 2;
}
/* Locked: dim and colourless (the lock and the words say it too, never colour alone). */
.pa-locked {
  filter: grayscale(1);
  opacity: 0.45;
}
.pa-current {
  filter: drop-shadow(0 0 8px color-mix(in srgb, var(--c-yellow) 75%, transparent));
}
.rk-body {
  fill: #f4f2ff;
  stroke: #2a2160;
  stroke-width: 1.2;
}
.rk-window {
  fill: #4ab3ff;
  stroke: #2a2160;
  stroke-width: 1;
}
.rk-fin {
  fill: #ff5c75;
}
.rk-flame {
  fill: #ffc61a;
}
/* The moon orbits and the rocket bobs only when motion is welcome (no moon at all when reduced). */
@media (prefers-reduced-motion: no-preference) {
  .pa-orbit {
    transform-origin: 60px 60px;
    animation: pa-orbit 9s linear infinite;
  }
  .pa-rocket {
    animation: pa-bob 2.4s ease-in-out infinite alternate;
  }
}
@keyframes pa-bob {
  to {
    transform: translate(1.5px, -2px);
  }
}
@keyframes pa-orbit {
  to {
    transform: rotate(360deg);
  }
}
</style>
