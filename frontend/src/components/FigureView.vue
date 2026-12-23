<script setup lang="ts">
import { computed, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Locale } from '@/api/types'
import { figureModel } from '@/utils/figure'
import { describeFigure } from '@/utils/figureSpeech'
import { PRIME_CHARS } from '@/utils/speech'

/**
 * A question's figure (cycle 10): rectangle, triangle, circle, angles, cuboid, L-shape, (cycle 13)
 * a coordinate graph (cycle 26: also a transformations grid with a triangle and mirror lines),
 * (cycle 24) a bar chart / pictogram, pie chart or data table, (cycle 26) an analogue clock or
 * euro coins and notes, drawn as
 * SVG from the API's `figure` JSON (utils/figure.ts does the geometry). Colours come from CSS
 * classes and theme tokens (light / dark), never inline styles. One `role="img"` with a full
 * spoken description; the drawing's own texts are hidden from screen readers. Unknown or broken
 * figures render nothing.
 */
const props = withDefaults(
  defineProps<{
    figure?: unknown
    locale?: Locale
    size?: 'md' | 'sm'
    /** One of several small graphs (cycle 48), with its letter. */
    mini?: string
    /** Printable worksheets (cycle 38): black on white, grey fills, in either theme. */
    paper?: boolean
  }>(),
  { locale: undefined, size: 'md', mini: '', paper: false },
)
const { locale: uiLocale, t } = useI18n()
const loc = computed(() => props.locale ?? (uiLocale.value as Locale))
const model = computed(() => figureModel(props.figure, loc.value, !!props.mini, props.paper))
/** Text alternative in the figure's language (cycle 20: utils/speech `describeFigure`). */
const label = computed(() => {
  if (!model.value) return ''
  const name = props.mini ? `${t('figure.graphNamed', { name: props.mini }, { locale: loc.value })}: ` : ''
  return name + describeFigure(props.figure, loc.value)
})
/** Unique ids for the pictogram clip paths (several figures can be on one page). */
const uid = `fig${useId()}`.replace(/[^\w-]/g, '')
const partGlyphs = computed(() => model.value?.glyph?.items.filter((g) => g.frac < 1) ?? [])
/** A message in the figure's language (table headers). */
const tl = (key: string, params: Record<string, unknown> = {}) => t(key, params, { locale: loc.value })
/** Id of the visually hidden data table (bar charts and pictograms): the figure is described by it. */
/** A label with a prime (A′): set in the prime font (some fallbacks draw ′ as an acute accent). */
const hasPrime = (s: string) => PRIME_CHARS.test(s)
/** Names of the rows of Ruffini's table, for screen readers. */
const RUFFINI_ROWS = ['figure.ruffiniCoefficients', 'figure.ruffiniProducts', 'figure.ruffiniSums']
const dataId = computed(() => (model.value?.data ? `${uid}-data` : undefined))
</script>

