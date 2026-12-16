<script setup lang="ts">
import { computed } from 'vue'
import { badgeArt, badgeNumber } from '@/utils/badges'

/**
 * The SPA's own badge artwork: a medallion with an emblem per family and an optional number on a
 * ribbon. Pure SVG presentation attributes + CSS classes (CSP-safe, no external assets). Locked
 * badges are drawn in grey via the `locked` class. Decorative: the caller provides the text.
 */
const props = withDefaults(
  defineProps<{ icon?: string; badgeKey?: string; category?: string; earned?: boolean; size?: number }>(),
  { icon: '', badgeKey: '', category: '', earned: true, size: 64 },
)

const art = computed(() => badgeArt(props.icon, props.category))
const num = computed(() => badgeNumber(props.badgeKey))
</script>

<template>
  <svg
    class="badge-icon"
    :class="[`art-${art}`, { locked: !earned }]"
    viewBox="0 0 64 64"
    :width="size"
    :height="size"
    aria-hidden="true"
    focusable="false"
  >
    <circle class="ring" cx="32" cy="32" r="30" />
    <circle class="face" cx="32" cy="32" r="24" />
    <path class="shine" d="M14 24a19 19 0 0 1 14-13" fill="none" stroke-width="3" stroke-linecap="round" />

    <g v-if="art === 'play'" class="emblem">
      <circle cx="32" cy="31" r="14" />
      <path d="M28 23.5v15l12-7.5z" class="face-fill" />
    </g>
    <g v-else-if="art === 'target'" class="emblem">
      <circle cx="32" cy="31" r="14" />
      <circle cx="32" cy="31" r="10" class="face-fill" />
      <circle cx="32" cy="31" r="6" />
      <circle cx="32" cy="31" r="2.2" class="face-fill" />
      <path d="M33 30l11-11M40 18.5h4.5V23" class="arrow" fill="none" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" />
    </g>
    <g v-else-if="art === 'sessions'" class="emblem">
      <rect x="24" y="16" width="22" height="18" rx="4" class="accent" />
      <rect x="18" y="22" width="24" height="20" rx="5" />
      <path d="M27 27v10l8-5z" class="face-fill" />
    </g>
    <g v-else-if="art === 'flame'" class="emblem">
      <path d="M32 13c6 8 12 12 10 23-1 7-6 11-10 11-6 0-11-4-11-11 0-6 4-9 6-14 1 5 3 7 5 8 1-5 1-11 0-17z" />
      <path d="M32 31c3 4 5 6 4 10-1 2-2 3-4 3s-4-1-4-4c0-3 2-5 4-9z" class="accent" />
    </g>
    <g v-else-if="art === 'star'" class="emblem">
      <polygon points="32,18 35.3,26.5 44.4,27 37.3,32.7 39.6,41.5 32,36.6 24.4,41.5 26.7,32.7 19.6,27 28.7,26.5" />
    </g>
    <g v-else-if="art === 'globe'" class="emblem">
      <circle cx="32" cy="31" r="13" />
      <g class="lines" fill="none" stroke-width="2">
        <ellipse cx="32" cy="31" rx="5.5" ry="13" />
        <path d="M19 31h26M21 24h22M21 38h22" />
      </g>
    </g>
    <g v-else-if="art === 'crown'" class="emblem">
      <path d="M19 40V23l7 7 6-11 6 11 7-7v17z" />
      <rect x="19" y="41" width="26" height="4" rx="2" />
      <circle cx="32" cy="33" r="2.6" class="accent" />
    </g>
    <g v-else-if="art === 'level'" class="emblem">
      <g class="lines" fill="none" stroke-width="5" stroke-linecap="round" stroke-linejoin="round">
        <path d="M22 39l10-9 10 9" />
        <path d="M22 29l10-9 10 9" />
      </g>
    </g>
    <g v-else-if="art === 'shortcut'" class="emblem">
      <!-- a jump arrow leaping over a block: skipping ahead -->
      <rect x="27" y="32" width="10" height="11" rx="2" class="accent" />
      <path d="M17 42c2-14 10-20 19-19" class="arc" fill="none" stroke-width="4.5" stroke-linecap="round" />
      <path d="M33 17l8 6-8 6z" />
      <rect x="17" y="43" width="30" height="3.5" rx="1.75" />
    </g>
    <g v-else-if="art === 'duel'" class="emblem">
      <!-- two pencils crossed like swords: a friendly maths duel -->
      <g class="lines" fill="none" stroke-width="5" stroke-linecap="round">
        <path d="M20 19l22 22" />
        <path d="M44 19L22 41" />
      </g>
      <circle cx="20" cy="19" r="3.2" class="accent" />
      <circle cx="44" cy="19" r="3.2" class="accent" />
    </g>
    <g v-else-if="art === 'trophy'" class="emblem">
      <path d="M23 16h18v8a9 9 0 0 1-18 0z" />
      <path d="M23 19h-4a4 4 0 0 0 4 6M41 19h4a4 4 0 0 1-4 6" class="arc" fill="none" stroke-width="2.6" />
      <rect x="29.5" y="32" width="5" height="6" />
      <rect x="23" y="38" width="18" height="4.5" rx="2" />
      <circle cx="32" cy="22" r="2.6" class="accent" />
    </g>
    <g v-else-if="art === 'calendar'" class="emblem">
      <!-- a calendar page with a tick: one challenge a day (cycle 14) -->
      <rect x="18" y="19" width="28" height="25" rx="4" />
      <rect x="18" y="19" width="28" height="7" rx="3" class="accent" />
      <rect x="23" y="15" width="3.5" height="8" rx="1.75" />
      <rect x="37.5" y="15" width="3.5" height="8" rx="1.75" />
      <path d="M25 35l5 4.5 9-10" class="lines" fill="none" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round" />
    </g>
    <g v-else-if="art === 'bug'" class="emblem">
      <!-- a friendly ladybug with a tick: a mistake fixed (cycle 16) -->
      <path d="M27 18l-3-4M37 18l3-4" class="lines" fill="none" stroke-width="2.4" stroke-linecap="round" />
      <circle cx="32" cy="21" r="5.5" class="head" />
      <ellipse cx="32" cy="33" rx="12" ry="12.5" />
      <circle cx="26" cy="29" r="2.4" class="accent" />
      <circle cx="38" cy="29" r="2.4" class="accent" />
      <circle cx="26.5" cy="38" r="2" class="accent" />
      <circle cx="37.5" cy="38" r="2" class="accent" />
      <path d="M27 33.5l3.6 3.4 6.4-7" class="tick" fill="none" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round" />
    </g>
    <g v-else-if="art === 'homework'" class="emblem">
      <!-- a notebook with a tick and a pencil: homework done (cycle 33) -->
      <rect x="19" y="15" width="24" height="30" rx="3.5" />
      <rect x="19" y="15" width="5" height="30" rx="2" class="accent" />
      <path d="M28 30l4 4 7-8" class="lines" fill="none" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round" />
      <path d="M41 42l6-14 3 1.3-6 14-3.6 1.6z" class="pencil" />
    </g>
    <g v-else class="emblem">
      <circle cx="32" cy="31" r="12" />
      <polygon
        points="32,23 34.4,28.5 40,29 35.7,32.8 37,38.5 32,35.6 27,38.5 28.3,32.8 24,29 29.6,28.5"
        class="face-fill"
      />
    </g>

    <g v-if="num" class="ribbon">
      <rect x="17" y="46" width="30" height="13" rx="6.5" />
      <text x="32" y="55.6" text-anchor="middle">{{ num }}</text>
    </g>
  </svg>
