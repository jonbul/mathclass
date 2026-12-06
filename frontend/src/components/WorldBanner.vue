<script setup lang="ts">
import type { MapScene } from '@/utils/worlds'
import { slicePath } from '@/utils/scenery'

/**
 * Header banner of a world (cycle 9): a small landscape strip that says where you are before the
 * path starts. Original inline SVG, colours from CSS custom properties, decorative (aria-hidden).
 */
defineProps<{ scene: MapScene }>()
const PIZZA = Array.from({ length: 6 }, (_, k) => slicePath(k, 6, 15))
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
:root[data-theme='dark'] .bn-generic { --bsky: #18163a; }
</style>
