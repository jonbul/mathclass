<script setup lang="ts">
import type { MapScene } from '@/utils/worlds'
import { barFlags, compassRose, doublingTree, gearPath, growthTrail, matrixTiles, riemannStrips, vennLens, roadGraph, slicePath, starPath, tangentBridge, vectorArrow } from '@/utils/scenery'

/**
 * Header banner of a world (cycle 9): a small landscape strip that says where you are before the
 * path starts. Original inline SVG, colours from CSS custom properties, decorative (aria-hidden).
 */
defineProps<{ scene: MapScene }>()
const PIZZA = Array.from({ length: 6 }, (_, k) => slicePath(k, 6, 15))
const GEAR = gearPath(10, 15, 11)
const GEAR_SMALL = gearPath(7, 9, 6.5)
/** Function city (cycle 13): the road is the graph of y = x², its vertex on the ground. */
const BANNER_ROAD = roadGraph('parabola', 220, 40, 16)
/** Fairground (cycle 24): bunting flags of different lengths (a bar chart) and a pie-slice wheel. */
const BANNER_FLAGS = barFlags([10, 16, 7, 20, 12, 18, 9, 14, 22, 11, 15, 8], 360, 12).map((b) => ({ ...b, x: b.x + 200 }))
const FERRIS = Array.from({ length: 6 }, (_, k) => slicePath(k, 6, 20))
/** Harbour (cycle 27): a compass rose, a ship and the vector it sails along, a grid sea. */
const BANNER_ROSE = compassRose(17)
const BANNER_SHIP = vectorArrow(56, -14, 214, 50, 7)
const SEA_GRID = [
  ...Array.from({ length: 17 }, (_, k) => `M ${150 + k * 16} 50 V76`),
  ...[54, 62, 70].map((y) => `M150 ${y} H400`),
].join(' ')
/** Mountain observatory of growth (cycle 28): the y = 2^x trail up the slope, a doubling tree, stars ×1.5. */
const BANNER_TRAIL = growthTrail(5, 22, 1.4, 150, 70)
const BANNER_TREE = doublingTree(3, 11)
const BANNER_STARS = [1.8, 2.7, 4, 6].map((r, k) => starPath(r, 30 + k * 18, 30 - k * 5))
/** River delta of change (cycle 29): a bridge tangent to the curved bank, a field cut into strips under a curve. */
const BANNER_BRIDGE = tangentBridge(0.02, 14, 34, 24, 200, 52)
/** Castle of logic (cycle 30): Venn fountains in the courtyard, a matrix-tiled yard. */
const BANNER_VENN = vennLens(13, 8, 300, 58)
const BANNER_YARD = matrixTiles(2, 3, 9, 2)
const BANNER_STRIPS = riemannStrips(7, 70, (t) => 6 + 18 * Math.sin(Math.PI * (0.1 + 0.8 * t)), 20, 66)
</script>

