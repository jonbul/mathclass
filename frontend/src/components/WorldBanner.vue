<script setup lang="ts">
import type { MapScene } from '@/utils/worlds'
import { gearPath, slicePath } from '@/utils/scenery'

/**
 * Header banner of a world (cycle 9): a small landscape strip that says where you are before the
 * path starts. Original inline SVG, colours from CSS custom properties, decorative (aria-hidden).
 */
defineProps<{ scene: MapScene }>()
const PIZZA = Array.from({ length: 6 }, (_, k) => slicePath(k, 6, 15))
const GEAR = gearPath(10, 15, 11)
const GEAR_SMALL = gearPath(7, 9, 6.5)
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
.ln.k { stroke: var(--sf); }
.ln.grid { stroke: var(--grid); }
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
:root[data-theme='dark'] .bn-generic { --bsky: #18163a; }
</style>