<template>
  <figure v-if="model" class="fig" :class="[`fig-${size}`, `fig-${model.type}`, { 'fig-paper': paper, 'fig-mini': mini }]" data-testid="figure" :data-type="model.type">
    <!-- a frequency table (cycle 24) is a real table: screen readers move through its cells -->
    <table v-if="model.table" class="fig-table">
      <caption class="sr-only">{{ label }}</caption>
      <thead>
        <tr>
          <th scope="col">{{ tl('figure.tableCategory') }}</th>
          <th scope="col">{{ tl('figure.tableFrequency') }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="(r, i) in model.table.rows" :key="`r${i}`">
          <th scope="row" class="fig-cat">
            {{ r[0] }}
            <span v-if="model.table.names?.[i]" class="fig-cap">{{ model.table.names[i] }}</span>
          </th>
          <td>{{ r[1] }}</td>
        </tr>
      </tbody>
    </table>
    <!-- small graphs to choose from (cycle 48), each one a drawing with its own description -->
    <div v-else-if="model.graphs" class="fig-graph-set" role="group" :aria-label="tl('figure.graphs')">
      <div v-for="g in model.graphs" :key="g.name" class="fig-graph-cell">
        <span class="fig-graph-name" aria-hidden="true">{{ g.name }}</span>
        <FigureView :figure="g.figure" :locale="locale" :paper="paper" :mini="g.name" />
      </div>
    </div>
    <!-- Ruffini's table (cycle 46): a real table with a (hidden) name for every row -->
    <table v-else-if="model.ruffini" class="fig-ruffini">
      <caption class="sr-only">{{ label }}</caption>
      <tbody>
        <tr v-for="(row, r) in model.ruffini.rows" :key="r">
          <th scope="row">
            <span class="sr-only">{{ tl(RUFFINI_ROWS[r]) }}</span>
            <span v-if="r === 1" aria-hidden="true">{{ model.ruffini.root }}</span>
          </th>
          <td v-for="(cell, c) in row" :key="c" :class="{ asked: cell === '?', rest: r === 2 && c === row.length - 1 && cell }">{{ cell }}</td>
        </tr>
      </tbody>
    </table>
    <svg
      v-else
      class="fig-svg"
      :viewBox="model.viewBox"
      :width="model.width"
      :height="model.height"
      role="img"
      :aria-label="label"
      :aria-describedby="dataId"
      focusable="false"
      preserveAspectRatio="xMidYMid meet"
    >
      <path v-for="(p, i) in model.paths" :key="`p${i}`" :d="p.d" :class="p.cls" />
      <!-- Venn diagram (cycle 30): shaded regions (inside some circles, outside the others: clip
           paths and a mask), filled and hatched so they never rely on colour alone; outlines on top -->
      <template v-if="model.venn">
        <defs>
          <clipPath v-for="(c, i) in model.venn.circles" :id="`${uid}-vc${i}`" :key="`vc${i}`">
            <circle :cx="c.cx" :cy="c.cy" :r="c.r" />
          </clipPath>
          <mask v-for="(sh, k) in model.venn.shaded" :id="`${uid}-vm${k}`" :key="`vm${k}`" maskUnits="userSpaceOnUse" :x="model.venn.box[0]" :y="model.venn.box[1]" :width="model.venn.box[2]" :height="model.venn.box[3]">
            <rect :x="model.venn.box[0]" :y="model.venn.box[1]" :width="model.venn.box[2]" :height="model.venn.box[3]" fill="white" />
            <circle v-for="i in sh.outside" :key="i" :cx="model.venn.circles[i].cx" :cy="model.venn.circles[i].cy" :r="model.venn.circles[i].r" fill="black" />
          </mask>
          <pattern :id="`${uid}-hatch`" patternUnits="userSpaceOnUse" width="7" height="7" patternTransform="rotate(45)">
            <path d="M0 0 V7" class="venn-hatch" />
          </pattern>
        </defs>
        <g v-for="(sh, k) in model.venn.shaded" :key="`vs${k}`" class="venn-shaded" :data-region="sh.key">
          <component :is="'g'" v-bind="sh.inside[0] !== undefined ? { 'clip-path': `url(#${uid}-vc${sh.inside[0]})` } : {}">
            <component :is="'g'" v-bind="sh.inside[1] !== undefined ? { 'clip-path': `url(#${uid}-vc${sh.inside[1]})` } : {}">
              <component :is="'g'" v-bind="sh.inside[2] !== undefined ? { 'clip-path': `url(#${uid}-vc${sh.inside[2]})` } : {}">
                <g :mask="`url(#${uid}-vm${k})`">
                  <rect :x="model.venn.box[0]" :y="model.venn.box[1]" :width="model.venn.box[2]" :height="model.venn.box[3]" class="venn-shade" />
                  <rect :x="model.venn.box[0]" :y="model.venn.box[1]" :width="model.venn.box[2]" :height="model.venn.box[3]" :fill="`url(#${uid}-hatch)`" />
                </g>
              </component>
            </component>
          </component>
        </g>
        <path v-for="(d, i) in model.venn.outlines" :key="`vo${i}`" :d="d" :class="i === 0 ? 'line thin' : 'line'" />
      </template>
      <!-- pictogram glyphs (cycle 24): a part-glyph keeps only its left part (clip) -->
      <template v-if="model.glyph">
        <defs>
          <clipPath v-for="(g, i) in partGlyphs" :id="`${uid}-g${i}`" :key="`c${i}`">
            <rect :x="g.x - model.glyph.pitch / 2" :y="g.y - model.glyph.pitch / 2" :width="model.glyph.pitch * g.frac" :height="model.glyph.pitch" />
          </clipPath>
        </defs>
        <text
          v-for="(g, i) in model.glyph.items"
          :key="`g${i}`"
          :x="g.x"
          :y="g.y"
          text-anchor="middle"
          dominant-baseline="central"
          class="glyph-t"
          :font-size="model.glyph.size"
          :clip-path="g.frac < 1 ? `url(#${uid}-g${partGlyphs.indexOf(g)})` : undefined"
          aria-hidden="true"
        >{{ model.glyph.text }}</text>
      </template>
      <text
        v-for="(l, i) in model.labels"
        :key="`t${i}`"
        :x="l.x"
        :y="l.y"
        :text-anchor="l.anchor"
        dominant-baseline="central"
        :class="[l.cls, { 'lbl-prime': hasPrime(l.text) }]"
        aria-hidden="true"
      >{{ l.text }}</text>
    </svg>
    <!-- the drawn values as a table for screen readers (WCAG 1.1.1); the drawing stays as it is -->
    <table v-if="model.data && dataId" :id="dataId" class="sr-only" data-testid="figure-data">
      <caption>{{ tl('figure.dataCaption') }}</caption>
      <thead>
        <tr>
          <th scope="col">{{ tl('figure.tableCategory') }}</th>
          <th scope="col">{{ tl('figure.tableValue') }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="(r, i) in model.data.rows" :key="`d${i}`">
          <th scope="row">{{ r.name ? `${r.label} ${r.name}` : r.label }}</th>
          <td>{{ r.count != null ? `${r.count} × ${model.data.glyph} = ${r.value}` : r.value }}</td>
        </tr>
      </tbody>
    </table>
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
  --fig-shade: color-mix(in srgb, var(--c-primary) 60%, var(--c-card));
  --fig-tangent: var(--c-pink-ink);
  --fig-pt: var(--c-ink);
  /* vector arrows (cycle 27) */
  --fig-vec: var(--c-pink-ink);
  /* transformations triangle (cycle 26) */
  --fig-shape: color-mix(in srgb, var(--c-primary) 22%, transparent);
  /* statistics (cycle 24): bars, pictogram symbols and pie sectors. Every sector is also named on
     the drawing (label + leader line), so no information depends on colour alone. */
  --fig-bar: color-mix(in srgb, var(--c-primary) 70%, var(--c-card));
  --fig-s0: #6c8cff;
  --fig-s1: #ffb547;
  --fig-s2: #3cc48a;
  --fig-s3: #ff7a8a;
  --fig-s4: #b48cff;
  --fig-s5: #4cc9e0;
  --fig-s6: #e6d24a;
  --fig-s7: #c9a27a;
  /* euro coins and notes (cycle 26): metal and paper colours, the same in both themes (real
     objects); dark text on them */
  --fig-coin-edge: #3b3022;
  --fig-coin-cu: #cf8a5c;
  --fig-coin-au: #e6c35a;
  --fig-coin-ag: #cfd4db;
  --fig-note-5: #b9c4bd;
  --fig-note-10: #e79a8f;
  --fig-note-20: #9db6e6;
  --fig-note-50: #f0b872;
  --fig-coin-ink: #1a1a1a;
  /* Venn diagrams (cycle 30): translucent circles, so every overlap is a shade of its own; each
     region is also told apart by its position and every set is named, never by colour alone */
  --fig-venn-u: color-mix(in srgb, var(--c-ink) 4%, var(--c-card));
  --fig-venn-0: color-mix(in srgb, #6c8cff 30%, transparent);
  --fig-venn-1: color-mix(in srgb, #ffb547 34%, transparent);
  --fig-venn-2: color-mix(in srgb, #3cc48a 30%, transparent);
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
  --fig-shade: color-mix(in srgb, var(--c-primary) 75%, var(--c-card));
  --fig-tangent: var(--c-pink);
  --fig-vec: var(--c-pink);
  --fig-shape: color-mix(in srgb, var(--c-primary) 38%, transparent);
  --fig-bar: color-mix(in srgb, var(--c-primary) 75%, #fff);
  --fig-s0: #4a63c9;
  --fig-s1: #c98a2a;
  --fig-s2: #2a9468;
  --fig-s3: #c95466;
  --fig-s4: #8462cc;
  --fig-s5: #2f97ab;
  --fig-s6: #a8992a;
  --fig-s7: #96765a;
  --fig-venn-u: color-mix(in srgb, var(--c-card) 92%, #fff);
  --fig-venn-0: color-mix(in srgb, #6c8cff 34%, transparent);
  --fig-venn-1: color-mix(in srgb, #ffb547 30%, transparent);
  --fig-venn-2: color-mix(in srgb, #3cc48a 30%, transparent);
}
/* paper (cycle 38 worksheets): black lines and text on white, fills in distinct greys (every
   sector, bar and region is also labelled on the drawing, so nothing depends on the shade) */
.fig.fig-paper,
:root[data-theme='dark'] .fig.fig-paper {
  --c-card: #fff;
  --c-ink: #000;
  --c-ink-soft: #333;
  --c-line-strong: #000;
  --c-surface-2: #f2f2f2;
  --fig-ink: #000;
  --fig-fill: #fff;
  --fig-area: #d9d9d9;
  --fig-bold: #000;
  --fig-face-top: #f0f0f0;
  --fig-face-side: #bdbdbd;
  --fig-face-front: #dcdcdc;
  --fig-arc: #333;
  --fig-x: #000;
  --fig-mark: #000;
  --fig-plot: #fff;
  --fig-grid: #8a8a8a;
  --fig-curve: #000;
  --fig-shade: #9a9a9a;
  --fig-tangent: #000;
  --fig-pt: #000;
  --fig-vec: #000;
  --fig-shape: rgba(0, 0, 0, 0.16);
  --fig-bar: #8c8c8c;
  --fig-s0: #f2f2f2;
  --fig-s1: #bfbfbf;
  --fig-s2: #8c8c8c;
  --fig-s3: #d9d9d9;
  --fig-s4: #a6a6a6;
  --fig-s5: #e6e6e6;
  --fig-s6: #b3b3b3;
  --fig-s7: #cccccc;
  --fig-coin-edge: #000;
  --fig-coin-cu: #c4c4c4;
  --fig-coin-au: #e0e0e0;
  --fig-coin-ag: #f5f5f5;
  --fig-note-5: #f2f2f2;
  --fig-note-10: #e0e0e0;
  --fig-note-20: #d0d0d0;
  --fig-note-50: #c0c0c0;
  --fig-coin-ink: #000;
  --fig-venn-u: #fff;
  --fig-venn-0: rgba(0, 0, 0, 0.1);
  --fig-venn-1: rgba(0, 0, 0, 0.14);
  --fig-venn-2: rgba(0, 0, 0, 0.18);
  color: #000;
  print-color-adjust: exact;
  -webkit-print-color-adjust: exact;
}
.fig-paper .fig-svg {
  padding: 0.25rem 0.5rem 0.5rem;
}
/* paper: larger axis numbers and captions (≥ 9pt at the printed size), firmer grid, bolder points */
.fig-paper .grid {
  stroke-width: 1.3;
}
.fig-paper .lbl-tick {
  font-size: 14px;
  font-weight: 800;
}
.fig-paper.fig-graph .lbl-tick {
  font-size: 15px;
}
.fig-paper .lbl-cap {
  font-size: 14px;
  font-weight: 800;
}
.fig-paper .pt {
  stroke: var(--fig-ink);
  stroke-width: 1.5;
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
/* a point named A′: the prime in a font that draws a real prime, not an acute accent */
.fig-svg text.lbl-prime {
  font-family: var(--font-prime);
}
/* the clock is larger on wide screens (the drawing is 170px wide): up to 260px, never wider than its box */
.fig-md.fig-clock .fig-svg {
  width: clamp(170px, 60vw, 260px);
  max-width: 100%;
  height: auto;
}
.fill {
  fill: var(--fig-fill);
}
/* Venn diagram (cycle 30) */
.venn-u {
  fill: var(--fig-venn-u);
}
.venn-c0 { fill: var(--fig-venn-0); }
.venn-c1 { fill: var(--fig-venn-1); }
.venn-c2 { fill: var(--fig-venn-2); }
/* a wall instead of a fence on one side of a rect (cycle 30): thick line, hatching outside */
.wall {
  fill: none;
  stroke: var(--fig-ink);
  stroke-width: 6;
  stroke-linecap: square;
}
.wall-hatch {
  fill: none;
  stroke: var(--fig-arc);
  stroke-width: 1.6;
  stroke-linecap: round;
}
.venn-shade {
  fill: var(--fig-shade);
  opacity: 0.55;
}
.venn-hatch {
  fill: none;
  stroke: var(--fig-ink);
  stroke-width: 1.6;
  opacity: 0.7;
}
.lbl-set {
  font-style: italic;
  font-weight: 900;
  font-size: 15px;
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
/* a shaded region under / between curves (cycle 29): translucent, so the grid shows through */
.garea {
  fill: var(--fig-shade);
  fill-opacity: 0.45;
  stroke: none;
}
/* half-planes and feasible regions (cycle 49): hatched, so the region is read without its colour;
   the border solid (included) or clearly dashed (not included) */
.ghatch {
  fill: none;
  stroke: var(--fig-ink);
  stroke-width: 1;
  opacity: 0.45;
}
.gborder {
  fill: none;
  stroke: var(--fig-curve);
  stroke-width: 4;
}
.gborder.gdash {
  stroke-dasharray: 9 7;
}
.pt {
  fill: var(--fig-pt);
  stroke: var(--c-card);
  stroke-width: 2;
}
.lbl-tick {
  font-size: 12px;
  font-weight: 700;
  /* halo in the background colour: a number stays readable over circles, arrows and the curve */
  stroke: var(--fig-plot);
  stroke-width: 5px;
  stroke-linejoin: round;
  paint-order: stroke;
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
/* vertex letters of a triangle (cycle 37) */
.lbl-name {
  font-weight: 800;
}
/* ---- statistics (cycle 24) */
.bar {
  fill: var(--fig-bar);
  stroke: var(--fig-ink);
  stroke-width: 1.5;
}
.glyph-t {
  font-family: var(--font);
}
.key-rule {
  fill: none;
  stroke: var(--fig-grid);
  stroke-width: 1;
}
.sec {
  stroke: var(--c-card);
  stroke-width: 2.5;
  stroke-linejoin: round;
}
.sec-0 { fill: var(--fig-s0); }
.sec-1 { fill: var(--fig-s1); }
.sec-2 { fill: var(--fig-s2); }
.sec-3 { fill: var(--fig-s3); }
.sec-4 { fill: var(--fig-s4); }
.sec-5 { fill: var(--fig-s5); }
.sec-6 { fill: var(--fig-s6); }
.sec-7 { fill: var(--fig-s7); }
.leader {
  fill: none;
  stroke: var(--fig-ink);
  stroke-width: 1.5;
  stroke-linecap: round;
}
.pointer {
  fill: var(--fig-ink);
  stroke: var(--c-card);
  stroke-width: 1.5;
  stroke-linejoin: round;
}
.pin {
  fill: var(--fig-ink);
  stroke: var(--c-card);
  stroke-width: 2;
}
.fig-bar_chart .lbl-tick {
  stroke: var(--c-card);
}
.lbl-cat {
  font-family: var(--font);
  font-size: 19px;
  font-weight: 800;
}
.lbl-cap {
  font-family: var(--font);
  font-size: 12px;
  font-weight: 700;
}
.lbl-sec {
  font-family: var(--font);
  font-size: 18px;
  font-weight: 800;
}
.lbl-key {
  font-family: var(--font);
  font-weight: 800;
}
/* ---- transformations on a grid (cycle 26): a triangle, mirror lines dashed */
.shape {
  fill: var(--fig-shape);
  stroke: var(--fig-curve);
  stroke-width: 3;
  stroke-linejoin: round;
}
.mirror {
  fill: none;
  stroke: var(--fig-ink);
  stroke-width: 2.5;
  stroke-dasharray: 10 6;
}
.lbl-line {
  font-style: italic;
  font-size: 13px;
}
/* ---- coordinates & vectors (cycle 27): circles drawn round (square cells), centre crossed;
   vector arrows solid with a filled head whose point is the tip; names in italics */
.gcircle {
  fill: none;
  stroke: var(--fig-curve);
  stroke-width: 3;
}
.gcentre {
  fill: none;
  stroke: var(--fig-ink);
  stroke-width: 2;
  stroke-linecap: round;
}
.vec {
  fill: none;
  stroke: var(--fig-vec);
  stroke-width: 3;
  stroke-linecap: round;
}
.vec-head {
  fill: var(--fig-vec);
  stroke: var(--fig-vec);
  stroke-width: 1;
  stroke-linejoin: round;
}
.lbl-vec {
  font-style: italic;
  font-weight: 800;
}
/* ---- euro coins and notes (cycle 26): metal / paper colours stay the same in both themes (real
   objects); dark text on them (contrast ≥ 4.5:1), every item also prints its value */
.coin,
.note {
  stroke: var(--fig-coin-edge);
  stroke-width: 1.8;
  stroke-linejoin: round;
}
.coin-cu {
  fill: var(--fig-coin-cu);
}
.coin-au,
.coin-bi.coin-2e {
  fill: var(--fig-coin-au);
}
.coin-bi.coin-1e {
  fill: var(--fig-coin-ag);
}
.coin-core {
  stroke: var(--fig-coin-edge);
  stroke-width: 1;
}
.coin-1e + .coin-core {
  fill: var(--fig-coin-au);
}
.coin-2e + .coin-core {
  fill: var(--fig-coin-ag);
}
.note-5 {
  fill: var(--fig-note-5);
}
.note-10 {
  fill: var(--fig-note-10);
}
.note-20 {
  fill: var(--fig-note-20);
}
.note-50 {
  fill: var(--fig-note-50);
}
.note-frame {
  fill: none;
  stroke: var(--fig-coin-edge);
  stroke-opacity: 0.45;
  stroke-width: 1;
}
.lbl-coin,
.lbl-note {
  fill: var(--fig-coin-ink);
  stroke: none;
}
.lbl-coin {
  font-size: 12px;
}
.lbl-note {
  font-size: 16px;
}
/* ---- clock (cycle 26): hands told apart by length and width, not colour */
.clock-face {
  fill: var(--fig-fill);
}
.clock-rim {
  fill: none;
  stroke: var(--fig-ink);
  stroke-width: 4;
}
.clock-tick {
  fill: none;
  stroke: var(--fig-ink);
  stroke-width: 1.4;
  stroke-linecap: round;
}
.clock-tick-5 {
  stroke-width: 3;
}
.hand {
  fill: none;
  stroke: var(--fig-ink);
  stroke-linecap: round;
}
.hand-hour {
  stroke-width: 7;
}
.hand-minute {
  stroke-width: 3.5;
}
.lbl-clock {
  font-size: 16px;
  stroke: var(--fig-fill);
}
.fig-table {
  border-collapse: collapse;
  font-variant-numeric: tabular-nums;
  max-width: 100%;
  background: var(--c-card);
}
.fig-table th,
.fig-table td {
  border: 2px solid var(--c-line-strong);
  padding: 0.35rem 0.9rem;
  text-align: center;
  font-weight: 800;
}
.fig-table thead th {
  background: var(--c-surface-2);
  font-weight: 900;
}
.fig-table .fig-cat {
  font-size: 1.25rem;
}
/* two by two; the letter on its own line, never over the drawing */
.fig-graph-set {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.6rem 0.4rem;
  width: 100%;
  max-width: 420px;
}
.fig-graph-cell {
  min-width: 0;
  padding: 0.25rem 0.1rem 0.35rem;
  border: 2px solid var(--c-line);
  border-radius: 12px;
  text-align: center;
}
.fig-graph-name {
  display: block;
  font-weight: 900;
  color: var(--c-ink);
}
.fig-graph-cell .fig {
  margin: 0;
}
.fig-mini .curve {
  stroke-width: 3;
}
.fig-mini .gborder {
  stroke-width: 3;
}
.fig-mini .gborder.gdash {
  stroke-dasharray: 6 5;
}
.fig-mini .ghatch {
  stroke-width: 0.8;
}
.fig-mini .mirror {
  stroke-width: 1.8;
  stroke-dasharray: 6 4;
}
.fig-ruffini {
  color: var(--c-ink);
  border-collapse: collapse;
  font-family: var(--font-num);
  font-variant-numeric: tabular-nums;
  font-weight: 800;
  font-size: 1.15rem;
}
.fig-ruffini th,
.fig-ruffini td {
  padding: 0.3rem 0.45rem;
  min-width: 2.4rem;
  height: 2.2rem;
  text-align: right;
}
/* the L of the table: a line right of the number a, a line over the sums */
.fig-ruffini th {
  min-width: 1.8rem;
  font-weight: 900;
  border-right: 3px solid var(--c-line-strong);
}
.fig-ruffini tr:last-child th,
.fig-ruffini tr:last-child td {
  border-top: 3px solid var(--c-line-strong);
}
.fig-ruffini tr:last-child th {
  border-right-color: transparent;
}
/* the remainder in its own box */
.fig-ruffini .rest {
  border: 3px solid var(--c-line-strong);
}
.fig-ruffini .asked {
  background: var(--c-yellow-soft);
}
.fig-paper .fig-ruffini,
.fig-paper .fig-ruffini th,
.fig-paper .fig-ruffini td {
  color: #000;
  background: #fff;
  border-color: #000;
}
.fig-cap {
  display: block;
  font-size: 0.75rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
</style>