<template>
  <svg
    class="banner"
    :class="`bn-${scene}`"
    viewBox="0 0 400 76"
    preserveAspectRatio="xMidYMax slice"
    aria-hidden="true"
    focusable="false"
    data-testid="world-banner"
  >
    <rect width="400" height="76" class="sky" />
    <g class="day-only">
      <circle cx="356" cy="20" r="11" class="sun" />
      <path d="M356 3v4M356 33v4M339 20h4M369 20h4M344 8l3 3M365 29l3 3M368 8l-3 3M347 29l-3 3" class="ln sun-ray" stroke-width="2.5" />
    </g>
    <g class="night-only">
      <path d="M362 9a11 11 0 1 0 8 19a9 9 0 0 1 -8 -19z" class="moon" />
      <circle cx="40" cy="14" r="1.6" class="star" />
      <circle cx="120" cy="8" r="1.2" class="star" />
      <circle cx="210" cy="16" r="1.5" class="star" />
      <circle cx="300" cy="10" r="1.2" class="star" />
      <circle cx="250" cy="28" r="1" class="star" />
    </g>

    <template v-if="scene === 'meadow'">
      <path d="M0 52 Q70 30 150 48 T300 44 T400 50 V76 H0z" class="b" />
      <path d="M0 62 Q90 46 190 60 T400 58 V76 H0z" class="a" />
      <g v-for="(n, i) in [1, 2, 3, 4]" :key="i" :transform="`translate(${70 + i * 60} 64)`">
        <ellipse v-for="j in n" :key="j" :cx="(j - (n + 1) / 2) * 11" cy="0" rx="5" ry="4" class="e" />
      </g>
      <g transform="translate(40 56)"><circle r="4" class="c" /><circle r="1.8" class="d" /></g>
      <g transform="translate(320 60)"><circle r="4" class="c" /><circle r="1.8" class="d" /></g>
    </template>

    <template v-else-if="scene === 'river'">
      <path d="M0 44 Q100 36 200 44 T400 42 V76 H0z" class="a" />
      <path d="M0 56 Q100 50 200 57 T400 55 V70 Q300 64 200 70 T0 68z" class="water" />
      <path d="M150 62 Q200 28 250 62" class="ln e" stroke-width="7" />
      <path d="M156 56 V64 M170 46 V64 M185 41 V64 M200 39 V64 M215 41 V64 M230 46 V64 M244 56 V64" class="ln f" stroke-width="2" />
      <path d="M60 58 h22 l-5 6 h-12z" class="f" />
      <path d="M71 58 V44 L82 57z" class="w" />
      <path d="M320 50 V38 M326 50 V34 M332 50 V40" class="ln a2" stroke-width="2.5" />
    </template>

    <template v-else-if="scene === 'orchard'">
      <rect y="46" width="400" height="30" class="b" />
      <path d="M0 56 H400 M0 64 H400 M0 72 H400" class="ln a" stroke-width="3" stroke-dasharray="1 7" />
      <g v-for="i in 6" :key="i" :transform="`translate(${i * 60 - 10} 40)`">
        <rect x="-2" y="0" width="4" height="9" class="f" />
        <circle cy="-3" r="10" class="a" />
        <circle cx="-4" cy="-5" r="2" class="c" />
        <circle cx="4" cy="-1" r="2" class="c" />
      </g>
    </template>

    <template v-else-if="scene === 'bakery'">
      <rect y="62" width="400" height="14" class="e" />
      <g v-for="(x, i) in [60, 150, 250, 340]" :key="i" :transform="`translate(${x} 62)`">
        <rect x="-26" y="-34" width="52" height="34" class="b" />
        <path d="M-30 -33 L0 -52 L30 -33z" :class="i % 2 ? 'a' : 'c'" />
        <path d="M-28 -24 h56 v5 q-7 5 -14 0 q-7 5 -14 0 q-7 5 -14 0 q-7 5 -14 0z" class="w" />
        <rect x="-6" y="-14" width="12" height="14" rx="6" class="f" />
        <rect x="-20" y="-14" width="9" height="8" rx="1" class="d lit" />
        <rect x="11" y="-14" width="9" height="8" rx="1" class="d lit" />
      </g>
      <g transform="translate(200 30)">
        <circle r="17" class="e" />
        <path v-for="(p, j) in PIZZA.slice(1)" :key="j" :d="p" class="d" />
        <circle cx="5" cy="4" r="2.4" class="c" />
        <circle cx="-5" cy="6" r="2.4" class="c" />
      </g>
    </template>

    <template v-else-if="scene === 'market'">
      <rect y="60" width="400" height="16" class="b" />
      <g v-for="(x, i) in [70, 330]" :key="i" :transform="`translate(${x} 60)`">
        <path d="M-30 -30 V0 M30 -30 V0" class="ln f" stroke-width="3" />
        <rect x="-32" y="-14" width="64" height="14" rx="2" class="e" />
        <path d="M-36 -30 L-30 -44 H30 L36 -30z" class="w" />
        <path d="M-30 -44 h12 l-3 14 h-15z M-6 -44 h12 l1 14 h-14z M18 -44 h12 l6 14 h-15z" class="c" />
        <circle cx="-14" cy="-17" r="5" class="d" />
        <circle cx="0" cy="-17" r="5" class="c" />
        <circle cx="14" cy="-17" r="5" class="a" />
      </g>
      <g transform="translate(200 62)">
        <path d="M-14 0 h28 l-5 -6 h-18z" class="f" />
        <rect x="-2" y="-40" width="4" height="36" class="f" />
        <g transform="rotate(-8 0 -40)">
          <rect x="-36" y="-42" width="72" height="5" rx="2.5" class="e" />
          <path d="M-46 -20 h22 a11 6 0 0 1 -22 0z M24 -20 h22 a11 6 0 0 1 -22 0z" class="d" />
          <path d="M-35 -38 l-9 18 M-35 -38 l9 18 M35 -38 l-9 18 M35 -38 l9 18" class="ln f" stroke-width="1.2" />
        </g>
      </g>
    </template>

    <template v-else-if="scene === 'mountain'">
      <path d="M0 48 L50 16 L80 34 L120 6 L170 48z" class="a" />
      <path d="M120 6 L108 20 L116 22 L122 16 L130 20z M50 16 L42 24 L50 26 L56 22z" class="w" />
      <path d="M220 48 L262 22 L300 48z" class="a2" />
      <rect y="48" width="400" height="28" class="water" />
      <path d="M0 48 q10 -5 20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0 t20 0" class="ln foam" stroke-width="2.5" />
      <g transform="translate(330 48)">
        <rect x="-14" y="-12" width="28" height="12" rx="2" class="e" />
        <rect x="-10" y="-22" width="20" height="10" rx="2" class="b" />
        <rect x="-6" y="-30" width="12" height="8" rx="2" class="e" />
      </g>
      <g transform="translate(90 64)"><path d="M-10 0 q8 -8 16 0 q-8 8 -16 0z M6 0 l6 -5 v10z" class="c" /></g>
      <g transform="translate(240 66)"><path d="M-10 0 q8 -8 16 0 q-8 8 -16 0z M6 0 l6 -5 v10z" class="d" /></g>
    </template>

    <template v-else-if="scene === 'workshop'">
      <!-- puzzle workshop: shelf of x-boxes, gears on the wall, a balanced scale on the floor -->
      <rect y="58" width="400" height="18" class="e" />
      <path d="M0 64 H400 M70 58 v6 M170 64 v12 M290 58 v6 M360 64 v12" class="ln f" stroke-width="1.5" />
      <rect x="18" y="30" width="96" height="4" rx="1" class="f" />
      <g v-for="(lbl, i) in ['x', '?', 'y']" :key="i" :transform="`translate(${34 + i * 32} 30)`">
        <rect x="-11" y="-20" width="22" height="20" rx="2" :class="i === 1 ? 'c' : 'e'" />
        <text x="0" y="-5" class="lbl">{{ lbl }}</text>
      </g>
      <g transform="translate(300 28)"><path :d="GEAR" class="a" /><circle r="5" class="w" /></g>
      <g transform="translate(324 46)"><path :d="GEAR_SMALL" class="d" /><circle r="3" class="w" /></g>
      <g transform="translate(200 58)">
        <path d="M-16 0 h32 l-5 -6 h-22z" class="f" />
        <rect x="-2" y="-40" width="4" height="36" class="f" />
        <rect x="-44" y="-44" width="88" height="5" rx="2.5" class="e" />
        <path d="M-5 -39 l5 -7 5 7z" class="d" />
        <path d="M-34 -41 l-9 18 M-34 -41 l9 18 M34 -41 l-9 18 M34 -41 l9 18" class="ln f" stroke-width="1.2" />
        <path d="M-46 -23 h24 a12 6 0 0 1 -24 0z M22 -23 h24 a12 6 0 0 1 -24 0z" class="d" />
        <rect x="-44" y="-36" width="13" height="13" rx="2" class="c" />
        <text x="-37.5" y="-26" class="lbl lbl-sm">x</text>
        <circle cx="-26" cy="-27" r="4" class="a" />
        <circle cx="27" cy="-27" r="4" class="a" />
        <circle cx="34" cy="-27" r="4" class="a" />
        <circle cx="41" cy="-27" r="4" class="a" />
      </g>
    </template>

    <template v-else-if="scene === 'builder'">
      <!-- builder's town on blueprint paper: shapes as buildings, a crane, a ruler on the ground -->
      <path d="M0 20 H400 M0 40 H400 M40 0 V58 M120 0 V58 M200 0 V58 M280 0 V58" class="ln grid" stroke-width="1" />
      <rect y="58" width="400" height="18" class="e" />
      <path d="M0 62 H400" class="ln d" stroke-width="5" />
      <path d="M10 60 v4 M30 60 v3 M50 60 v4 M70 60 v3 M90 60 v4 M110 60 v3 M130 60 v4 M150 60 v3 M170 60 v4 M190 60 v3 M210 60 v4 M230 60 v3 M250 60 v4 M270 60 v3 M290 60 v4 M310 60 v3 M330 60 v4 M350 60 v3 M370 60 v4 M390 60 v3" class="ln f" stroke-width="1" />
      <g transform="translate(64 58)">
        <rect x="-22" y="-30" width="44" height="30" class="b" />
        <path d="M-26 -29 L0 -48 L26 -29z" class="c" />
        <rect x="-6" y="-14" width="12" height="14" class="f" />
        <rect x="-17" y="-24" width="8" height="8" class="d lit" />
        <rect x="9" y="-24" width="8" height="8" class="d lit" />
      </g>
      <g transform="translate(150 58)">
        <rect x="-14" y="-46" width="28" height="46" class="a" />
        <path d="M-14 -46 l7 -6 h28 l-7 6z" class="w o6" />
        <path d="M14 -46 l7 -6 v46 l-7 6z" class="f o5" />
        <rect x="-8" y="-38" width="6" height="6" class="d lit" />
        <rect x="2" y="-38" width="6" height="6" class="d lit" />
        <rect x="-8" y="-24" width="6" height="6" class="d lit" />
        <rect x="2" y="-24" width="6" height="6" class="d lit" />
      </g>
      <g transform="translate(240 58)">
        <rect x="-22" y="-18" width="44" height="18" class="b" />
        <path d="M-22 -18 A22 22 0 0 1 22 -18z" class="d" />
        <rect x="-5" y="-12" width="10" height="12" class="f" />
      </g>
      <g transform="translate(330 58)">
        <path d="M-6 0 V-50 M2 0 V-50" class="ln d" stroke-width="3" />
        <path d="M-6 -8 L2 -16 M-6 -22 L2 -30 M-6 -36 L2 -44" class="ln d" stroke-width="1.5" />
        <path d="M-30 -50 H44" class="ln d" stroke-width="3.5" />
        <rect x="-32" y="-55" width="9" height="9" class="f" />
        <path d="M34 -50 V-28" class="ln k" stroke-width="1" />
        <path d="M27 -28 h14 l-7 -10z" class="c" />
      </g>
    </template>

    <template v-else-if="scene === 'city'">
      <!-- function city: a skyline on a coordinate grid, a road shaped like a parabola, an f(x) sign -->
      <path d="M0 18 H400 M0 38 H400 M50 0 V58 M150 0 V58 M250 0 V58 M350 0 V58" class="ln grid" stroke-width="1" />
      <g transform="translate(0 58)">
        <rect x="14" y="-34" width="26" height="34" class="a" />
        <rect x="44" y="-50" width="22" height="50" class="b" />
        <rect x="70" y="-26" width="30" height="26" class="a" />
        <rect x="272" y="-44" width="24" height="44" class="b" />
        <rect x="300" y="-30" width="28" height="30" class="a" />
        <path d="M20 -28 h5 v5 h-5z M30 -28 h5 v5 h-5z M20 -16 h5 v5 h-5z M30 -16 h5 v5 h-5z M50 -44 h4 v5 h-4z M57 -44 h4 v5 h-4z M50 -32 h4 v5 h-4z M57 -32 h4 v5 h-4z M50 -20 h4 v5 h-4z M57 -20 h4 v5 h-4z M76 -20 h5 v5 h-5z M88 -20 h5 v5 h-5z M278 -38 h4 v5 h-4z M286 -38 h4 v5 h-4z M278 -26 h4 v5 h-4z M286 -26 h4 v5 h-4z M306 -24 h5 v5 h-5z M317 -24 h5 v5 h-5z" class="d lit" />
      </g>
      <rect y="58" width="400" height="18" class="e" />
      <g transform="translate(200 38)">
        <path :d="BANNER_ROAD" class="ln e" stroke-width="9" />
        <path :d="BANNER_ROAD" class="ln d" stroke-width="1.6" stroke-dasharray="5 5" />
      </g>
      <path d="M0 67 H400" class="ln d" stroke-width="1.6" stroke-dasharray="10 8" />
      <g transform="translate(360 58)">
        <rect x="-2" y="-22" width="4" height="22" class="f" />
        <rect x="-20" y="-42" width="40" height="22" rx="5" class="c" />
        <text x="0" y="-26.5" class="lbl lbl-sm">f(x)</text>
      </g>
    </template>

    <template v-else-if="scene === 'coast'">
      <!-- lighthouse coast: a lighthouse whose beam makes an angle, the sea, a sailboat -->
      <path d="M0 50 Q60 42 120 52 L170 76 H0z" class="b" />
      <path d="M120 52 Q240 48 400 50 V76 H150z" class="water" />
      <path d="M180 58 q10 -4 20 0 t20 0 M260 64 q10 -4 20 0 t20 0 M330 56 q10 -4 20 0 t20 0" class="ln foam" stroke-width="2" />
      <g transform="translate(62 50)">
        <path d="M-2 -38 L120 -60 L120 -22 Z" class="d beam" />
        <path d="M40 -45.5 A 42 42 0 0 1 40 -31.5" class="ln f" stroke-width="1.5" />
        <text x="54" y="-34" class="lbl lbl-dark">θ</text>
        <path d="M-11 0 L-7 -32 H5 L9 0z" class="w" />
        <path d="M-10 -8 h18 l-0.8 -8 h-16.4z M-8.4 -22 h14.8 l-0.6 -6 h-13.6z" class="c" />
        <rect x="-7" y="-41" width="12" height="9" class="d lit" />
        <path d="M-9 -41 h16 l-8 -9z" class="f" />
      </g>
      <g transform="translate(300 56)">
        <path d="M-20 4 h40 l-6 8 h-28z" class="f" />
        <path d="M0 3 V-28" class="ln f" stroke-width="2" />
        <path d="M2 -27 L20 1 H2z" class="w" />
        <path d="M-2 -22 L-15 1 H-2z" class="c" />
      </g>
      <path d="M220 20 q5 -6 10 0 q5 -6 10 0 M250 30 q4 -5 8 0 q4 -5 8 0" class="ln f" stroke-width="2" />
    </template>

    <template v-else-if="scene === 'observatory'">
      <!-- space observatory: a dome with its telescope, a planet on an elliptic orbit, a comet -->
      <circle cx="30" cy="12" r="1.6" class="d" />
      <circle cx="170" cy="22" r="1.3" class="d" />
      <circle cx="250" cy="8" r="1.5" class="d" />
      <path d="M0 62 Q100 50 200 60 T400 58 V76 H0z" class="b" />
      <g transform="translate(86 60)">
        <rect x="-28" y="-14" width="56" height="14" class="e" />
        <path d="M-30 -13 A30 30 0 0 1 30 -13z" class="a" />
        <path d="M-4 -42 L4 -42 L5 -13 H-5z" class="f" />
        <path d="M2 -34 L26 -54" class="ln a" stroke-width="7" />
        <path d="M-20 -9 h6 v5 h-6z M14 -9 h6 v5 h-6z" class="d lit" />
      </g>
      <g transform="translate(300 34) rotate(-14)">
        <path d="M-58 0 A58 18 0 1 0 58 0 A58 18 0 1 0 -58 0Z" class="ln f" stroke-width="1.5" stroke-dasharray="4 5" />
        <circle r="10" class="d" />
        <circle cx="58" cy="0" r="6" class="c" />
        <circle cx="-40" cy="13" r="4" class="a" />
      </g>
      <path d="M150 40 Q176 36 200 14" class="ln d" stroke-width="5" />
      <path d="M150 40 Q176 36 200 14" class="ln w" stroke-width="1.5" />
      <circle cx="200" cy="14" r="4" class="w" />
    </template>

    <template v-else-if="scene === 'fairground'">
      <!-- carnival of chance (cycle 24): bar-chart bunting, a pie-chart Ferris wheel, a tent, dice -->
      <path d="M0 60 Q100 50 200 58 T400 56 V76 H0z" class="b" />
      <path d="M0 8 Q100 22 200 10 T400 12" class="ln f" stroke-width="1.5" />
      <rect v-for="(b, i) in BANNER_FLAGS" :key="`f${i}`" :x="b.x" :y="b.y" :width="b.w" :height="b.h" rx="1" :class="['c', 'a', 'd'][i % 3]" />
      <g transform="translate(80 38)">
        <path d="M-14 22 L0 0 L14 22" class="ln f" stroke-width="3" />
        <path v-for="(sl, i) in FERRIS" :key="`w${i}`" :d="sl" :class="['c', 'd', 'a', 'w', 'e', 'b'][i]" />
        <circle r="3" class="f" />
      </g>
      <g transform="translate(230 60)">
        <path d="M-30 0 L-22 -24 L0 -38 L22 -24 L30 0z" class="w" />
        <path d="M-22 -24 L0 -38 L-9 0 H-30z M0 -38 L9 0 H20 L22 -24z" class="c" />
        <path d="M-6 0 L0 -16 L6 0z" class="f" />
        <path d="M0 -38 V-48" class="ln f" stroke-width="2" />
        <path d="M0 -48 l11 3 -11 3z" class="d" />
      </g>
      <g transform="translate(318 62) rotate(-10)">
        <rect x="-9" y="-18" width="18" height="18" rx="4" class="w" />
        <circle cx="-4" cy="-13" r="1.9" class="f" />
        <circle cx="0" cy="-9" r="1.9" class="f" />
        <circle cx="4" cy="-5" r="1.9" class="f" />
      </g>
      <g transform="translate(150 30)">
        <path d="M0 8 Q-2 20 2 32" class="ln f" stroke-width="1" />
        <ellipse cx="0" cy="0" rx="7" ry="9" class="c" />
        <path d="M10 10 Q12 20 8 30" class="ln f" stroke-width="1" />
        <ellipse cx="11" cy="2" rx="7" ry="9" class="a" />
      </g>
    </template>

    <template v-else-if="scene === 'harbour'">
      <!-- harbour of navigation (cycle 27): a quay with a beacon whose beams are straight lines, a
           grid sea, a ship and the vector it sails along, a compass rose -->
      <path d="M0 52 H140 L150 76 H0z" class="e" />
      <path d="M0 52 H140" class="ln f" stroke-width="2" />
      <path d="M140 50 Q270 46 400 50 V76 H146z" class="water" />
      <path :d="SEA_GRID" class="ln grid" stroke-width="1" />
      <g transform="translate(40 52)">
        <path d="M0 -40 L110 -64 M0 -40 L110 -18" class="ln d beam-line" stroke-width="2.5" />
        <path d="M-10 0 L-7 -34 H5 L8 0z" class="w" />
        <path d="M-9 -8 h16 l-0.7 -8 h-14.6z M-8 -22 h14 l-0.5 -6 h-13z" class="a" />
        <rect x="-7" y="-43" width="12" height="9" class="d lit" />
        <path d="M-9 -43 h16 l-8 -9z" class="f" />
      </g>
      <g transform="translate(100 50)">
        <rect x="-14" y="-12" width="12" height="10" rx="1" class="c" />
        <rect x="0" y="-12" width="12" height="10" rx="1" class="a" />
        <rect x="-7" y="-23" width="12" height="10" rx="1" class="d" />
      </g>
      <path :d="BANNER_SHIP.shaft" class="ln c" stroke-width="2.5" stroke-dasharray="5 4" />
      <path :d="BANNER_SHIP.head" class="c" />
      <g transform="translate(214 52)">
        <path d="M-22 0 h40 l-6 10 h-28z" class="f" />
        <rect x="-15" y="-9" width="22" height="9" rx="1.5" class="w" />
        <path d="M-11 -6 h4 v3 h-4z M-4 -6 h4 v3 h-4z M3 -6 h3 v3 h-3z" class="d lit" />
        <rect x="-4" y="-18" width="6" height="9" rx="1" class="c" />
      </g>
      <g transform="translate(318 30)">
        <circle r="19" class="w" />
        <circle r="19" class="ln k" stroke-width="1.5" />
        <path :d="BANNER_ROSE.minor" class="a" />
        <path :d="BANNER_ROSE.main" class="f" />
        <path :d="BANNER_ROSE.north" class="c" />
        <circle r="2" class="d" />
      </g>
    </template>

    <template v-else-if="scene === 'summit'">
      <!-- mountain observatory of growth (cycle 28): snowy peaks and a glacier melting by halves, a
           trail that climbs like y = 2^x with a flag at every doubling, a doubling tree, stars that
           grow in a geometric sequence, the observatory dome on the summit -->
      <path d="M120 76 L200 30 L236 50 L290 8 L400 70 V76z" class="e" />
      <path d="M290 8 L304 20 L296 22 L290 18 L282 24 L276 18z M200 30 L210 36 L203 38 L196 34z" class="w" />
      <g>
        <rect x="318" y="50" width="14" height="16" rx="1.5" class="b" />
        <rect x="333" y="58" width="14" height="8" rx="1.5" class="b" />
        <rect x="348" y="62" width="14" height="4" rx="1.5" class="b" />
        <rect x="363" y="64" width="14" height="2" rx="1" class="b" />
      </g>
      <path d="M0 66 Q100 58 200 66 T400 68 V76 H0z" class="a" />
      <path :d="BANNER_TRAIL.d" class="ln c" stroke-width="2.5" stroke-dasharray="5 3" />
      <circle v-for="(f, j) in BANNER_TRAIL.flags.slice(0, 5)" :key="j" :cx="f[0]" :cy="f[1]" r="2" class="d" />
      <g :transform="`translate(${BANNER_TRAIL.flags[5][0]} ${BANNER_TRAIL.flags[5][1]})`">
        <path d="M0 0 V-11" class="ln k" stroke-width="1.6" />
        <path d="M0 -11 l8 2.5 -8 2.5z" class="c" />
      </g>
      <g transform="translate(290 8)">
        <path d="M-9 0 a9 9 0 0 1 18 0z" class="b" />
        <path d="M-1 -9 h2.5 v9 h-2.5z" class="f" />
        <path d="M1 -6 L12 -14" class="ln k" stroke-width="2.2" />
      </g>
      <g transform="translate(70 68)">
        <path :d="BANNER_TREE.d" class="ln k" stroke-width="2" />
        <circle v-for="(t, j) in BANNER_TREE.tips" :key="j" :cx="t[0]" :cy="t[1]" r="3.4" class="a2" />
      </g>
      <path v-for="(st, j) in BANNER_STARS" :key="j" :d="st" class="d" />
    </template>

    <template v-else-if="scene === 'delta'">
      <!-- river delta of change (cycle 29): channels fanning out to the sea, a plank bridge tangent to
           the curved bank, a field under a curve cut into strips, a reservoir filling, a paper boat
           on its dashed best route -->
      <path d="M0 60 Q120 50 200 58 T400 56 V76 H0z" class="b" />
      <path d="M150 76 Q190 60 200 40 Q210 60 250 76z M120 76 Q170 66 196 50 M280 76 Q230 66 204 50" class="water" />
      <path d="M120 76 Q170 66 196 50 M280 76 Q230 66 204 50" class="ln foam" stroke-width="3" />
      <path :d="BANNER_BRIDGE.bank" class="ln a" stroke-width="4" />
      <path :d="`M ${BANNER_BRIDGE.bridge[0][0]} ${BANNER_BRIDGE.bridge[0][1]} L ${BANNER_BRIDGE.bridge[1][0]} ${BANNER_BRIDGE.bridge[1][1]}`" class="ln c" stroke-width="3.5" />
      <circle :cx="BANNER_BRIDGE.touch[0]" :cy="BANNER_BRIDGE.touch[1]" r="2.4" class="d" />
      <rect v-for="(r, j) in BANNER_STRIPS" :key="j" :x="r.x" :y="r.y" :width="r.w - 1" :height="r.h" :class="j % 2 ? 'a' : 'a2'" />
      <g transform="translate(330 40)">
        <rect x="0" y="0" width="34" height="30" rx="3" class="w" />
        <rect x="2" y="14" width="30" height="14" class="water" />
        <rect x="0" y="0" width="34" height="30" rx="3" class="ln k" stroke-width="2" />
        <path d="M-10 6 h10" class="ln k" stroke-width="3" />
      </g>
      <path d="M262 70 L312 46" class="ln k o5" stroke-width="1.5" stroke-dasharray="3 3" />
      <g transform="translate(284 60)">
        <path d="M-8 2 h16 l-3 4 h-10z" class="a" />
        <path d="M0 -10 v11 h-8z" class="w" />
        <path d="M1 -8 l6 9 h-6z" class="d" />
      </g>
    </template>

    <template v-else-if="scene === 'castle'">
      <!-- castle of logic (cycle 30): a castle on a hill with battlements and a lit gate lamp, a
           courtyard tiled as a matrix between brackets, two fountains overlapping like a Venn
           diagram, pennants on the towers -->
      <path d="M0 58 Q100 44 200 54 T400 52 V76 H0z" class="b" />
      <path d="M0 68 Q120 58 240 66 T400 64 V76 H0z" class="a" />
      <path d="M150 54 V30 h-6 V18 h6 v4 h6 v-4 h6 v4 h6 v-4 h6 V30 h-6 V54z" class="e" />
      <path d="M180 54 V34 h40 V54z M180 34 v-6 h6 v6 h4 v-6 h6 v6 h4 v-6 h6 v6 h4 v-6 h6 v6 h4 v-6 h6 v6" class="e" />
      <path d="M222 54 V30 h-6 V18 h6 v4 h6 v-4 h6 v4 h6 v-4 h6 V30 h-6 V54z" class="e" />
      <path d="M192 54 V44 A8 8 0 0 1 208 44 V54z" class="f" />
      <circle cx="200" cy="32" r="3.5" class="d" />
      <path d="M162 18 V6 M234 18 V6" class="ln k" stroke-width="1.5" />
      <path d="M162 6 l10 3 -10 3z M234 6 l10 3 -10 3z" class="c" />
      <g transform="translate(80 58)">
        <rect v-for="tl in BANNER_YARD.tiles" :key="`${tl.r}${tl.c}`" :x="tl.x" :y="tl.y" :width="tl.w" :height="tl.h" :class="tl.r === tl.c ? 'a' : 'w'" />
        <path :d="BANNER_YARD.brackets" class="ln k" stroke-width="2" />
      </g>
      <circle :cx="BANNER_VENN.a[0]" :cy="BANNER_VENN.a[1]" r="13" class="water o6" />
      <circle :cx="BANNER_VENN.b[0]" :cy="BANNER_VENN.b[1]" r="13" class="water o6" />
      <path :d="BANNER_VENN.lens" class="water" />
      <circle :cx="BANNER_VENN.a[0]" :cy="BANNER_VENN.a[1]" r="13" class="ln e" stroke-width="2" />
      <circle :cx="BANNER_VENN.b[0]" :cy="BANNER_VENN.b[1]" r="13" class="ln e" stroke-width="2" />
      <path d="M300 58 V42 M300 42 Q295 42 293 48 M300 42 Q305 42 307 48" class="ln foam" stroke-width="1.6" />
    </template>

    <template v-else-if="scene === 'mine'">
      <!-- mine of roots (cycle 46): a hill with a timbered tunnel, rails with two carts carrying x
           and x², crystals under a root sign, a lamp on its post -->
      <path d="M0 58 Q70 30 150 44 T290 40 T400 50 V76 H0z" class="b" />
      <path d="M0 68 Q120 60 240 66 T400 64 V76 H0z" class="e" />
      <path d="M60 66 V46 A17 17 0 0 1 94 46 V66z" class="f" />
      <path d="M60 66 V44 M94 66 V44 M55 43 H99" class="ln c" stroke-width="4.5" />
      <path d="M62 68 H262" class="ln k" stroke-width="2" />
      <path d="M80 68 v3 M110 68 v3 M140 68 v3 M170 68 v3 M200 68 v3 M230 68 v3" class="ln k" stroke-width="2" />
      <rect x="128" y="36" width="16" height="14" rx="2" class="d" />
      <path d="M118 48 H154 L149 62 H123z" class="c" />
      <circle cx="128" cy="64" r="4" class="f" />
      <circle cx="144" cy="64" r="4" class="f" />
      <rect x="192" y="32" width="18" height="18" rx="2" class="d" />
      <path d="M183 48 H219 L214 62 H188z" class="c" />
      <circle cx="193" cy="64" r="4" class="f" />
      <circle cx="209" cy="64" r="4" class="f" />
      <path d="M286 64 L281 48 L288 36 L295 48 L292 64z" class="water" />
      <path d="M300 64 L298 52 L305 42 L312 52 L310 64z" class="water o6" />
      <path d="M262 50 L268 47 L275 62 L279 22 H322" class="ln k" stroke-width="3" />
      <path d="M352 64 V24 H368" class="ln c" stroke-width="3" />
      <path d="M368 24 V30" class="ln k" stroke-width="1.5" />
      <circle cx="368" cy="38" r="12" class="d o6" />
      <path d="M363 32 H373 L375 45 H361z" class="d" />
      <path d="M362 30 H374 V33 H362z M360 45 H376 V48 H360z" class="f" />
    </template>
    <template v-else-if="scene === 'gliders'">
      <!-- glider valley (cycle 48): hills like a curve with its maximum and its minimum, a field
           between two curves, a wall the curve never touches, gliders with their dashed trails -->
      <path d="M0 62 C40 62 60 26 104 26 S170 64 214 64 S280 34 324 34 S380 50 400 46 V76 H0z" class="b" />
      <path d="M0 62 C40 62 60 26 104 26 S170 64 214 64 S280 34 324 34 S380 50 400 46" class="ln c" stroke-width="3" />
      <path d="M104 26 V8 L120 13 L104 18" class="ln k" stroke-width="2" />
      <path d="M104 8 L120 13 L104 18z" class="d" />
      <circle cx="214" cy="58" r="5.5" class="d" />
      <path d="M262 74 Q288 48 316 74 Q290 66 262 74z" class="a" />
      <path d="M364 6 V76" class="ln k" stroke-width="2.4" stroke-dasharray="6 5" />
      <path d="M150 24 Q176 4 206 20" class="ln k" stroke-width="1.8" stroke-dasharray="4 5" />
      <path d="M204 14 L230 10 L214 28 L212 20z" class="f" />
      <path d="M24 30 Q40 14 58 22" class="ln k" stroke-width="1.8" stroke-dasharray="4 5" />
      <path d="M56 16 L78 12 L65 27 L63 21z" class="water" />
    </template>

    <template v-else>
      <path d="M0 56 Q80 30 170 52 T400 48 V76 H0z" class="b" />
      <path d="M0 66 Q120 50 230 64 T400 62 V76 H0z" class="a" />
      <path d="M90 14 Q92 22 100 24 Q92 26 90 34 Q88 26 80 24 Q88 22 90 14z" class="d" />
      <path d="M260 20 Q261 25 266 26 Q261 27 260 32 Q259 27 254 26 Q259 25 260 20z" class="d" />
    </template>
  </svg>