</template>

<style scoped>
.badge-icon {
  display: block;
  flex: none;
  --ring: #8a6a2e;
  --emblem: #b07a2a;
  --accent: #ffc61a;
  transition: transform 0.2s ease;
}
.ring {
  fill: var(--ring);
}
.face,
.face-fill {
  fill: #fff;
}
.shine {
  stroke: rgba(255, 255, 255, 0.55);
}
.emblem {
  fill: var(--emblem);
}
.emblem .lines {
  stroke: #fff;
}
.art-level .emblem .lines {
  stroke: var(--emblem);
}
.accent {
  fill: var(--accent);
}
.ribbon rect {
  fill: #1d1640;
}
.ribbon text {
  fill: #fff;
  font: 900 9.5px var(--font-num);
}
.arrow {
  stroke: #1d1640;
}
/* Dark theme: a softer face so the medallion does not glare on the night background. */
:root[data-theme='dark'] .face,
:root[data-theme='dark'] .face-fill {
  fill: #efeaff;
}
:root[data-theme='dark'] .locked {
  opacity: 0.55;
}
.art-play { --ring: #0fb5a6; --emblem: #0a7f75; }
.art-target { --ring: #ff4f8b; --emblem: #d81b60; }
.art-sessions { --ring: #5b3df5; --emblem: #4027c9; --accent: #a996ff; }
.art-flame { --ring: #ff8a1f; --emblem: #e8590c; --accent: #ffc61a; }
.art-star { --ring: #ffc61a; --emblem: #e0a100; }
.art-globe { --ring: #12a150; --emblem: #0b7a3b; }
.art-crown { --ring: #7a4cf5; --emblem: #e0a100; --accent: #ff4f8b; }
.art-level { --ring: #2f7de1; --emblem: #1d5fb8; }
.art-shortcut { --ring: #0fb5a6; --emblem: #5b3df5; --accent: #ffc61a; }
.art-shortcut .arc,
.art-trophy .arc {
  stroke: var(--emblem);
}
.art-duel { --ring: #ff4f8b; --emblem: #5b3df5; --accent: #ffc61a; }
.art-duel .emblem .lines {
  stroke: var(--emblem);
}
.art-calendar { --ring: #ff8a1f; --emblem: #5b3df5; --accent: #ff4f8b; }
.art-homework { --ring: #2f7de1; --emblem: #5b3df5; --accent: #ffc61a; }
.art-homework .pencil {
  fill: #ff8a1f;
}
.art-bug { --ring: #12a150; --emblem: #e5383b; --accent: #1d1640; }
.art-bug .head {
  fill: #1d1640;
}
.art-bug .emblem .lines {
  stroke: #1d1640;
}
.art-bug .tick {
  stroke: #fff;
}
.art-trophy { --ring: #ffc61a; --emblem: #d08b00; --accent: #fff4cc; }
.locked {
  filter: grayscale(1);
  opacity: 0.45;
}
</style>
