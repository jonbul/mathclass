<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Locale } from '@/api/types'
import { figureModel } from '@/utils/figure'
import { describeFigure } from '@/utils/speech'

/**
 * A question's figure (cycle 10): rectangle, triangle, circle, angles, cuboid, L-shape or (cycle 13)
 * a coordinate graph drawn as
 * SVG from the API's `figure` JSON (utils/figure.ts does the geometry). Colours come from CSS
 * classes and theme tokens (light / dark), never inline styles. One `role="img"` with a full
 * spoken description; the drawing's own texts are hidden from screen readers. Unknown or broken
 * figures render nothing.
 */
const props = withDefaults(defineProps<{ figure?: unknown; locale?: Locale; size?: 'md' | 'sm' }>(), {
  locale: undefined,
  size: 'md',
})
const { locale: uiLocale } = useI18n()
const loc = computed(() => props.locale ?? (uiLocale.value as Locale))
const model = computed(() => figureModel(props.figure, loc.value))
/** Text alternative in the figure's language (cycle 20: utils/speech `describeFigure`). */
const label = computed(() => (model.value ? describeFigure(props.figure, loc.value) : ''))
</script>

<template>
  <figure v-if="model" class="fig" :class="[`fig-${size}`, `fig-${model.type}`]" data-testid="figure" :data-type="model.type">
    <svg
      class="fig-svg"
      :viewBox="model.viewBox"
      :width="model.width"
      :height="model.height"
      role="img"
      :aria-label="label"
      focusable="false"
      preserveAspectRatio="xMidYMid meet"
    >
      <path v-for="(p, i) in model.paths" :key="`p${i}`" :d="p.d" :class="p.cls" />
      <text
        v-for="(l, i) in model.labels"
        :key="`t${i}`"
        :x="l.x"
        :y="l.y"
        :text-anchor="l.anchor"
        dominant-baseline="central"
        :class="l.cls"
        aria-hidden="true"
      >{{ l.text }}</text>
    </svg>
  </figure>
</template>

<style scoped>
.fig {
  margin: 0.5rem auto 0.25rem;
  display: flex;
  justify-content: center;
  max-width: 100%;
  /* figure palette: light */
  --fig-ink: var(--c-ink);
  --fig-fill: var(--c-card);
  --fig-area: color-mix(in srgb, var(--c-primary) 22%, var(--c-card));
  --fig-bold: var(--c-primary);
  --fig-face-top: color-mix(in srgb, var(--c-primary) 10%, var(--c-card));
  --fig-face-side: color-mix(in srgb, var(--c-primary) 26%, var(--c-card));
  --fig-face-front: color-mix(in srgb, var(--c-primary) 16%, var(--c-card));
  --fig-arc: var(--c-ink-soft);
  --fig-x: var(--c-pink-ink);
  --fig-mark: var(--c-ink);
  /* graphs (cycle 13) */
  --fig-plot: var(--c-card);
  --fig-grid: color-mix(in srgb, var(--c-ink) 13%, var(--c-card));
  --fig-curve: var(--c-primary);
  --fig-tangent: var(--c-pink-ink);
  --fig-pt: var(--c-ink);
}
:root[data-theme='dark'] .fig {
  --fig-fill: color-mix(in srgb, var(--c-card) 85%, #fff);
  --fig-area: color-mix(in srgb, var(--c-primary) 40%, var(--c-card));
  --fig-face-top: color-mix(in srgb, var(--c-primary) 22%, var(--c-card));
  --fig-face-side: color-mix(in srgb, var(--c-primary) 45%, var(--c-card));
  --fig-face-front: color-mix(in srgb, var(--c-primary) 32%, var(--c-card));
  --fig-x: var(--c-pink);
  --fig-plot: color-mix(in srgb, var(--c-card) 92%, #fff);
  --fig-grid: color-mix(in srgb, var(--c-ink) 18%, var(--c-card));
  --fig-curve: color-mix(in srgb, var(--c-primary) 70%, #fff);
  --fig-tangent: var(--c-pink);
}
.fig-svg {
  display: block;
  max-width: 100%;
  height: auto;
  overflow: visible;
}
.fig-sm .fig-svg {
  max-width: min(100%, 240px);
}
.fill {
  fill: var(--fig-fill);
}
.fill.area {
  fill: var(--fig-area);
}
.face-top {
  fill: var(--fig-face-top);
}
.face-side {
  fill: var(--fig-face-side);
}
.face-front {
  fill: var(--fig-face-front);
}
.line,
.arc,
.mark {
  fill: none;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.line {
  stroke: var(--fig-ink);
  stroke-width: 2.5;
}
.line.bold {
  stroke: var(--fig-bold);
  stroke-width: 5;
}
.line.thin {
  stroke-width: 1.8;
}
.line.dash {
  stroke-dasharray: 6 5;
}
.mark {
  stroke: var(--fig-mark);
  stroke-width: 1.8;
}
.arc {
  stroke: var(--fig-arc);
  stroke-width: 2;
}
.arc-x {
  stroke: var(--fig-x);
  stroke-width: 3;
}
.dot {
  fill: var(--fig-ink);
}
.lbl {
  fill: var(--fig-ink);
  font: 800 14px var(--font-num);
  paint-order: stroke;
  stroke: var(--c-card);
  stroke-width: 4px;
  stroke-linejoin: round;
}
.plot {
  fill: var(--fig-plot);
}
.grid {
  fill: none;
  stroke: var(--fig-grid);
  stroke-width: 1;
}
.axis,
.tick {
  fill: none;
  stroke: var(--fig-ink);
  stroke-width: 1.8;
  stroke-linecap: round;
}
.tick {
  stroke-width: 1.5;
}
.arrow {
  fill: var(--fig-ink);
}
.curve,
.tangent {
  fill: none;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.curve {
  stroke: var(--fig-curve);
  stroke-width: 3.5;
}
.tangent {
  stroke: var(--fig-tangent);
  stroke-width: 2.5;
  stroke-dasharray: 8 6;
}
.pt {
  fill: var(--fig-pt);
  stroke: var(--c-card);
  stroke-width: 2;
}
.lbl-tick {
  font-size: 12px;
  font-weight: 700;
  stroke: var(--fig-plot);
}
/* plate behind a tick number (cycle 14): the curve never runs through a number */
.tick-bg {
  fill: var(--fig-plot);
  fill-opacity: 0.9;
}
.lbl-axis {
  font-style: italic;
  font-size: 15px;
}
.lbl-x {
  fill: var(--fig-x);
  font-style: italic;
  font-size: 16px;
  font-weight: 900;
}
</style>