</template>

<style scoped>
.banner {
  display: block;
  width: 100%;
  height: 76px;
}
.ln {
  fill: none;
  stroke-linecap: round;
}
.sky { fill: var(--bsky); }
.a { fill: var(--sa); }
.a2 { fill: var(--sb); stroke: var(--sa); }
.b { fill: var(--sb); }
.c { fill: var(--sc); }
.d { fill: var(--sd); }
.e { fill: var(--se); }
.f { fill: var(--sf); }
.w { fill: var(--sw); }
.ln.e { stroke: var(--se); }
.ln.f { stroke: var(--sf); }
.ln.a { stroke: var(--sa); }
.ln.a2 { stroke: var(--sa); }
.water { fill: var(--water); }
.ln.d { stroke: var(--sd); }
.ln.c { stroke: var(--sc); }
.ln.k { stroke: var(--sf); }
.ln.grid { stroke: var(--grid); }
.ln.w { stroke: var(--sw); }
.beam { opacity: 0.45; }
.lbl-dark { fill: var(--sf); font-size: 12px; }
.o5 { opacity: 0.5; }
.o6 { opacity: 0.6; }
.lbl {
  fill: #ffffff;
  text-anchor: middle;
  font: italic 900 13px var(--font-num);
}
.lbl-sm {
  font-size: 10px;
}
.foam { stroke: var(--foam); }
.sun { fill: #ffd23f; }
.sun-ray { stroke: #ffc61a; }
.moon { fill: #fff3c4; }
.star { fill: #fff6c8; }
.night-only {
  display: none;
}
:root[data-theme='dark'] .banner .night-only {
  display: inline;
}
:root[data-theme='dark'] .banner .day-only {
  display: none;
}
:root[data-theme='dark'] .banner .lit {
  fill: #ffd95a;
}

.banner {
  --sw: #ffffff;
  --foam: rgba(255, 255, 255, 0.85);
  --water: #7cc8f0;
}
.bn-meadow { --bsky: #dff3ff; --sa: #5fbf5a; --sb: #9ad97a; --sc: #ff7aa8; --sd: #ffd23f; --se: #c9c3d8; --sf: #9a93b2; }
.bn-river { --bsky: #def4ff; --sa: #4fb36d; --sb: #8fd6a0; --sc: #ff8a3d; --sd: #ffd23f; --se: #c79a62; --sf: #8d6436; }
.bn-orchard { --bsky: #fff4d6; --sa: #3fa45b; --sb: #e7dc8e; --sc: #ff5a4f; --sd: #ffb02e; --se: #b98652; --sf: #8a5a2b; }
.bn-bakery { --bsky: #ffe9f0; --sa: #51b8a8; --sb: #ffe7c2; --sc: #ff6b6b; --sd: #ffc94a; --se: #d9a066; --sf: #9a6232; }
.bn-market { --bsky: #e3f7ec; --sa: #3fa45b; --sb: #ffd9a8; --sc: #ff5470; --sd: #ffc226; --se: #c48c58; --sf: #7d5530; }
.bn-mountain { --bsky: #dcecff; --sa: #8b93b8; --sb: #b9c0dd; --sc: #ff7a59; --sd: #ffc94a; --se: #f2b880; --sf: #7a5a3a; --water: #5fb2e8; }
.bn-workshop { --bsky: #fbeedd; --sa: #6c8cd5; --sb: #f3dcb4; --sc: #ff7a59; --sd: #ffc94a; --se: #c8915a; --sf: #7a5232; }
.bn-builder { --bsky: #e3f1fd; --sa: #5aa9e6; --sb: #ffffff; --sc: #ff6b4a; --sd: #ffc226; --se: #c9d6e6; --sf: #44506a; --grid: rgba(40, 110, 190, 0.18); }
.bn-city { --bsky: #efeafd; --sa: #7a6fd0; --sb: #b9b2e6; --sc: #e0344f; --sd: #ffc226; --se: #6e6a80; --sf: #4a4560; --grid: rgba(90, 70, 160, 0.14); }
.bn-coast { --bsky: #def2fc; --sa: #3fa45b; --sb: #efdcae; --sc: #e8434f; --sd: #ffc226; --se: #9aa3b5; --sf: #555a70; --water: #7cc8f0; }
.bn-observatory { --bsky: #e6e6fb; --sa: #5b5fd6; --sb: #c9cbf2; --sc: #ff7a59; --sd: #ffc226; --se: #a9add6; --sf: #44477a; }
.bn-fairground { --bsky: #ffeaf5; --sa: #2fa3e0; --sb: #8fe0b0; --sc: #e8336f; --sd: #ffc226; --se: #c99a6a; --sf: #6a4a7a; }
.bn-harbour { --bsky: #e2f2fc; --sa: #2f7fc1; --sb: #a9d8f2; --sc: #e8434f; --sd: #ffc226; --se: #b8c2cf; --sf: #2c4f8f; --water: #8fd0f2; --grid: rgba(255, 255, 255, 0.55); }
.bn-summit { --bsky: #fdeee4; --sa: #3f9a5c; --sb: #cdeaf7; --sc: #c4572a; --sd: #ffc226; --se: #a9a2b8; --sf: #4b3d5e; }
.bn-delta { --bsky: #eef7e6; --sa: #3f8f4a; --sb: #e6dcae; --sc: #d0602c; --sd: #ffc94a; --se: #b6ab8a; --sf: #3e4a1a; --water: #8fd2ea; }
.bn-castle { --bsky: #e8eef6; --sa: #4f9a5a; --sb: #cfd8c4; --sc: #c4473f; --sd: #ffc94a; --se: #b7b0a4; --sf: #3c4658; --water: #8fcdef; --foam: #4aa3d6; }
.bn-mine { --bsky: #fbeedd; --sa: #6a8f4a; --sb: #ecd3b0; --sc: #a8662f; --sd: #ffc94a; --se: #c9ab88; --sf: #4a3420; --water: #8fd6e6; }
.bn-gliders { --bsky: #e2f1f6; --sa: #6aa85a; --sb: #cfe3d4; --sc: #2f7d86; --sd: #ffc94a; --se: #a9b9b2; --sf: #1f4a55; --water: #f2a65a; }
.bn-generic { --bsky: var(--w-soft); --sa: var(--w-main); --sb: var(--w-soft); --sd: var(--c-yellow); }
.bn-generic .b { fill: color-mix(in srgb, var(--w-main) 35%, var(--c-card)); }

:root[data-theme='dark'] .banner {
  --sw: #dcd8f5;
  --foam: rgba(220, 230, 255, 0.55);
  --water: #1b4f80;
}
:root[data-theme='dark'] .bn-meadow { --bsky: #18163a; --sa: #2f7a4a; --sb: #3e8f57; --sc: #c45a88; --sd: #d9b23a; --se: #5d587e; --sf: #423d63; }
:root[data-theme='dark'] .bn-river { --bsky: #141a3c; --sa: #2c7a4a; --sb: #2f6b4a; --sc: #d9772f; --se: #7a5c3c; --sf: #5a4028; }
:root[data-theme='dark'] .bn-orchard { --bsky: #1d1838; --sa: #2a7341; --sb: #4d4a2e; --sc: #e0574d; --se: #7a5636; --sf: #5a3d22; }
:root[data-theme='dark'] .bn-bakery { --bsky: #221636; --sa: #2f7f74; --sb: #5a4636; --sc: #c9545a; --sd: #ffcf5a; --se: #8a6440; --sf: #5e4026; }
:root[data-theme='dark'] .bn-market { --bsky: #15203a; --sa: #2a7341; --sb: #5a4630; --sc: #d9465f; --se: #7a5636; --sf: #4e3620; }
:root[data-theme='dark'] .bn-mountain { --bsky: #121a3c; --sa: #4a4f7a; --sb: #5d6390; --sc: #e06a4a; --sd: #e0b040; --se: #9a7250; --sf: #5a4028; --water: #13335c; }
:root[data-theme='dark'] .bn-workshop { --bsky: #221a2e; --sa: #5a74b8; --sb: #6a5238; --sc: #d9643f; --sd: #e0b040; --se: #6a4e34; --sf: #3e2a18; }
:root[data-theme='dark'] .bn-builder { --bsky: #0f2240; --sa: #3d7fbf; --sb: #2c4d78; --sc: #e0603f; --sd: #e0b040; --se: #1e3558; --sf: #8792ad; --grid: rgba(120, 180, 255, 0.16); }
:root[data-theme='dark'] .bn-city { --bsky: #17152b; --sa: #4b4490; --sb: #3a3566; --sc: #c8304a; --sd: #e0b040; --se: #3a3652; --sf: #9a95b8; --grid: rgba(200, 190, 255, 0.1); }
:root[data-theme='dark'] .bn-coast { --bsky: #101a36; --sa: #2c7a4a; --sb: #5a4e34; --sc: #c8384a; --sd: #ffd95a; --se: #5d6378; --sf: #a3abc6; --water: #1b4f80; }
:root[data-theme='dark'] .bn-observatory { --bsky: #0b0c28; --sa: #6a6fe0; --sb: #2b2d5c; --sc: #e06a4a; --sd: #ffd95a; --se: #3a3d80; --sf: #a3a8e0; }
:root[data-theme='dark'] .bn-fairground { --bsky: #1e0f24; --sa: #2a86c0; --sb: #2f6b50; --sc: #d0305f; --sd: #ffd95a; --se: #8a6a4a; --sf: #c8a8e0; }
:root[data-theme='dark'] .bn-delta { --bsky: #101a12; --sa: #4f8f3a; --sb: #3d4a26; --sc: #e08a4c; --sd: #e6c14a; --se: #5a6650; --sf: #cfe39a; --water: #1d4f6e; }
:root[data-theme='dark'] .bn-castle { --bsky: #101626; --sa: #3f8a50; --sb: #2c3a30; --sc: #d0605a; --sd: #ffd95a; --se: #5a5a66; --sf: #b9c6dc; --water: #1f5a86; --foam: rgba(150, 210, 255, 0.6); }
:root[data-theme='dark'] .bn-mine { --bsky: #1c140e; --sa: #5a7f3e; --sb: #46331f; --sc: #b87a42; --sd: #ffd95a; --se: #5e4a36; --sf: #e6cba8; --water: #2a7f96; }
:root[data-theme='dark'] .bn-gliders { --bsky: #0f1d24; --sa: #4c8a48; --sb: #24404a; --sc: #63bcc7; --sd: #ffd95a; --se: #4a5f66; --sf: #c4e6ec; --water: #e08a3c; }
:root[data-theme='dark'] .bn-harbour { --bsky: #0c1630; --sa: #4d93d6; --sb: #1d4a72; --sc: #d0404c; --sd: #ffd95a; --se: #3c4a62; --sf: #a9c2ee; --water: #1b4f80; --grid: rgba(150, 200, 255, 0.18); }
:root[data-theme='dark'] .bn-summit { --bsky: #1a1226; --sa: #3f8a58; --sb: #2b5878; --sc: #e07a4c; --sd: #ffd95a; --se: #4a4460; --sf: #c9b8e6; }
:root[data-theme='dark'] .banner .beam { opacity: 0.7; }
:root[data-theme='dark'] .banner .beam-line { stroke: #ffe680; }
:root[data-theme='dark'] .bn-generic { --bsky: #18163a; }
</style>
