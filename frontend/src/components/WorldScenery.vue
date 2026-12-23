<script setup lang="ts">
import { computed } from 'vue'
import { MAP, type MapScene } from '@/utils/worlds'
import { barFlags, compassRose, DIE_PIPS, gateLamp, leverRow, matrixTiles, vennLens, doublingTree, growthTrail, halvingSquare, lilyRadii, logScaleMarks, openBoxNet, riemannStrips, starPath, tangentBridge, gearPath, orbitPath, protractorTicks, roadGraph, RULER, rulerMarks, sceneLayout, seaChart, slicePath, vectorArrow, type Decor } from '@/utils/scenery'

/**
 * Illustrated background of a world map (cycle 9): scenery motifs in the gutters beside the path,
 * a pad under every node, rivers + bridges (river) or the sea level (mountain). Original inline
 * SVG, colours from CSS custom properties (light and dark), no inline styles, no filters.
 * Purely decorative: the whole drawing is aria-hidden.
 */
const props = defineProps<{ scene: MapScene; count: number }>()

const L = computed(() => sceneLayout(props.scene, props.count))
const SHIFT = (MAP.SCENE_W - MAP.COL_W) / 2

/** Motifs with text keep their orientation. */
const NO_FLIP = new Set(['curveboard', 'asymwall', 'rootcrystal', 'minecart', 'powerboard', 'leverrow', 'setbanner', 'reservoir', 'riemannfield', 'growthtrail', 'logsign', 'starseq', 'summithut', 'compassrose', 'seachart', 'beacon', 'barflags', 'tag', 'stall', 'house', 'scale', 'xbox', 'balance', 'protractor', 'fsign', 'parabola', 'lineroad', 'lighthouse', 'shadowpole'])
/** Motifs are drawn at ~1× and scaled up a little to read well beside the 76px nodes. */
const SCALE: Record<string, number> = {
  trees: 1.1, field: 1.15, stall: 1.2, house: 1.25, peak: 1.35, bunting: 1.2, lantern: 1.2,
  balance: 1.2, bench: 1.15, crane: 1.2, blocks: 1.2, setsquare: 1.2, protractor: 1.2,
  tower: 1.2, parabola: 1.15, lineroad: 1.15, lighthouse: 1.25, shadowpole: 1.15, cliff: 1.15, orbit: 1.15, dome: 1.2, telescope: 1.2,
  ferris: 1.2, tent: 1.2, barflags: 1.15, spinner: 1.2,
  compassrose: 1.2, vectorship: 1.15, beacon: 1.2, sonar: 1.15, seachart: 1.15, cargo: 1.15,
  growthtrail: 1.15, doublingtree: 1.2, glacier: 1.15, halvingsquare: 1.15, summithut: 1.2, starseq: 1.15, logsign: 1.15,
  tangentbridge: 1.15, riemannfield: 1.15, routeboat: 1.15, reservoir: 1.15, lilypads: 1.15, openbox: 1.15, deltafan: 1.15,
  logicgate: 1.15, matrixyard: 1.15, vennfountain: 1.15, castletower: 1.15, leverrow: 1.15, bracketarch: 1.15, setbanner: 1.15,
  minetunnel: 1.15, minecart: 1.15, rootcrystal: 1.15, mineladder: 1.15, minelamp: 1.15, pickaxe: 1.15, powerboard: 1.15,
  gliderarc: 1.15, peakflag: 1.15, dipball: 1.15, asymwall: 1.15, areafield: 1.15, windsock: 1.15, curveboard: 1.15,
}
const tf = (d: Decor) => {
  const k = SCALE[d.kind] ?? 1.3
  const fx = d.flip && !NO_FLIP.has(d.kind) ? -k : k
  return `translate(${d.x} ${d.y}) scale(${fx} ${k})`
}

/** Counting stones laid out like dice pips (1–5). */
const STONES: [number, number][][] = [
  [[0, 0]],
  [[-8, 0], [8, 0]],
  [[-9, 4], [9, 4], [0, -7]],
  [[-8, -5], [8, -5], [-8, 7], [8, 7]],
  [[-10, -6], [10, -6], [-10, 8], [10, 8], [0, 1]],
]
/** Orchard tree arrays (columns × rows): multiplication facts growing in the field. */
const GRIDS: [number, number][] = [[3, 2], [2, 2], [4, 2], [3, 3], [2, 3]]
function trees(v: number): { x: number; y: number }[] {
  const [c, r] = GRIDS[v % GRIDS.length]
  const out: { x: number; y: number }[] = []
  for (let j = 0; j < r; j++) for (let i = 0; i < c; i++) out.push({ x: (i - (c - 1) / 2) * 17, y: (j - (r - 1) / 2) * 17 })
  return out
}
const PIZZA = Array.from({ length: 8 }, (_, k) => slicePath(k, 8, 13))
const TART = Array.from({ length: 4 }, (_, k) => slicePath(k, 4, 11))
/** Depth marks every 75px around the sea level (mountain); labels left of the line (cycle 10). */
const ruler = computed(() => rulerMarks(L.value.seaY, L.value.height))
/** Workshop gears and the builder's protractor: one path each. */
const GEAR = gearPath(8, 14, 10)
const GEAR_SMALL = gearPath(6, 9, 6.5)
const PROT_TICKS = protractorTicks(22)
/** Function city roads: graphs of y = x² and y = x (cycle 13); observatory orbit and comet curve. */
const ROAD_PARABOLA = roadGraph('parabola', 44, 32)
const ROAD_LINE = roadGraph('line', 44, 32)
const ORBIT = orbitPath(26, 11)
const COMET = 'M -26 18 Q -2 14 22 -14'
/** Fairground (cycle 24): a 6-seat Ferris wheel (pie slices), a 4-part spinner, bar-chart bunting. */
const FERRIS = Array.from({ length: 6 }, (_, k) => slicePath(k, 6, 21))
const FERRIS_SEATS = Array.from({ length: 6 }, (_, k) => {
  const a = (k / 6) * Math.PI * 2 - Math.PI / 2
  return [Number((Math.cos(a) * 24).toFixed(1)), Number((Math.sin(a) * 24).toFixed(1))]
})
const SPINNER = Array.from({ length: 4 }, (_, k) => slicePath(k, 4, 15))
const BAR_FLAGS = [
  [10, 18, 8, 22, 14],
  [16, 9, 20, 12, 6],
  [8, 14, 22, 16, 11],
].map((h) => barFlags(h, 56, -14))
/**
 * Harbour of navigation (cycle 27): a compass rose, a ship whose arrow is the vector it sails
 * along (it drifts in exactly that direction), a sea chart where two moves add up tip to tail.
 */
const ROSE = compassRose(19)
const SHIP_ARROW = vectorArrow(24, -13, 16, -4, 6)
const CHARTS = [0, 1, 2].map((v) => seaChart(v, 8, -16, 10))
/**
 * Mountain observatory of growth (cycle 28): a trail climbing like y = 2^x (a flag wherever the
 * height has doubled), a tree whose branches double at every fork, a square cut into halves of
 * halves (1/2 + 1/4 + … fills it), a signpost on a logarithmic scale, stars growing ×1.5 each.
 */
const TRAIL = growthTrail(4, 12, 1.6, -24, 16)
const TREE = doublingTree(3, 13)
const HALVES = halvingSquare(36, 6, -18, -18)
const LOG_MARKS = logScaleMarks(11, 15)
const STAR_SEQ = [2.4, 3.6, 5.4, 8.1].map((r, k) => starPath(r, -22 + k * 13 + (k > 2 ? 3 : 0), 10 - k * 7))
/** Glacier blocks melting by halves: heights 16, 8, 4, 2. */
const GLACIER = [16, 8, 4, 2].map((h, k) => ({ x: -24 + k * 12, y: 14 - h, h }))
/**
 * River delta of change (cycle 29): a plank bridge tangent to the curved bank, a field under a curve
 * cut into strips, lily pads growing in proportion to their size, an open box net.
 */
const BRIDGE = tangentBridge(0.035, 10, 26, 18, 0, -4)
const STRIPS = riemannStrips(6, 44, (t) => 8 + 22 * Math.sin(Math.PI * (0.15 + 0.7 * t)), -22, 16)
const FIELD_CURVE = `M -22 ${16 - 8 - 22 * Math.sin(Math.PI * 0.15)} ${Array.from({ length: 13 }, (_, i) => {
  const t = i / 12
  return `L ${(-22 + 44 * t).toFixed(1)} ${(16 - 8 - 22 * Math.sin(Math.PI * (0.15 + 0.7 * t))).toFixed(1)}`
}).join(' ')}`
const LILIES = lilyRadii(4, 3.2, 1.45).map((r, k) => ({ r, x: [-20, -9, 5, 22][k], y: [12, 4, -6, 6][k] }))
const BOX = openBoxNet(40, 9)
/**
 * Castle of logic (cycle 30): a gate whose lamp is p ∧ q of its two switches, a courtyard tiled as
 * a 3 × 3 matrix, two fountains overlapping like a Venn diagram, levers showing one truth-table row.
 */
const YARD = matrixTiles(3, 3, 11, 3)
const FOUNTAIN = vennLens(15, 9, 0, 4)
const gateLit = (v: number) => gateLamp('and', v % 2 === 0, v % 3 !== 2)
const lever = (up: boolean) => (up ? 'M0 0 L-4 -11' : 'M0 0 L-4 11')
const waveLine = computed(() => {
  const s = L.value.seaY
  if (s == null) return ''
  let d = `M 0 ${s}`
  for (let x = 0; x < MAP.SCENE_W; x += 40) d += ` q 10 -6 20 0 t 20 0`
  return d
})
</script>

<template>
  <svg
    class="scenery"
    :class="`sc-${scene}`"
    :width="L.width"
    :height="L.height"
    :viewBox="`0 0 ${L.width} ${L.height}`"
    aria-hidden="true"
    focusable="false"
    data-testid="scenery"
  >
    <!-- Integers & powers: the sea below sea level, the depth ruler and the power tower -->
    <g v-if="L.seaY != null" class="sea">
      <rect x="0" :y="L.seaY" :width="L.width" :height="L.height - L.seaY" class="c-sea" />
      <path :d="waveLine" class="ln k-foam" stroke-width="3" />
      <g class="ruler" :transform="`translate(${RULER.x} 0)`">
        <line x1="0" x2="0" :y1="ruler[0]?.y ?? 0" :y2="ruler[ruler.length - 1]?.y ?? 0" class="ln k-k" stroke-width="2" />
        <g v-for="m in ruler" :key="m.y" :transform="`translate(0 ${m.y})`">
          <line x1="-4" x2="4" y1="0" y2="0" class="ln k-k" stroke-width="2" />
          <text :x="RULER.labelDx" y="4" class="txt t-ruler" :class="{ zero: m.label === '0' }">{{ m.label }}</text>
        </g>
      </g>
      <g class="tower" :transform="`translate(${MAP.SCENE_W - SHIFT - 22} ${L.seaY})`">
        <rect x="-22" y="-20" width="44" height="20" rx="3" class="c-e" />
        <rect x="-16" y="-38" width="32" height="18" rx="3" class="c-b" />
        <rect x="-11" y="-53" width="22" height="15" rx="3" class="c-e" />
        <rect x="-7" y="-65" width="14" height="12" rx="3" class="c-b" />
        <path d="M0 -65 V-80" class="ln k-k" stroke-width="2" />
        <path d="M0 -80 l10 3 -10 3z" class="c-c" />
        <text x="0" y="-6" class="txt t-mid">2³</text>
        <text x="0" y="-25" class="txt t-mid">2²</text>
        <text x="0" y="-42" class="txt t-sm">2¹</text>
      </g>
    </g>

    <!-- River: rivers between the steps and a bridge where the path crosses -->
    <g v-for="(r, i) in L.rivers" :key="`r${i}`" class="river">
      <path :d="r.d" class="c-water" />
      <path :d="`M 30 ${r.y - 2} h 60 M 150 ${r.y + 3} h 40 M 470 ${r.y - 1} h 70`" class="ln k-foam o6" stroke-width="2" />
      <g :transform="`translate(${i % 2 ? 160 : 440} ${r.y})`">
        <g class="bob">
          <path d="M-15 -1 h30 l-6 8 h-18z" class="c-f" />
          <path d="M0 -1 V-24" class="ln k-k" stroke-width="1.8" />
          <path d="M1 -23 L15 -5 H1z" class="c-w" />
          <text x="7" y="-8" class="txt t-mid t-boat">{{ i % 2 ? '−' : '+' }}</text>
        </g>
      </g>
      <g :transform="`translate(${i % 2 ? 450 : 150} ${r.y})`">
        <ellipse rx="8" ry="4" class="c-a" />
        <ellipse cx="13" cy="2" rx="6" ry="3" class="c-a" />
        <circle cx="12" cy="1" r="2" class="c-c" />
      </g>
      <g class="bridge" :transform="`translate(${r.bridge.x} ${r.bridge.y}) rotate(${r.bridge.angle})`">
        <rect x="-30" y="-15" width="60" height="30" rx="4" class="c-e" />
        <path d="M-21 -15 v30 M-12 -15 v30 M-3 -15 v30 M6 -15 v30 M15 -15 v30 M24 -15 v30" class="ln k-f" stroke-width="1.5" />
        <rect x="-32" y="-18" width="64" height="5" rx="2.5" class="c-f" />
        <rect x="-32" y="13" width="64" height="5" rx="2.5" class="c-f" />
      </g>
    </g>

    <!-- Node pads -->
    <g class="pads">
      <ellipse v-for="(p, i) in L.pads" :key="`p${i}`" :cx="p.x" :cy="p.y" rx="44" ry="13" class="pad" />
    </g>

    <!-- Motifs -->
    <g v-for="(d, i) in L.decor" :key="`d${i}`" :transform="tf(d)" :class="[`m-${d.kind}`, { 'decor-wide': d.wide }]">
      <!-- meadow -->
      <template v-if="d.kind === 'stones'">
        <ellipse cx="0" cy="13" rx="22" ry="4.5" class="c-shadow" />
        <g v-for="(s, j) in STONES[d.v]" :key="j">
          <ellipse :cx="s[0]" :cy="s[1] + 1.6" rx="7" ry="5.4" class="c-f" />
          <ellipse :cx="s[0]" :cy="s[1]" rx="7" ry="5.2" class="c-e" />
          <ellipse :cx="s[0] - 2.2" :cy="s[1] - 2" rx="2.2" ry="1.2" class="c-w o6" />
        </g>
      </template>
      <g v-else-if="d.kind === 'flower'" class="sway">
        <path d="M0 18 V2" class="ln k-a" stroke-width="2.5" />
        <path d="M0 13 q-9 -1 -10 -8 q8 0 10 6z" class="c-a" />
        <circle cx="0" cy="-6.5" r="4.4" class="c-c" />
        <circle cx="6.2" cy="-2" r="4.4" class="c-c" />
        <circle cx="3.8" cy="5.3" r="4.4" class="c-c" />
        <circle cx="-3.8" cy="5.3" r="4.4" class="c-c" />
        <circle cx="-6.2" cy="-2" r="4.4" class="c-c" />
        <circle r="3.2" class="c-d" />
      </g>
      <path v-else-if="d.kind === 'tuft'" d="M-15 10 Q-13 -4 -8 10 Q-5 -13 0 10 Q3 -9 7 10 Q11 -3 14 10Z" class="c-a" />
      <template v-else-if="d.kind === 'bush'">
        <circle cx="-10" cy="3" r="10" class="c-b" />
        <circle cx="6" cy="-2" r="12" class="c-a" />
        <circle cx="15" cy="6" r="8" class="c-b" />
        <circle cx="-4" cy="-2" r="2.2" class="c-c" />
        <circle cx="9" cy="-7" r="2.2" class="c-c" />
        <circle cx="13" cy="4" r="2.2" class="c-c" />
      </template>
      <template v-else-if="d.kind === 'mushroom'">
        <path d="M-4 1 h8 l1.5 13 h-11z" class="c-w" />
        <path d="M-15 3 a15 13 0 0 1 30 0z" class="c-c" />
        <circle cx="-6" cy="-4" r="2.4" class="c-w" />
        <circle cx="5" cy="-6" r="2" class="c-w" />
        <circle cx="9" cy="0" r="1.6" class="c-w" />
      </template>
      <!-- river banks -->
      <g v-else-if="d.kind === 'reeds'" class="sway">
        <path d="M-7 15 Q-8 0 -10 -12 M0 15 V-16 M7 15 Q8 3 11 -8" class="ln k-a" stroke-width="2.5" />
        <rect x="-12" y="-21" width="4.5" height="12" rx="2.2" class="c-f" />
        <rect x="-2.2" y="-26" width="4.5" height="13" rx="2.2" class="c-f" />
        <path d="M2 15 q10 -8 14 -18 q-2 12 -10 18z" class="c-a" />
      </g>
      <template v-else-if="d.kind === 'rock'">
        <path d="M-17 10 Q-15 -6 -3 -8 Q11 -10 17 10Z" class="c-e" />
        <path d="M-9 -2 q5 -4 11 -3" class="ln k-w o6" stroke-width="2" />
      </template>
      <g v-else-if="d.kind === 'duck'" class="bob">
        <ellipse cx="0" cy="12" rx="16" ry="3" class="ln k-foam" stroke-width="1.5" />
        <path d="M-12 4 q0 8 12 8 q12 0 13 -9 q-8 3 -14 -1 q-6 -3 -11 2z" class="c-d" />
        <circle cx="6" cy="-4" r="5.5" class="c-d" />
        <path d="M11 -4 l6 1.5 -6 2z" class="c-c" />
        <circle cx="7.5" cy="-5.5" r="1.1" class="c-k" />
      </g>
      <!-- orchard -->
      <template v-else-if="d.kind === 'trees'">
        <ellipse cx="0" cy="0" :rx="GRIDS[d.v % GRIDS.length][0] * 10 + 8" :ry="GRIDS[d.v % GRIDS.length][1] * 10 + 6" class="c-b o6" />
        <g v-for="(p, j) in trees(d.v)" :key="j" :transform="`translate(${p.x} ${p.y})`">
          <rect x="-1.5" y="1" width="3" height="7" class="c-f" />
          <circle cy="-1" r="6.8" class="c-a" />
          <circle cx="-2.4" cy="-2.2" r="1.6" class="c-c" />
          <circle cx="2.6" cy="0.6" r="1.6" class="c-c" />
        </g>
      </template>
      <g v-else-if="d.kind === 'field'" transform="rotate(-8)">
        <rect x="-32" y="-20" width="64" height="40" rx="7" class="c-b" />
        <path d="M-26 -12 h52 M-26 -4 h52 M-26 4 h52 M-26 12 h52" class="ln k-a" stroke-width="3.5" stroke-dasharray="1 6" />
      </g>
      <template v-else-if="d.kind === 'fence'">
        <path d="M-28 -2 h56 M-28 7 h56" class="ln k-e" stroke-width="3" />
        <rect v-for="x in [-26, -13, 0, 13, 26]" :key="x" :x="x - 2" y="-9" width="4" height="22" rx="1.5" class="c-e" />
      </template>
      <template v-else-if="d.kind === 'basket'">
        <circle cx="-7" cy="-6" r="5" class="c-c" />
        <circle cx="3" cy="-8" r="5" class="c-c" />
        <circle cx="10" cy="-4" r="4.5" class="c-d" />
        <path d="M-15 -3 h30 l-4 15 h-22z" class="c-e" />
        <path d="M-13 3 h26 M-12 8 h24" class="ln k-f" stroke-width="1.5" />
      </template>
      <!-- bakery town -->
      <template v-else-if="d.kind === 'house'">
        <rect x="-18" y="-12" width="36" height="30" rx="2" class="c-b" />
        <path d="M-22 -11 L0 -30 L22 -11z" class="c-c" />
        <rect x="-5" y="4" width="10" height="14" rx="5" class="c-f" />
        <circle cx="0" cy="-17" r="4" class="c-d lit" />
        <path d="M-20 -4 h40 v5 q-5 4 -10 0 q-5 4 -10 0 q-5 4 -10 0 q-5 4 -10 0z" class="c-w" />
        <path d="M-15 -4 h5 v5 h-5z M-5 -4 h5 v5 h-5z M5 -4 h5 v5 h-5z" class="c-c" />
        <rect x="-15" y="5" width="7" height="6" rx="1" class="c-d lit" />
        <rect x="8" y="5" width="7" height="6" rx="1" class="c-d lit" />
      </template>
      <template v-else-if="d.kind === 'pizza'">
        <circle r="16" class="c-e" />
        <template v-for="(p, j) in PIZZA" :key="j">
          <path v-if="j >= (d.v % 3) + 1" :d="p" class="c-d slice" />
        </template>
        <circle cx="5" cy="3" r="2.2" class="c-c" />
        <circle cx="-4" cy="6" r="2.2" class="c-c" />
        <circle cx="-6" cy="-3" r="2.2" class="c-c" />
      </template>
      <template v-else-if="d.kind === 'cake'">
        <ellipse cx="0" cy="14" rx="22" ry="4" class="c-w" />
        <rect x="-16" y="0" width="32" height="13" rx="3" class="c-b" />
        <rect x="-16" y="4" width="32" height="3" class="c-c" />
        <rect x="-12" y="-11" width="24" height="11" rx="3" class="c-b" />
        <path d="M-12 -9 h24 v2 q-3 4 -6 0 q-3 4 -6 0 q-3 4 -6 0 q-3 4 -6 0z" class="c-w" />
        <rect x="-1.5" y="-20" width="3" height="9" rx="1" class="c-c" />
        <path d="M0 -26 q3 3 0 5 q-3 -2 0 -5z" class="c-d" />
      </template>
      <template v-else-if="d.kind === 'tart'">
        <circle r="14" class="c-e" />
        <path :d="TART[0]" class="c-c" />
        <path :d="TART[1]" class="c-d" />
        <path :d="TART[2]" class="c-c" />
      </template>
      <template v-else-if="d.kind === 'bunting'">
        <path d="M-32 -10 Q0 6 32 -10" class="ln k-f" stroke-width="1.5" />
        <path d="M-26 -7 l8 2 -5 9z" class="c-c" />
        <path d="M-13 -3 l8 1 -4 9z" class="c-d" />
        <path d="M0 -2 l8 0 -4 9z" class="c-a" />
        <path d="M13 -3 l8 -1 -4 9z" class="c-c" />
      </template>
      <!-- market -->
      <template v-else-if="d.kind === 'stall'">
        <path d="M-20 -14 V16 M20 -14 V16" class="ln k-f" stroke-width="2.5" />
        <rect x="-22" y="2" width="44" height="13" rx="2" class="c-e" />
        <circle cx="-12" cy="0" r="4" class="c-c" />
        <circle cx="-4" cy="0" r="4" class="c-d" />
        <circle cx="4" cy="0" r="4" class="c-a" />
        <circle cx="12" cy="0" r="4" class="c-c" />
        <path d="M-25 -16 L-20 -27 H20 L25 -16z" class="c-w" />
        <path d="M-20 -27 h8 l-3 11 h-10z M-4 -27 h8 l1 11 h-10z M12 -27 h8 l5 11 h-10z" class="c-c" />
        <path d="M-25 -16 q5 5 10 0 q5 5 10 0 q5 5 10 0 q5 5 10 0 q5 5 10 0" class="c-c" />
      </template>
      <template v-else-if="d.kind === 'scale'">
        <path d="M-10 16 h20 l-4 -5 h-12z" class="c-f" />
        <rect x="-1.5" y="-14" width="3" height="26" class="c-f" />
        <g :transform="`rotate(${d.v % 2 ? -9 : 9} 0 -14)`">
          <rect x="-22" y="-16" width="44" height="4" rx="2" class="c-e" />
          <path d="M-19 -13 l-6 14 M-19 -13 l6 14 M19 -13 l-6 14 M19 -13 l6 14" class="ln k-f" stroke-width="1" />
          <path d="M-27 1 h16 a8 5 0 0 1 -16 0z" class="c-d" />
          <path d="M11 1 h16 a8 5 0 0 1 -16 0z" class="c-d" />
          <circle cx="-19" cy="-2" r="3.5" class="c-c" />
          <circle cx="16" cy="-1" r="2.5" class="c-a" />
          <circle cx="21.5" cy="-1" r="2.5" class="c-a" />
        </g>
      </template>
      <template v-else-if="d.kind === 'crate'">
        <circle cx="-8" cy="-11" r="5" class="c-d" />
        <circle cx="2" cy="-12" r="5" class="c-c" />
        <circle cx="10" cy="-10" r="4.5" class="c-d" />
        <rect x="-16" y="-8" width="32" height="20" rx="2" class="c-e" />
        <path d="M-16 -1 h32 M-16 5 h32" class="ln k-f" stroke-width="1.5" />
      </template>
      <template v-else-if="d.kind === 'tag'">
        <path d="M-16 -10 h24 l9 10 -9 10 h-24z" class="c-w tag" />
        <circle cx="10" cy="0" r="2" class="c-f" />
        <text x="-5" y="5" class="txt t-mid">{{ d.v % 2 ? '1:2' : '%' }}</text>
      </template>
      <template v-else-if="d.kind === 'lantern'">
        <path d="M-30 -14 Q0 2 30 -14" class="ln k-f" stroke-width="1.5" />
        <g v-for="(p, j) in [[-18, -7], [0, -4], [18, -7]]" :key="j" :transform="`translate(${p[0]} ${p[1]})`">
          <circle r="9" class="glow-halo night-only" />
          <ellipse cy="5" rx="5" ry="6.5" :class="j === 1 ? 'c-d' : 'c-c'" />
          <rect x="-3" y="-2.5" width="6" height="2.5" class="c-f" />
        </g>
      </template>
      <!-- mountain (above the sea) -->
      <template v-else-if="d.kind === 'peak'">
        <path d="M-34 16 L-8 -26 L4 -8 L12 -20 L34 16z" class="c-a" />
        <path d="M-8 -26 L-15 -15 L-10 -12 L-5 -16 L0 -12 L2 -11z" class="c-w" />
        <path d="M12 -20 L7 -12 L11 -10 L15 -13 L18 -11z" class="c-w" />
        <path d="M-8 -26 L4 -8 L12 -20 L34 16 H6z" class="c-b o5" />
      </template>
      <g v-else-if="d.kind === 'cloud'" class="drift">
        <path d="M-22 8 a9 9 0 0 1 6 -15 a12 12 0 0 1 22 -2 a9 9 0 0 1 16 9 a7 7 0 0 1 -2 8z" class="c-w" />
      </g>
      <path v-else-if="d.kind === 'bird'" d="M-12 0 q5 -6 10 0 q5 -6 10 0 M6 -14 q3 -4 6 0 q3 -4 6 0" class="ln k-k" stroke-width="2" />
      <!-- mountain (below the sea) -->
      <g v-else-if="d.kind === 'fish'" class="bob">
        <path d="M-14 0 q12 -12 24 0 q-12 12 -24 0z" :class="d.v % 2 ? 'c-c' : 'c-d'" />
        <path d="M10 0 l9 -7 v14z" :class="d.v % 2 ? 'c-c' : 'c-d'" />
        <circle cx="-7" cy="-1.5" r="1.8" class="c-k" />
        <path d="M-1 -5 q3 5 0 10" class="ln k-w o6" stroke-width="1.5" />
      </g>
      <g v-else-if="d.kind === 'weed'" class="sway">
        <path d="M-6 16 q-6 -10 0 -18 q6 -8 0 -16 M4 16 q6 -8 0 -14 q-5 -6 1 -12" class="ln k-weed" stroke-width="4" />
      </g>
      <template v-else-if="d.kind === 'bubbles'">
        <circle cx="0" cy="8" r="4" class="ln k-foam" stroke-width="1.6" />
        <circle cx="6" cy="-3" r="2.8" class="ln k-foam" stroke-width="1.4" />
        <circle cx="1" cy="-12" r="2" class="ln k-foam" stroke-width="1.2" />
      </template>
      <path v-else-if="d.kind === 'coral'" d="M0 16 V-2 M0 4 q-10 -2 -10 -14 M0 0 q9 -2 9 -12 M-6 -4 q-6 0 -8 -6 M5 -6 q6 -1 7 -6" class="ln k-c" stroke-width="4" />
      <g v-else-if="d.kind === 'jelly'" class="bob">
        <path d="M-10 0 a10 9 0 0 1 20 0 q-5 3 -10 0 q-5 3 -10 0z" class="c-b jelly" />
        <path d="M-6 2 q-2 6 1 12 M0 2 q2 6 -1 13 M6 2 q-2 6 1 11" class="ln k-b" stroke-width="1.6" />
      </g>
      <!-- workshop (algebra): balance scales, x-boxes, gears, puzzle pieces -->
      <template v-else-if="d.kind === 'balance'">
        <path d="M-12 18 h24 l-4 -5 h-16z" class="c-f" />
        <rect x="-1.5" y="-16" width="3" height="30" class="c-f" />
        <rect x="-28" y="-19" width="56" height="4" rx="2" class="c-e" />
        <path d="M-4 -15 l4 -6 4 6z" class="c-d" />
        <path d="M-22 -16 l-7 15 M-22 -16 l7 15 M22 -16 l-7 15 M22 -16 l7 15" class="ln k-f" stroke-width="1" />
        <path d="M-31 -1 h18 a9 4 0 0 1 -18 0z" class="c-d" />
        <path d="M13 -1 h18 a9 4 0 0 1 -18 0z" class="c-d" />
        <!-- x + 1 = 3: an x-box and one weight balance three weights -->
        <rect x="-30" y="-12" width="11" height="11" rx="1.5" class="c-c" />
        <text x="-24.5" y="-3.5" class="txt t-xs">x</text>
        <circle cx="-15.5" cy="-4" r="3" class="c-a" />
        <circle cx="16.5" cy="-4" r="3" class="c-a" />
        <circle cx="22" cy="-4" r="3" class="c-a" />
        <circle cx="27.5" cy="-4" r="3" class="c-a" />
      </template>
      <template v-else-if="d.kind === 'xbox'">
        <ellipse cx="0" cy="16" rx="18" ry="3.5" class="c-shadow" />
        <rect x="-14" y="-8" width="28" height="23" rx="3" class="c-e" />
        <rect x="-16" y="-13" width="32" height="7" rx="2" class="c-f" />
        <path d="M-14 0 h28" class="ln k-f o5" stroke-width="1.5" />
        <text x="0" y="12" class="txt t-box">{{ d.v % 3 === 2 ? '?' : 'x' }}</text>
      </template>
      <g v-else-if="d.kind === 'gear'">
        <g class="spin"><path :d="GEAR" class="c-a" /><circle r="4.5" class="c-w" /></g>
        <g transform="translate(17 13)">
          <g class="spin-rev"><path :d="GEAR_SMALL" class="c-d" /><circle r="2.8" class="c-w" /></g>
        </g>
      </g>
      <template v-else-if="d.kind === 'puzzle'">
        <path d="M-20 -8 h7 a4 4 0 1 1 7 0 h7 v7 a4 4 0 1 1 0 7 v7 h-21z" class="c-c" />
        <path d="M2 -8 h7 a4 4 0 1 0 7 0 h4 v21 h-18 v-7 a4 4 0 1 0 0 -7z" class="c-b" />
        <path d="M-15 -3 q3 -2 6 0" class="ln k-w o6" stroke-width="1.5" />
      </template>
      <template v-else-if="d.kind === 'bench'">
        <path d="M-22 2 V18 M22 2 V18 M-22 12 H22" class="ln k-f" stroke-width="3" />
        <rect x="-27" y="-4" width="54" height="6" rx="1.5" class="c-e" />
        <rect x="-18" y="-10" width="18" height="3" rx="1.5" class="c-f" />
        <rect x="-22" y="-14" width="6" height="10" rx="1.5" class="c-a" />
        <circle cx="12" cy="-8.5" r="4" class="c-d" />
        <circle cx="12" cy="-8.5" r="1.5" class="c-e" />
        <rect x="18" y="-9" width="6" height="5" rx="1" class="c-c" />
      </template>
      <template v-else-if="d.kind === 'lamp'">
        <path d="M-10 16 h20" class="ln k-f" stroke-width="4" />
        <path d="M-3 15 L-8 -2 L5 -11" class="ln k-f" stroke-width="3" />
        <circle cx="10" cy="-3" r="11" class="glow-halo night-only" />
        <path d="M1 -17 L17 -8 L10 -1 Z" class="c-c" />
        <circle cx="11" cy="-6" r="3" class="c-d lit" />
      </template>
      <!-- builder's town (geometry): crane, solids, compass, set square, protractor -->
      <template v-else-if="d.kind === 'crane'">
        <path d="M-12 18 V-30 M-5 18 V-30" class="ln k-d" stroke-width="2.5" />
        <path d="M-12 12 L-5 4 M-12 0 L-5 -8 M-12 -12 L-5 -20" class="ln k-d" stroke-width="1.5" />
        <path d="M-26 -30 H32" class="ln k-d" stroke-width="3" />
        <path d="M-8.5 -30 V-40 M-8.5 -40 L-26 -30 M-8.5 -40 L32 -30" class="ln k-f" stroke-width="1" />
        <rect x="-27" y="-34" width="8" height="8" class="c-f" />
        <path d="M24 -30 V-9" class="ln k-k" stroke-width="1" />
        <rect x="18" y="-9" width="12" height="9" class="c-c" />
        <rect x="-17" y="16" width="17" height="4" class="c-f" />
      </template>
      <template v-else-if="d.kind === 'blocks'">
        <ellipse cx="0" cy="17" rx="28" ry="4" class="c-shadow" />
        <rect x="-26" y="0" width="16" height="16" class="c-c" />
        <path d="M-26 0 l5 -5 h16 l-5 5z" class="c-w o6" />
        <path d="M-10 0 l5 -5 v16 l-5 5z" class="c-shadow" />
        <path d="M-26 0 L-18 -18 L-10 0z" class="c-a" />
        <rect x="0" y="2" width="16" height="14" class="c-b" />
        <ellipse cx="8" cy="16" rx="8" ry="3" class="c-b" />
        <ellipse cx="8" cy="2" rx="8" ry="3" class="c-d" />
        <circle cx="24" cy="10" r="6" class="c-d" />
        <circle cx="22" cy="8" r="2" class="c-w o6" />
      </template>
      <template v-else-if="d.kind === 'compass'">
        <path d="M-12 16 A 22 22 0 0 1 22 6" class="ln k-c" stroke-width="2" stroke-dasharray="3 3" />
        <path d="M0 -16 L-9 16 M0 -16 L11 12" class="ln k-e" stroke-width="3" />
        <path d="M9.5 8 l4 1.5 -1 5.5z" class="c-d" />
        <path d="M0 -20 V-27" class="ln k-f" stroke-width="2.5" />
        <circle cx="0" cy="-18" r="3.5" class="c-f" />
      </template>
      <template v-else-if="d.kind === 'setsquare'">
        <path d="M-20 12 V-20 L14 12z" class="c-b sq" />
        <path d="M-15 6 V-6 L-3 6z" class="c-g" />
        <path d="M-20 6 h6 v6" class="ln k-f" stroke-width="1.2" />
        <rect x="-26" y="13" width="52" height="7" rx="1" class="c-d" />
        <path d="M-22 13 v3 M-17 13 v2 M-12 13 v3 M-7 13 v2 M-2 13 v3 M3 13 v2 M8 13 v3 M13 13 v2 M18 13 v3" class="ln k-f" stroke-width="1" />
      </template>
      <template v-else-if="d.kind === 'cone'">
        <path d="M-12 14 h24" class="ln k-f" stroke-width="3" />
        <path d="M-8 13 L-2 -14 h4 L8 13z" class="c-c" />
        <path d="M-5.3 1 h10.6 l-1.1 -5 h-8.4z" class="c-w" />
      </template>
      <template v-else-if="d.kind === 'protractor'">
        <path d="M-22 12 A22 22 0 0 1 22 12z" class="c-b sq" />
        <path :d="PROT_TICKS" transform="translate(0 12)" class="ln k-f" stroke-width="1" />
        <path d="M-8 12 A8 8 0 0 1 8 12" class="ln k-f" stroke-width="1" />
        <path d="M0 12 L15 -4" class="ln k-c" stroke-width="2" />
        <circle cx="0" cy="12" r="1.8" class="c-c" />
      </template>
      <!-- function city (algebra II): towers, roads drawn as graphs, f(x) signs, cars, street lamps -->
      <template v-else-if="d.kind === 'tower'">
        <ellipse cx="0" cy="18" rx="24" ry="3.5" class="c-shadow" />
        <rect x="-17" y="-28" width="19" height="46" rx="1.5" class="c-a" />
        <rect x="2" y="-10" width="17" height="28" rx="1.5" class="c-b" />
        <rect x="-19" y="-31" width="23" height="4" rx="1" class="c-f" />
        <path d="M-13 -22 h4 v5 h-4z M-6 -22 h4 v5 h-4z M-13 -12 h4 v5 h-4z M-6 -12 h4 v5 h-4z M-13 -2 h4 v5 h-4z M-6 -2 h4 v5 h-4z M6 -4 h4 v4 h-4z M12 -4 h4 v4 h-4z M6 5 h4 v4 h-4z M12 5 h4 v4 h-4z" class="c-d lit" />
      </template>
      <template v-else-if="d.kind === 'parabola' || d.kind === 'lineroad'">
        <path d="M-30 16 H30 M0 22 V-24" class="ln k-f" stroke-width="1.5" />
        <path d="M27 13 l4 3 -4 3 M-3 -21 l3 -4 3 4" class="ln k-f" stroke-width="1.5" />
        <path :d="d.kind === 'parabola' ? ROAD_PARABOLA : ROAD_LINE" class="ln k-e" stroke-width="7" />
        <path :d="d.kind === 'parabola' ? ROAD_PARABOLA : ROAD_LINE" class="ln k-d" stroke-width="1.4" stroke-dasharray="3 3" />
      </template>
      <template v-else-if="d.kind === 'fsign'">
        <rect x="-1.5" y="-6" width="3" height="24" class="c-f" />
        <rect x="-17" y="-24" width="34" height="18" rx="4" class="c-c" />
        <rect x="-15" y="-22" width="30" height="14" rx="3" class="ln k-w" stroke-width="1" />
        <text x="0" y="-11.5" class="txt t-sign">{{ ['f(x)', 'g(x)', 'y = x²'][d.v % 3] }}</text>
      </template>
      <g v-else-if="d.kind === 'car'" class="bob">
        <path d="M-20 6 v-7 q0 -3 3 -3 h6 l6 -7 h12 l6 7 h4 q3 0 3 3 v7z" class="c-c" />
        <path d="M-9 -4 l4 -5 h5 v5z M3 -4 v-5 h5 l4 5z" class="c-w o6" />
        <circle cx="-11" cy="7" r="4.5" class="c-k" />
        <circle cx="12" cy="7" r="4.5" class="c-k" />
        <circle cx="18" cy="0" r="1.8" class="c-d lit" />
      </g>
      <template v-else-if="d.kind === 'streetlamp'">
        <path d="M-6 18 h12 M0 18 V-18 q0 -6 8 -6" class="ln k-f" stroke-width="2.5" />
        <circle cx="10" cy="-19" r="11" class="glow-halo night-only" />
        <path d="M4 -24 h10 l-2 5 h-6z" class="c-f" />
        <circle cx="9" cy="-18" r="2.5" class="c-d lit" />
      </template>
      <!-- lighthouse coast (trigonometry): beam angles, a pole and its shadow, boats and gulls -->
      <template v-else-if="d.kind === 'lighthouse'">
        <path d="M-24 18 q8 -5 16 0 t16 0 t16 0" class="ln k-foam" stroke-width="2" />
        <path d="M-1 -24 L34 -38 L34 -12 Z" class="c-d beam" />
        <path d="M14 -30.5 A 15 15 0 0 1 14 -17.7" class="ln k-f" stroke-width="1.3" />
        <text x="21" y="-21" class="txt t-sm t-it">θ</text>
        <path d="M-9 16 L-6 -18 H4 L7 16z" class="c-w" />
        <path d="M-8.2 6 h14.4 l-0.6 -7 h-13.2z M-7 -8 h12 l-0.5 -6 h-11z" class="c-c" />
        <rect x="-7" y="-27" width="12" height="9" class="c-d lit" />
        <path d="M-9 -27 h16 l-8 -8z" class="c-f" />
        <rect x="-10" y="15" width="18" height="4" class="c-e" />
      </template>
      <g v-else-if="d.kind === 'sailboat'" class="bob">
        <path d="M-18 4 h36 l-6 8 h-24z" class="c-f" />
        <path d="M0 3 V-26" class="ln k-f" stroke-width="1.8" />
        <path d="M2 -25 L18 1 H2z" class="c-w" />
        <path d="M-2 -20 L-14 1 H-2z" class="c-c" />
        <path d="M-24 14 q6 -3 12 0 t12 0 t12 0 t12 0" class="ln k-foam" stroke-width="1.6" />
      </g>
      <template v-else-if="d.kind === 'shadowpole'">
        <!-- a pole, its shadow and the sun ray: a right triangle with the elevation angle -->
        <path d="M-14 14 H24 L-14 -18z" class="c-shadow" />
        <path d="M-14 14 V-18" class="ln k-f" stroke-width="3" />
        <path d="M-14 14 H24" class="ln k-k o5" stroke-width="2.5" />
        <path d="M-14 -18 L24 14" class="ln k-d" stroke-width="1.6" stroke-dasharray="3 3" />
        <path d="M-14 7 h7 v7" class="ln k-f" stroke-width="1.2" />
        <path d="M12 14 A 12 12 0 0 0 14.8 5.6" class="ln k-c" stroke-width="1.6" />
        <text x="6" y="9" class="txt t-sm t-it">α</text>
        <circle cx="30" cy="-20" r="6" class="c-d" />
      </template>
      <path v-else-if="d.kind === 'gull'" d="M-12 0 q5 -7 11 -1 q6 -6 11 1 M8 -14 q3 -4 6 0 q3 -4 6 0" class="ln k-k" stroke-width="2" />
      <g v-else-if="d.kind === 'buoy'" class="bob">
        <path d="M-9 8 L-6 -8 H6 L9 8z" class="c-c" />
        <rect x="-7.5" y="-2" width="15" height="4" class="c-w" />
        <path d="M0 -8 V-16" class="ln k-f" stroke-width="2" />
        <circle cx="0" cy="-17" r="2.5" class="c-d lit" />
        <path d="M-18 10 q6 -3 12 0 t12 0 t12 0" class="ln k-foam" stroke-width="1.6" />
      </g>
      <template v-else-if="d.kind === 'cliff'">
        <path d="M-30 18 L-24 -6 L-12 -14 L2 -10 L14 -18 L28 -4 L32 18z" class="c-e" />
        <path d="M-24 -6 L-12 -14 L2 -10 L14 -18 L28 -4 L24 -1 L14 -12 L2 -5 L-12 -9 L-22 -2z" class="c-a" />
        <path d="M-12 4 l6 -4 M8 6 l7 -5" class="ln k-f o5" stroke-width="1.5" />
        <path d="M-34 18 q6 -3 12 0 t12 0 t12 0 t12 0 t12 0 t12 0" class="ln k-foam" stroke-width="2" />
      </template>
      <!-- space observatory (calculus): telescopes, orbits, comet curves, domes, ringed planets -->
      <template v-else-if="d.kind === 'telescope'">
        <path d="M-2 0 L-12 18 M-2 0 L8 18 M-2 0 V18" class="ln k-f" stroke-width="2" />
        <g transform="rotate(-32)">
          <rect x="-16" y="-6" width="34" height="11" rx="2" class="c-a" />
          <rect x="18" y="-7.5" width="5" height="14" rx="1.5" class="c-f" />
          <rect x="-22" y="-3" width="6" height="6" rx="1" class="c-f" />
          <path d="M-8 -6 v11 M6 -6 v11" class="ln k-w o5" stroke-width="1.5" />
        </g>
        <circle cx="-2" cy="0" r="2.5" class="c-d" />
      </template>
      <template v-else-if="d.kind === 'orbit'">
        <g transform="rotate(-18)">
          <path :d="ORBIT" class="ln k-f" stroke-width="1.4" stroke-dasharray="3 4" />
          <circle cx="26" cy="0" r="5" class="c-a" />
          <circle cx="-17" cy="9.7" r="3" class="c-c" />
        </g>
        <circle r="7.5" class="c-d" />
        <circle r="11" class="glow-halo" />
      </template>
      <template v-else-if="d.kind === 'comet'">
        <path :d="COMET" class="ln k-d o6" stroke-width="5" />
        <path :d="COMET" class="ln k-w" stroke-width="1.6" />
        <circle cx="22" cy="-14" r="5" class="c-w" />
        <circle cx="22" cy="-14" r="8" class="glow-halo" />
      </template>
      <template v-else-if="d.kind === 'dome'">
        <ellipse cx="0" cy="18" rx="26" ry="3.5" class="c-shadow" />
        <rect x="-20" y="0" width="40" height="18" class="c-b" />
        <path d="M-22 1 A22 22 0 0 1 22 1z" class="c-e" />
        <path d="M-3 -20 L3 -20 L4 1 H-4z" class="c-f" />
        <path d="M2 -14 L20 -30" class="ln k-a" stroke-width="5" />
        <rect x="-5" y="7" width="10" height="11" rx="1" class="c-f" />
        <path d="M-15 6 h5 v4 h-5z M10 6 h5 v4 h-5z" class="c-d lit" />
      </template>
      <template v-else-if="d.kind === 'planet'">
        <circle r="13" class="c-c" />
        <path d="M-9 -6 q9 4 18 -2 M-12 3 q12 4 23 -1" class="ln k-w o5" stroke-width="2" />
        <ellipse rx="23" ry="6" transform="rotate(-16)" class="ln k-d" stroke-width="2.5" />
        <path d="M-13 0 A13 13 0 0 1 13 0" transform="rotate(-16)" class="c-c" />
      </template>
      <path v-else-if="d.kind === 'starburst'" d="M0 -14 Q2 -2 14 0 Q2 2 0 14 Q-2 2 -14 0 Q-2 -2 0 -14z M18 -14 Q19 -10 23 -9 Q19 -8 18 -4 Q17 -8 13 -9 Q17 -10 18 -14z" class="c-d twinkle" />
      <!-- carnival of chance (statistics & probability, cycle 24) -->
      <template v-else-if="d.kind === 'ferris'">
        <!-- a Ferris wheel whose seats split it like a pie chart -->
        <path d="M-16 30 L0 2 L16 30 M-20 30 h40" class="ln k-f" stroke-width="2.5" />
        <g class="spin">
          <path v-for="(sl, j) in FERRIS" :key="j" :d="sl" :class="['c-c', 'c-d', 'c-a', 'c-b', 'c-e', 'c-w'][j]" />
          <circle r="22" class="ln k-f" stroke-width="2" />
        </g>
        <circle r="3" class="c-f" />
        <circle v-for="(c, j) in FERRIS_SEATS" :key="`s${j}`" :cx="c[0]" :cy="c[1]" r="2.6" class="c-d lit" />
      </template>
      <template v-else-if="d.kind === 'dice'">
        <ellipse cx="2" cy="15" rx="22" ry="3.5" class="c-shadow" />
        <g transform="translate(-9 3) rotate(-12)">
          <rect x="-9" y="-9" width="18" height="18" rx="4" class="c-w" />
          <rect x="-9" y="-9" width="18" height="18" rx="4" class="ln k-f" stroke-width="1.6" />
          <circle v-for="(p, j) in DIE_PIPS[d.v % 6]" :key="j" :cx="p[0]" :cy="p[1]" r="1.9" class="c-k" />
        </g>
        <g transform="translate(11 0) rotate(14)">
          <rect x="-9" y="-9" width="18" height="18" rx="4" class="c-c" />
          <circle v-for="(p, j) in DIE_PIPS[(d.v + 2) % 6]" :key="j" :cx="p[0]" :cy="p[1]" r="1.9" class="c-w" />
        </g>
      </template>
      <g v-else-if="d.kind === 'balloons'" class="bob">
        <path d="M-9 -4 Q-4 10 0 22 M0 -10 V22 M10 -2 Q5 10 0 22" class="ln k-f" stroke-width="1.2" />
        <ellipse cx="-10" cy="-12" rx="8" ry="10" class="c-c" />
        <ellipse cx="10" cy="-10" rx="8" ry="10" class="c-a" />
        <ellipse cx="0" cy="-20" rx="8" ry="10" class="c-d" />
        <path d="M-13 -17 q2 -3 4 -3 M-3 -25 q2 -3 4 -3" class="ln k-w o6" stroke-width="1.6" />
      </g>
      <template v-else-if="d.kind === 'spinner'">
        <!-- a spinner split into quarters with its arrow: chances you can see -->
        <path d="M0 16 V26 M-9 26 h18" class="ln k-f" stroke-width="2.5" />
        <path v-for="(sl, j) in SPINNER" :key="j" :d="sl" :class="['c-c', 'c-a', 'c-d', 'c-b'][j]" />
        <circle r="16" class="ln k-f" stroke-width="1.8" />
        <g class="spin-rev">
          <path d="M0 -13 L2.6 0 H-2.6z" class="c-k" />
          <path d="M0 13 L2.6 0 H-2.6z" class="c-f o5" />
        </g>
        <circle r="2.4" class="c-k" />
      </template>
      <template v-else-if="d.kind === 'tent'">
        <path d="M-26 18 L-20 -4 L0 -18 L20 -4 L26 18z" class="c-w" />
        <path d="M-20 -4 L0 -18 L-8 18 H-26z M0 -18 L8 18 H18 L20 -4z" class="c-c" />
        <path d="M-5 18 L0 2 L5 18z" class="c-f" />
        <path d="M0 -18 V-28" class="ln k-f" stroke-width="1.8" />
        <path d="M0 -28 l10 3 -10 3z" class="c-d" />
      </template>
      <template v-else-if="d.kind === 'barflags'">
        <!-- bunting whose flags are a little bar chart -->
        <path d="M-30 -16 V20 M30 -16 V20" class="ln k-f" stroke-width="2.5" />
        <path d="M-30 -14 H30" class="ln k-f" stroke-width="1.4" />
        <rect v-for="(b, j) in BAR_FLAGS[d.v % BAR_FLAGS.length]" :key="j" :x="b.x" :y="b.y" :width="b.w" :height="b.h" rx="1.2" :class="j % 2 ? 'c-a' : 'c-c'" />
        <path d="M-30 20 H30" class="ln k-k o5" stroke-width="1.5" />
      </template>
      <template v-else-if="d.kind === 'marbles'">
        <!-- a bag of coloured marbles (probability without replacement) -->
        <path d="M-15 16 Q-20 -2 -8 -8 L-10 -14 H10 L8 -8 Q20 -2 15 16z" class="c-e" />
        <path d="M-9 -9 H9" class="ln k-f" stroke-width="2" />
        <circle cx="-6" cy="-15" r="4" class="c-c" />
        <circle cx="3" cy="-17" r="4" class="c-a" />
        <circle cx="9" cy="-12" r="3.5" class="c-d" />
        <circle cx="-22" cy="14" r="3.5" class="c-a" />
        <circle cx="21" cy="15" r="3" class="c-c" />
      </template>
      <!-- harbour of navigation (coordinates & vectors, cycle 27) -->
      <template v-else-if="d.kind === 'compassrose'">
        <circle r="21" class="c-w" />
        <circle r="21" class="ln k-f" stroke-width="1.6" />
        <circle r="16" class="ln k-f o5" stroke-width="1" />
        <path :d="ROSE.minor" class="c-a" />
        <g class="swing">
          <path :d="ROSE.main" class="c-f" />
          <path :d="ROSE.north" class="c-c" />
        </g>
        <circle r="2.4" class="c-d" />
        <text x="0" y="-24" class="txt t-sm">N</text>
      </template>
      <template v-else-if="d.kind === 'vectorship'">
        <!-- a ship and the vector it sails along (the ship drifts in exactly that direction) -->
        <path d="M-26 14 q6 -3 12 0 t12 0 t12 0 t12 0" class="ln k-foam" stroke-width="1.6" />
        <path :d="SHIP_ARROW.shaft" class="ln k-c" stroke-width="2.2" stroke-dasharray="4 3" />
        <path :d="SHIP_ARROW.head" class="c-c" />
        <g class="voyage">
          <path d="M-18 2 h32 l-5 9 h-23z" class="c-f" />
          <rect x="-12" y="-6" width="18" height="8" rx="1.5" class="c-w" />
          <path d="M-9 -3 h3 v3 h-3z M-3 -3 h3 v3 h-3z M3 -3 h2 v3 h-2z" class="c-d lit" />
          <rect x="-3" y="-14" width="5" height="8" rx="1" class="c-c" />
        </g>
      </template>
      <template v-else-if="d.kind === 'beacon'">
        <!-- a beacon whose two beams are straight lines (y = mx + b) -->
        <path d="M-1 -22 L34 -36 M-1 -22 L34 -10" class="ln k-d beam-line" stroke-width="2.4" />
        <path d="M34 -36 L44 -40 M34 -10 L44 -6" class="ln k-d o5" stroke-width="1.6" stroke-dasharray="2 3" />
        <path d="M-10 18 L-7 -16 H5 L8 18z" class="c-w" />
        <path d="M-9 8 h16 l-0.6 -7 h-14.8z M-8 -6 h14 l-0.5 -6 h-13z" class="c-a" />
        <rect x="-7" y="-26" width="12" height="9" class="c-d lit" />
        <path d="M-9 -26 h16 l-8 -8z" class="c-f" />
        <path d="M-22 20 q8 -5 16 0 t16 0 t16 0" class="ln k-foam" stroke-width="2" />
      </template>
      <template v-else-if="d.kind === 'sonar'">
        <!-- circles around a centre: a point inside, one on the circle, one outside -->
        <circle r="22" class="c-b o6" />
        <circle r="22" class="ln k-a" stroke-width="1.8" />
        <circle r="14" class="ln k-a o6" stroke-width="1.2" />
        <circle r="6" class="ln k-a o5" stroke-width="1" />
        <path d="M-24 0 H24 M0 -24 V24" class="ln k-f o5" stroke-width="0.8" />
        <path d="M0 0 L0 -22" class="ln k-c spin" stroke-width="1.8" />
        <circle r="2" class="c-f" />
        <circle cx="8" cy="5" r="2.6" class="c-d lit" />
        <circle cx="13.2" cy="-17.6" r="2.6" class="c-c" />
        <circle cx="-26" cy="16" r="2.6" class="c-c" />
      </template>
      <template v-else-if="d.kind === 'anchor'">
        <path d="M0 -14 V16 M-8 -6 H8 M-16 6 Q-14 18 0 18 Q14 18 16 6" class="ln k-f" stroke-width="3.2" />
        <path d="M-19 9 l3 -5 4 4z M19 9 l-3 -5 -4 4z" class="c-f" />
        <circle cy="-18" r="4.5" class="ln k-f" stroke-width="2.6" />
        <path d="M4 -20 q14 -8 20 6" class="ln k-e" stroke-width="2" stroke-dasharray="3 2" />
      </template>
      <template v-else-if="d.kind === 'seachart'">
        <!-- a sea chart on a grid: two moves sailed one after the other, and the direct route u + v -->
        <rect x="-28" y="-22" width="56" height="44" rx="3" class="c-w" />
        <path d="M-24 -18 V18 M-16 -18 V18 M-8 -18 V18 M0 -18 V18 M8 -18 V18 M16 -18 V18 M24 -18 V18 M-24 -14 H24 M-24 -6 H24 M-24 2 H24 M-24 10 H24 M-24 18 H24" class="ln k-a o5" stroke-width="0.6" />
        <rect x="-28" y="-22" width="56" height="44" rx="3" class="ln k-f" stroke-width="1.4" />
        <path :d="CHARTS[d.v % 3].sum.shaft" class="ln k-f" stroke-width="1.6" stroke-dasharray="3 2" />
        <path :d="CHARTS[d.v % 3].sum.head" class="c-f" />
        <template v-for="(a, j) in CHARTS[d.v % 3].arrows" :key="j">
          <path :d="a.shaft" class="ln" :class="j ? 'k-a' : 'k-c'" stroke-width="2" />
          <path :d="a.head" :class="j ? 'c-a' : 'c-c'" />
        </template>
        <circle cx="-16" cy="10" r="2.2" class="c-k" />
      </template>
      <template v-else-if="d.kind === 'cargo'">
        <ellipse cx="0" cy="17" rx="28" ry="3.5" class="c-shadow" />
        <rect x="-26" y="2" width="17" height="13" rx="1" class="c-c" />
        <rect x="-8" y="2" width="17" height="13" rx="1" class="c-a" />
        <rect x="10" y="2" width="17" height="13" rx="1" class="c-d" />
        <rect x="-17" y="-12" width="17" height="13" rx="1" class="c-e" />
        <rect x="1" y="-12" width="17" height="13" rx="1" class="c-c" />
        <path d="M-22 4 v9 M-18 4 v9 M-14 4 v9 M-4 4 v9 M0 4 v9 M4 4 v9 M14 4 v9 M18 4 v9 M22 4 v9 M-13 -10 v9 M-9 -10 v9 M-5 -10 v9 M5 -10 v9 M9 -10 v9 M13 -10 v9" class="ln k-k o5" stroke-width="0.8" />
      </template>
      <!-- mountain observatory of growth (exponentials, logarithms & series, cycle 28) -->
      <template v-else-if="d.kind === 'growthtrail'">
        <!-- a slope and a trail that climbs like y = 2^x: each flag is twice as high as the one before -->
        <path d="M-30 18 L-30 16 Q10 14 28 -14 L30 18z" class="c-e o6" />
        <path :d="TRAIL.d" class="ln k-c" stroke-width="3" stroke-dasharray="5 3" />
        <circle v-for="(f, j) in TRAIL.flags.slice(0, 4)" :key="j" :cx="f[0]" :cy="f[1]" r="2.2" class="c-d" />
        <path :d="`M ${TRAIL.flags[4][0]} ${TRAIL.flags[4][1]} v -12`" class="ln k-f" stroke-width="1.8" />
        <path :d="`M ${TRAIL.flags[4][0]} ${TRAIL.flags[4][1] - 12} l 9 3 -9 3z`" class="c-c" />
      </template>
      <template v-else-if="d.kind === 'doublingtree'">
        <!-- 1 trunk, 2 branches, 4, then 8 leafy tips: doubling at every fork -->
        <g transform="translate(0 18)">
          <ellipse cx="0" cy="0" rx="20" ry="3" class="c-shadow" />
          <path :d="TREE.d" class="ln k-f" stroke-width="2.4" />
          <g class="sway">
            <circle v-for="(t, j) in TREE.tips" :key="j" :cx="t[0]" :cy="t[1]" r="4.2" class="c-a" />
          </g>
        </g>
      </template>
      <template v-else-if="d.kind === 'glacier'">
        <!-- a glacier melting by halves: 16, 8, 4, 2 -->
        <path d="M-30 14 L-20 -12 L-6 -4 L4 -18 L30 14z" class="c-e o5" />
        <rect v-for="(g, j) in GLACIER" :key="j" :x="g.x" :y="g.y" width="11" :height="g.h" rx="1.5" class="c-b" />
        <rect v-for="(g, j) in GLACIER" :key="`o${j}`" :x="g.x" :y="g.y" width="11" :height="g.h" rx="1.5" class="ln k-a" stroke-width="1" />
        <path d="M-27 18 q12 -3 24 0 t24 0 t12 0" class="ln k-foam" stroke-width="2" />
        <circle cx="-18" cy="19" r="1.4" class="c-water drip" />
      </template>
      <template v-else-if="d.kind === 'halvingsquare'">
        <!-- 1/2 + 1/4 + 1/8 + … : each piece is half of what is left, together they fill the square -->
        <rect x="-19" y="-19" width="38" height="38" rx="2" class="c-w" />
        <rect v-for="(r, j) in HALVES" :key="j" :x="r.x" :y="r.y" :width="r.w" :height="r.h" :class="['c-a', 'c-d', 'c-c', 'c-b', 'c-a', 'c-d'][j]" />
        <rect x="-18" y="-18" width="36" height="36" class="ln k-f" stroke-width="1.4" />
        <text x="-9" y="4" class="txt t-sm">½</text>
        <text x="9" y="-6" class="txt t-sm">¼</text>
      </template>
      <template v-else-if="d.kind === 'summithut'">
        <!-- a little observatory on the summit, its telescope pointing at the stars -->
        <path d="M-30 18 L-12 -4 L-2 4 L10 -8 L30 18z" class="c-e" />
        <path d="M-12 -4 l4 5 l-3 1 l-5 -2z M10 -8 l5 6 l-4 0 l-4 -3z" class="c-w" />
        <rect x="-10" y="-14" width="20" height="14" rx="1" class="c-w" />
        <path d="M-12 -14 a12 12 0 0 1 24 0z" class="c-b" />
        <path d="M-1 -25 h3 v11 h-3z" class="c-f" />
        <path d="M2 -20 L16 -30" class="ln k-f" stroke-width="3" />
        <rect x="-3" y="-8" width="6" height="8" rx="1" class="c-d lit" />
        <path :d="STAR_SEQ[1]" class="c-d twinkle" transform="translate(30 -38)" />
      </template>
      <template v-else-if="d.kind === 'starseq'">
        <!-- stars growing in a geometric sequence (each 1.5 times the one before) -->
        <path v-for="(st, j) in STAR_SEQ" :key="j" :d="st" class="c-d" :class="j === 3 ? 'twinkle' : ''" />
        <path d="M-22 10 Q0 6 17 -14" class="ln k-f o5" stroke-width="1" stroke-dasharray="2 3" />
      </template>
      <template v-else-if="d.kind === 'logsign'">
        <!-- a signpost on a logarithmic scale: 1, 10, 100, 1000 equally spaced -->
        <path d="M-12 22 V-26" class="ln k-f" stroke-width="2.6" />
        <rect x="-8" y="-26" width="30" height="46" rx="3" class="c-w" />
        <rect x="-8" y="-26" width="30" height="46" rx="3" class="ln k-f" stroke-width="1.4" />
        <path d="M-2 -20 V16" class="ln k-c" stroke-width="1.6" />
        <g v-for="m in LOG_MARKS" :key="m.label">
          <path :d="`M -5 ${m.y} H1`" class="ln k-c" stroke-width="1.6" />
          <text x="11" :y="m.y + 3" class="txt t-sm">{{ m.label }}</text>
        </g>
      </template>
      <!-- river delta of change (advanced calculus, cycle 29) -->
      <template v-else-if="d.kind === 'tangentbridge'">
        <!-- a curved bank and a straight plank bridge that touches it at exactly one point: a tangent -->
        <path d="M-30 20 L-30 8 Q0 -14 30 8 V20z" class="c-water o6" />
        <path :d="BRIDGE.bank" class="ln k-a" stroke-width="5" />
        <path :d="`M ${BRIDGE.bridge[0][0]} ${BRIDGE.bridge[0][1]} L ${BRIDGE.bridge[1][0]} ${BRIDGE.bridge[1][1]}`" class="ln k-c" stroke-width="4" />
        <path :d="`M ${BRIDGE.bridge[0][0]} ${BRIDGE.bridge[0][1]} v 9 M ${BRIDGE.bridge[1][0]} ${BRIDGE.bridge[1][1]} v 9`" class="ln k-f" stroke-width="2" />
        <circle :cx="BRIDGE.touch[0]" :cy="BRIDGE.touch[1]" r="2.6" class="c-d" />
      </template>
      <template v-else-if="d.kind === 'riemannfield'">
        <!-- a field under a curve cut into equal strips: their areas add up to the area under it -->
        <rect v-for="(r, j) in STRIPS" :key="j" :x="r.x" :y="r.y" :width="r.w" :height="r.h" :class="j % 2 ? 'c-a' : 'c-b'" />
        <rect v-for="(r, j) in STRIPS" :key="`o${j}`" :x="r.x" :y="r.y" :width="r.w" :height="r.h" class="ln k-f o5" stroke-width="0.8" />
        <path :d="FIELD_CURVE" class="ln k-c" stroke-width="2.4" />
        <path d="M-26 16 H26" class="ln k-f" stroke-width="2" />
      </template>
      <template v-else-if="d.kind === 'routeboat'">
        <!-- a paper boat on its best route across: the dashed line from the jetty to the far bank -->
        <path d="M-30 -14 Q0 -20 30 -14 V14 Q0 20 -30 14z" class="c-water o6" />
        <path d="M-26 10 L22 -10" class="ln k-f o5" stroke-width="1.6" stroke-dasharray="3 3" />
        <circle cx="-26" cy="10" r="2.4" class="c-c" />
        <circle cx="22" cy="-10" r="2.4" class="c-c" />
        <g class="voyage">
          <path d="M-8 2 h16 l-3 4 h-10z" class="c-a" />
          <path d="M0 -10 v11 h-8z" class="c-w" />
          <path d="M1 -8 l6 9 h-6z" class="c-d" />
        </g>
      </template>
      <template v-else-if="d.kind === 'reservoir'">
        <!-- a reservoir filling up: the water level is the running total (integral) of the inflow -->
        <path d="M-22 -4 h-8 v-4 h12" class="ln k-f" stroke-width="3" />
        <rect x="-20" y="-16" width="40" height="34" rx="3" class="c-w" />
        <rect x="-18" y="2" width="36" height="14" class="c-water" />
        <path d="M-18 2 q4.5 -2 9 0 t9 0 t9 0 t9 0" class="ln k-foam" stroke-width="1.6" />
        <rect x="-20" y="-16" width="40" height="34" rx="3" class="ln k-f" stroke-width="2" />
        <path d="M12 -12 h6 M14 -6 h4 M12 0 h6 M14 6 h4 M12 12 h6" class="ln k-f" stroke-width="1.2" />
        <circle cx="-15" cy="-4" r="1.6" class="c-water drip" />
      </template>
      <template v-else-if="d.kind === 'lilypads'">
        <!-- lily pads that grow in proportion to their size (dy/dx = ky): each 1.45 times the last -->
        <ellipse cx="0" cy="4" rx="30" ry="14" class="c-water o6" />
        <g v-for="(l, j) in LILIES" :key="j" :transform="`translate(${l.x} ${l.y})`">
          <path :d="`M 0 0 L ${l.r} ${-l.r * 0.35} A ${l.r} ${l.r} 0 1 1 ${l.r} ${l.r * 0.35} Z`" class="c-a" />
        </g>
        <circle cx="22" cy="4" r="2.2" class="c-c" />
      </template>
      <template v-else-if="d.kind === 'openbox'">
        <!-- the net of an open box: cut a square from each corner, fold up the sides -->
        <path :d="BOX.outline" class="c-d" />
        <path :d="BOX.folds" class="ln k-f o5" stroke-width="1" stroke-dasharray="2 2" />
        <path :d="BOX.outline" class="ln k-f" stroke-width="1.6" />
        <path d="M-20 -20 h9 v9 h-9z M11 -20 h9 v9 h-9z M-20 11 h9 v9 h-9z M11 11 h9 v9 h-9z" class="ln k-c o6" stroke-width="1" stroke-dasharray="2 2" />
      </template>
      <template v-else-if="d.kind === 'deltafan'">
        <!-- a river fanning out into channels as it reaches the sea -->
        <path d="M-4 -24 Q-2 -6 -24 18 M-2 -24 Q0 -4 0 20 M0 -24 Q2 -6 24 18 M-1 -10 Q-12 2 -12 20 M1 -10 Q12 2 12 20" class="ln k-foam" stroke-width="6" />
        <path d="M-4 -24 Q-2 -6 -24 18 M-2 -24 Q0 -4 0 20 M0 -24 Q2 -6 24 18 M-1 -10 Q-12 2 -12 20 M1 -10 Q12 2 12 20" class="ln k-a" stroke-width="2.6" />
        <path d="M-28 20 H28" class="ln k-e" stroke-width="2" />
      </template>
      <!-- castle of logic (logic, sets & matrices, cycle 30) -->
      <template v-else-if="d.kind === 'logicgate'">
        <!-- a castle gate with a switch on each side; its lamp lights only when both are up (p ∧ q) -->
        <path d="M-24 18 V-12 h6 v-6 h6 v6 h6 v-6 h6 v6 h6 v-6 h6 v6 h6 v-6 h6 V18z" class="c-e" />
        <path d="M-9 18 V2 A9 9 0 0 1 9 2 V18z" class="c-f" />
        <path d="M-5 18 V4 M0 18 V-6 M5 18 V4" class="ln k-e o6" stroke-width="1.2" />
        <rect x="-21" y="2" width="8" height="10" rx="1.5" class="c-w" />
        <rect x="13" y="2" width="8" height="10" rx="1.5" class="c-w" />
        <path :d="d.v % 2 === 0 ? 'M-17 7 L-15 -1' : 'M-17 7 L-15 15'" class="ln k-f" stroke-width="2.2" />
        <path :d="d.v % 3 !== 2 ? 'M17 7 L19 -1' : 'M17 7 L19 15'" class="ln k-f" stroke-width="2.2" />
        <circle cx="0" cy="-8" r="4.5" :class="gateLit(d.v) ? 'c-d lamp-on' : 'c-w'" />
        <circle cx="0" cy="-8" r="4.5" class="ln k-f" stroke-width="1.4" />
      </template>
      <template v-else-if="d.kind === 'matrixyard'">
        <!-- a courtyard tiled as a 3 × 3 matrix between two big brackets; the diagonal tiles stand out -->
        <rect v-for="tl in YARD.tiles" :key="`${tl.r}${tl.c}`" :x="tl.x" :y="tl.y" :width="tl.w" :height="tl.h" rx="1.5" :class="tl.r === tl.c ? 'c-a' : 'c-b'" />
        <path :d="YARD.brackets" class="ln k-f" stroke-width="2.6" />
      </template>
      <template v-else-if="d.kind === 'vennfountain'">
        <!-- two round basins that overlap like a Venn diagram: the shared water is A ∩ B -->
        <circle :cx="FOUNTAIN.a[0]" :cy="FOUNTAIN.a[1]" r="15" class="c-water o6" />
        <circle :cx="FOUNTAIN.b[0]" :cy="FOUNTAIN.b[1]" r="15" class="c-water o6" />
        <path :d="FOUNTAIN.lens" class="c-water" />
        <circle :cx="FOUNTAIN.a[0]" :cy="FOUNTAIN.a[1]" r="15" class="ln k-e" stroke-width="2.4" />
        <circle :cx="FOUNTAIN.b[0]" :cy="FOUNTAIN.b[1]" r="15" class="ln k-e" stroke-width="2.4" />
        <path d="M0 4 V-16 M0 -16 Q-6 -16 -8 -8 M0 -16 Q6 -16 8 -8" class="ln k-foam" stroke-width="1.8" />
        <circle cx="0" cy="-12" r="1.5" class="c-water drip" />
      </template>
      <template v-else-if="d.kind === 'castletower'">
        <!-- a round tower with battlements, a window and a pennant -->
        <path d="M-12 22 V-8 h-3 v-8 h6 v4 h4 v-4 h6 v4 h4 v-4 h6 v8 h-3 V22z" class="c-e" />
        <path d="M-12 22 V-8 h24 V22z" class="ln k-f o5" stroke-width="1" />
        <path d="M-3 22 V12 A3 3 0 0 1 3 12 V22z" class="c-f" />
        <rect x="-2" y="-3" width="4" height="7" rx="2" class="c-f" />
        <path d="M0 -16 V-30" class="ln k-f" stroke-width="1.6" />
        <path d="M0 -30 l11 3.5 -11 3.5z" class="c-c sway" />
      </template>
      <template v-else-if="d.kind === 'leverrow'">
        <!-- one row of a truth table: two levers (up = true) and the lamp of p ∧ q for that row -->
        <rect x="-26" y="-6" width="52" height="22" rx="4" class="c-e" />
        <rect x="-26" y="-6" width="52" height="22" rx="4" class="ln k-f" stroke-width="1.6" />
        <g transform="translate(-14 6)"><path :d="lever(leverRow(d.v).a)" class="ln k-f" stroke-width="2.4" /><circle r="2.6" class="c-f" /></g>
        <g transform="translate(0 6)"><path :d="lever(leverRow(d.v).b)" class="ln k-f" stroke-width="2.4" /><circle r="2.6" class="c-f" /></g>
        <circle cx="15" cy="5" r="5" :class="leverRow(d.v).lamp ? 'c-d lamp-on' : 'c-w'" />
        <circle cx="15" cy="5" r="5" class="ln k-f" stroke-width="1.4" />
      </template>
      <template v-else-if="d.kind === 'bracketarch'">
        <!-- an archway whose two sides are matrix brackets, ivy on top -->
        <path d="M-16 -20 h-8 v42 h8 M16 -20 h8 v42 h-8" class="ln k-e" stroke-width="5" />
        <path d="M-16 -20 h-8 v42 h8 M16 -20 h8 v42 h-8" class="ln k-f o5" stroke-width="1.2" />
        <path d="M-24 -20 Q0 -36 24 -20" class="ln k-a" stroke-width="3" />
        <circle cx="-14" cy="-26" r="3" class="c-a" />
        <circle cx="0" cy="-29" r="3.4" class="c-a" />
        <circle cx="14" cy="-26" r="3" class="c-a" />
        <path d="M-12 22 H12" class="ln k-e o6" stroke-width="2" stroke-dasharray="3 3" />
      </template>
      <template v-else-if="d.kind === 'setbanner'">
        <!-- a banner on a pole with the symbol of the intersection of two sets -->
        <path d="M-14 24 V-26" class="ln k-f" stroke-width="2.4" />
        <path d="M-14 -24 H16 V2 L1 -4 L-14 2z" class="c-c" />
        <text x="1" y="-6" class="txt t-mid t-light">∩</text>
        <circle cx="-14" cy="-27" r="2.4" class="c-d" />
      </template>
      <!-- mine of roots (algebra III, cycle 46) -->
      <template v-else-if="d.kind === 'minetunnel'">
        <!-- a tunnel in the rock with its timber frame and rails coming out -->
        <path d="M-28 20 Q-28 -8 -12 -20 Q4 -28 18 -16 Q28 -6 28 20z" class="c-e" />
        <path d="M-13 20 V-2 A13 13 0 0 1 13 -2 V20z" class="c-f" />
        <path d="M-13 20 V-4 M13 20 V-4 M-17 -5 H17" class="ln k-c" stroke-width="4" />
        <path d="M-4 6 L-8 20 M4 6 L8 20 M-5 11 H5 M-7 16 H7" class="ln k-b" stroke-width="1.6" />
      </template>
      <template v-else-if="d.kind === 'minecart'">
        <!-- a cart on the rails; what it carries is x -->
        <path d="M-28 21 H28" class="ln k-f" stroke-width="2" />
        <rect x="-10" y="-16" width="20" height="16" rx="2" class="c-d" />
        <text x="0" y="-8" class="txt t-mid">x</text>
        <path d="M-22 -2 H22 L16 14 H-16z" class="c-c" />
        <path d="M-22 -2 H22" class="ln k-f" stroke-width="2.4" />
        <circle cx="-10" cy="16" r="4.6" class="c-f" />
        <circle cx="10" cy="16" r="4.6" class="c-f" />
        <circle cx="-10" cy="16" r="1.6" class="c-b" />
        <circle cx="10" cy="16" r="1.6" class="c-b" />
      </template>
      <template v-else-if="d.kind === 'rootcrystal'">
        <!-- crystals growing under a root sign -->
        <path d="M-6 20 L-10 4 L-4 -6 L2 4 L0 20z" class="c-water" />
        <path d="M4 20 L3 8 L9 -2 L15 8 L13 20z" class="c-water o6" />
        <path d="M-10 4 L-4 8 L2 4 M-4 8 V20 M3 8 L9 12 L15 8 M9 12 V20" class="ln k-foam" stroke-width="1.2" />
        <path d="M-27 4 L-22 1 L-16 18 L-13 -18 H22" class="ln k-f" stroke-width="2.6" />
        <circle cx="19" cy="-8" r="1.8" class="c-d drip" />
      </template>
      <template v-else-if="d.kind === 'mineladder'">
        <!-- steps cut in the rock, each one lower (Ruffini lowers the degree), and a ladder -->
        <path d="M-28 22 V-14 H-10 V-2 H8 V10 H26 V22z" class="c-e" />
        <path d="M-28 -14 H-10 V-2 H8 V10 H26" class="ln k-f" stroke-width="2" />
        <path d="M-22 -28 L-12 22 M-14 -30 L-4 20" class="ln k-c" stroke-width="2.4" />
        <path d="M-20 -20 L-12.5 -21.5 M-18 -10 L-10.5 -11.5 M-16 0 L-8.5 -1.5 M-14 10 L-6.5 8.5" class="ln k-c" stroke-width="2" />
      </template>
      <template v-else-if="d.kind === 'minelamp'">
        <!-- a lamp hanging from a post -->
        <path d="M-14 22 V-24 H8 M-14 -12 L-4 -24" class="ln k-c" stroke-width="3" />
        <path d="M8 -24 V-14" class="ln k-f" stroke-width="1.6" />
        <circle cx="8" cy="-3" r="13" class="c-d o5 lamp-on" />
        <path d="M2 -12 H14 V-9 H2z M1 6 H15 V9 H1z" class="c-f" />
        <path d="M3 -9 H13 L15 6 H1z" class="c-d lamp-on" />
      </template>
      <template v-else-if="d.kind === 'pickaxe'">
        <!-- a pickaxe leaning on a rock with veins -->
        <path d="M-24 20 Q-26 4 -10 2 Q6 -4 16 8 Q24 12 22 20z" class="c-e" />
        <path d="M-14 14 l5 -5 4 4 5 -6" class="ln k-d" stroke-width="2" />
        <path d="M-4 18 L14 -20" class="ln k-c" stroke-width="3.4" />
        <path d="M-2 -20 Q14 -30 26 -10 Q14 -20 -2 -20z" class="c-f" />
      </template>
      <template v-else-if="d.kind === 'powerboard'">
        <!-- a wooden board with a power of x -->
        <path d="M0 22 V2" class="ln k-c" stroke-width="3.4" />
        <rect x="-19" y="-22" width="38" height="24" rx="3" class="c-b" />
        <rect x="-19" y="-22" width="38" height="24" rx="3" class="ln k-c" stroke-width="2.4" />
        <text x="0" y="-9" class="txt t-mid">x⁴</text>
      </template>
      <!-- glider valley (the study of functions, cycle 48) -->
      <template v-else-if="d.kind === 'gliderarc'">
        <!-- a glider at the end of its trail -->
        <path d="M-28 16 Q-14 -22 6 -8" class="ln k-f" stroke-width="1.8" stroke-dasharray="4 4" />
        <path d="M2 -8 L28 -20 L16 10 L11 0z" class="c-b" />
        <path d="M11 0 L28 -20 L8 12z" class="c-c" />
      </template>
      <template v-else-if="d.kind === 'peakflag'">
        <!-- a hill ∩ with a flag at its maximum -->
        <path d="M-28 20 Q-14 -10 0 -10 Q14 -10 28 20z" class="c-a" />
        <path d="M-28 20 Q-14 -10 0 -10 Q14 -10 28 20" class="ln k-f" stroke-width="2" />
        <path d="M0 -10 V-28" class="ln k-f" stroke-width="2" />
        <path d="M0 -28 L14 -23.5 L0 -19z" class="c-d" />
      </template>
      <template v-else-if="d.kind === 'dipball'">
        <!-- a dip ∪ with a ball resting at its minimum -->
        <path d="M-28 -12 Q-14 18 0 18 Q14 18 28 -12 V22 H-28z" class="c-e" />
        <path d="M-28 -12 Q-14 18 0 18 Q14 18 28 -12" class="ln k-f" stroke-width="2" />
        <circle cx="0" cy="11" r="6.5" class="c-d" />
      </template>
      <template v-else-if="d.kind === 'asymwall'">
        <!-- a curve climbing beside a dashed line it never touches -->
        <path d="M18 -28 V22" class="ln k-f" stroke-width="2" stroke-dasharray="5 4" />
        <path d="M-28 16 Q8 14 13 -26" class="ln k-c" stroke-width="3" />
        <path d="M-28 21 H28" class="ln k-f" stroke-width="1.8" />
      </template>
      <template v-else-if="d.kind === 'areafield'">
        <!-- a field between two curves, ploughed in strips -->
        <path d="M-26 4 Q0 -34 26 4 Q0 26 -26 4z" class="c-a" />
        <path d="M-16 -7 V9 M-8 -13 V13 M0 -15 V15 M8 -13 V13 M16 -7 V9" class="ln k-b" stroke-width="2" />
        <path d="M-26 4 Q0 -34 26 4 Q0 26 -26 4z" class="ln k-f" stroke-width="2" />
      </template>
      <template v-else-if="d.kind === 'windsock'">
        <path d="M-12 22 V-22" class="ln k-f" stroke-width="2.6" />
        <path d="M-12 -22 L22 -15 V-6 L-12 -6z" class="c-water" />
        <path d="M-2 -20 V-6 H6 V-18.3z M14 -16.6 V-6 H22 V-15z" class="c-b" />
      </template>
      <template v-else-if="d.kind === 'curveboard'">
        <!-- a board with f″ and the shapes it tells -->
        <path d="M0 22 V4" class="ln k-c" stroke-width="3.4" />
        <rect x="-21" y="-24" width="42" height="29" rx="3" class="c-b" />
        <rect x="-21" y="-24" width="42" height="29" rx="3" class="ln k-c" stroke-width="2.4" />
        <path d="M-16 -4 Q-10 -26 -4 -4" class="ln k-f" stroke-width="2.2" />
        <path d="M4 -16 Q10 6 16 -16" class="ln k-f" stroke-width="2.2" />
      </template>
      <!-- generic -->
      <template v-else-if="d.kind === 'hill'">
        <path d="M-34 14 Q-14 -20 8 14z" class="c-b" />
        <path d="M-6 14 Q12 -10 30 14z" class="c-a o6" />
        <rect x="-15.5" y="-12" width="3" height="8" class="c-f" />
        <circle cx="-14" cy="-14" r="6" class="c-a" />
      </template>
      <path v-else-if="d.kind === 'spark'" d="M0 -12 Q2 -2 12 0 Q2 2 0 12 Q-2 2 -12 0 Q-2 -2 0 -12z" class="c-d" />
    </g>

    <!-- Night only: fireflies, stars, glowing plankton -->
    <g class="night-only">
      <circle v-for="(s, i) in L.night" :key="`n${i}`" :cx="s.x" :cy="s.y" :r="2 + s.v * 0.6" class="glow" :class="s.v === 0 ? 'twinkle' : `tw${s.v}`" />
    </g>
  </svg>
</template>

<style scoped>
/* sprites an edge would cut in half (the map is 410–600px wide below 640px and from 900px): only where the whole scene shows */
@media (max-width: 639px), (min-width: 900px) {
  .decor-wide {
    display: none;
  }
}
.scenery {
  position: absolute;
  top: 0;
  left: 50%;
  transform: translateX(-50%);
  pointer-events: none;
  overflow: visible;
  max-width: none; /* the SVG is 600px wide on purpose: its .map clips it */
  /* Paint off-screen worlds' scenery lazily (its size never depends on its content). */
  content-visibility: auto;
}
.ln {
  fill: none;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.o5 {
  opacity: 0.5;
}
.o6 {
  opacity: 0.6;
}
.c-a { fill: var(--sa); }
.c-b { fill: var(--sb); }
.c-c { fill: var(--sc); }
.c-d { fill: var(--sd); }
.c-e { fill: var(--se); }
.c-f { fill: var(--sf); }
.c-w { fill: var(--sw); }
.c-k { fill: var(--sk); }
.c-shadow { fill: var(--sk); opacity: 0.12; }
.c-water { fill: var(--water); }
.c-sea { fill: var(--water); }
.k-a { stroke: var(--sa); }
.k-b { stroke: var(--sb); }
.k-c { stroke: var(--sc); }
.k-e { stroke: var(--se); }
.k-f { stroke: var(--sf); }
.k-w { stroke: var(--sw); }
.k-k { stroke: var(--sk); }
.k-d { stroke: var(--sd); }
.c-g { fill: var(--sg, var(--sw)); }
.sq { stroke: var(--sf); stroke-width: 1.5; }
.k-foam { stroke: var(--foam); }
.k-weed { stroke: var(--weed); }
.slice { stroke: var(--se); stroke-width: 1.2; }
.tag { stroke: var(--sf); stroke-width: 1.5; }
.pad {
  fill: var(--pad);
  stroke: var(--pad-line);
  stroke-width: 3;
}
.txt {
  fill: var(--sk);
  font: 900 13px var(--font-num);
}
.t-mid {
  text-anchor: middle;
  font-size: 11px;
}
.t-sm {
  text-anchor: middle;
  font-size: 9px;
}
.t-boat {
  fill: var(--sf);
}
/* castle banner symbol (cycle 30): white on the red cloth */
.t-light {
  fill: #ffffff;
  font-size: 15px;
}
.txt.zero {
  font-size: 13px;
}
/* Depth ruler: labels right-aligned left of the line (never under the node labels, cycle 10). */
.t-ruler {
  text-anchor: end;
  font-size: 11px;
}
.t-xs {
  text-anchor: middle;
  font: italic 900 9px var(--font-num);
  fill: #ffffff;
}
.t-sign {
  text-anchor: middle;
  font: italic 900 9px var(--font-num);
  fill: #ffffff;
}
.t-it {
  font-style: italic;
}
.beam {
  opacity: 0.45;
}
.t-box {
  text-anchor: middle;
  font: italic 900 15px var(--font-num);
  fill: var(--sw);
}
.night-only {
  display: none;
}
.glow {
  fill: var(--glow);
}
.glow-halo {
  fill: var(--glow);
  opacity: 0.35;
}

/* ---- Palettes: light ---- */
.scenery {
  --sk: #2a2350;
  --sw: #ffffff;
  --foam: rgba(255, 255, 255, 0.85);
  --glow: #fff6a8;
  --water: #9fd8f5;
  --weed: #3fa45b;
}
.sc-meadow {
  --sa: #5fbf5a; --sb: #9ad97a; --sc: #ff7aa8; --sd: #ffd23f; --se: #c9c3d8; --sf: #9a93b2;
  --pad: #b6e59a; --pad-line: #93d277;
}
.sc-river {
  --sa: #4fb36d; --sb: #8fd6a0; --sc: #ff8a3d; --sd: #ffd23f; --se: #c79a62; --sf: #8d6436;
  --water: #7cc8f0; --pad: #f1dfae; --pad-line: #e0c88a;
}
.sc-orchard {
  --sa: #3fa45b; --sb: #e7dc8e; --sc: #ff5a4f; --sd: #ffb02e; --se: #b98652; --sf: #8a5a2b;
  --pad: #d9b98a; --pad-line: #c69f6a;
}
.sc-bakery {
  --sa: #51b8a8; --sb: #ffe7c2; --sc: #ff6b6b; --sd: #ffc94a; --se: #d9a066; --sf: #9a6232;
  --pad: #ffffff; --pad-line: #f2c9a0;
}
.sc-market {
  --sa: #3fa45b; --sb: #ffd9a8; --sc: #ff5470; --sd: #ffc226; --se: #c48c58; --sf: #7d5530;
  --pad: #ffd1dc; --pad-line: #ff9fb6;
}
.sc-mountain {
  --sa: #8b93b8; --sb: #b9c0dd; --sc: #ff7a59; --sd: #ffc94a; --se: #f2b880; --sf: #7a5a3a;
  --water: #5fb2e8; --foam: rgba(255, 255, 255, 0.9); --sk: #1f2a55;
  --pad: #d6dbee; --pad-line: #aab3d6;
}
.sc-workshop {
  --sa: #6c8cd5; --sb: #f3dcb4; --sc: #ff7a59; --sd: #ffc94a; --se: #c8915a; --sf: #7a5232;
  --pad: #f0d9b5; --pad-line: #d3ac78;
}
.sc-builder {
  --sa: #5aa9e6; --sb: #bfe0f7; --sc: #ff6b4a; --sd: #ffc226; --se: #8e9ab0; --sf: #44506a; --sg: #e6f2fc;
  --pad: #ffffff; --pad-line: #9cc6ea;
}
.sc-city {
  --sa: #7a6fd0; --sb: #b9b2e6; --sc: #e0344f; --sd: #ffc226; --se: #6e6a80; --sf: #4a4560;
  --pad: #ffffff; --pad-line: #c9c2e6;
}
.sc-coast {
  --sa: #3fa45b; --sb: #e9d9a6; --sc: #e8434f; --sd: #ffc226; --se: #9aa3b5; --sf: #555a70;
  --water: #7cc8f0; --foam: #4aa3d6; --pad: #fff3d0; --pad-line: #e3c98a;
}
.sc-observatory {
  --sa: #5b5fd6; --sb: #c9cbf2; --sc: #ff7a59; --sd: #ffc226; --se: #a9add6; --sf: #44477a;
  --pad: #ffffff; --pad-line: #b8bcf0;
}
.sc-fairground {
  --sa: #2fa3e0; --sb: #8fe0b0; --sc: #e8336f; --sd: #ffc226; --se: #c99a6a; --sf: #6a4a7a;
  --pad: #fff0f7; --pad-line: #f4a6cc;
}
.sc-harbour {
  --sa: #2f7fc1; --sb: #a9d8f2; --sc: #e8434f; --sd: #ffc226; --se: #8a9bb0; --sf: #2c4f8f;
  --water: #9fd8f5; --foam: #4aa3d6; --pad: #ffffff; --pad-line: #9cc6ea;
}
.sc-delta {
  --sa: #3f8f4a; --sb: #b9dc8a; --sc: #d0602c; --sd: #ffc94a; --se: #b6ab8a; --sf: #3e4a1a;
  --water: #8fd2ea; --foam: #5cb2d8; --pad: #ffffff; --pad-line: #b9cc7a;
}
.sc-castle {
  --sa: #4f9a5a; --sb: #d6dde8; --sc: #c4473f; --sd: #ffc94a; --se: #b7b0a4; --sf: #3c4658;
  --water: #8fcdef; --foam: #4aa3d6; --pad: #ffffff; --pad-line: #a9b8cc;
}
.sc-mine {
  --sa: #6a8f4a; --sb: #ecd9bd; --sc: #a8662f; --sd: #ffc94a; --se: #c3ab90; --sf: #4a3420;
  --water: #8fd6e6; --foam: #4a9fb8; --pad: #ffffff; --pad-line: #cfae88;
}
.sc-gliders {
  --sa: #6aa85a; --sb: #f2f8f6; --sc: #2f7d86; --sd: #ffc94a; --se: #b7c7bd; --sf: #1f4a55;
  --water: #f2a65a; --foam: #c4762c; --pad: #ffffff; --pad-line: #9cc0c6;
}
.sc-summit {
  --sa: #3f9a5c; --sb: #cdeaf7; --sc: #c4572a; --sd: #ffc226; --se: #a9a2b8; --sf: #4b3d5e;
  --water: #8fcdef; --foam: #6fb6e0; --pad: #ffffff; --pad-line: #e6b59c;
}
.sc-generic {
  --sa: var(--w-main); --sb: var(--w-soft); --sc: var(--c-pink); --sd: var(--c-yellow); --se: #c9c3d8; --sf: #9a93b2;
  --pad: var(--w-soft); --pad-line: var(--w-main);
}
/* Below the sea level the pads are coral reefs and the ruler text stays readable. */

/* ---- Palettes: dark (night versions of each place) ---- */
:root[data-theme='dark'] .scenery {
  --sk: #e9e6ff;
  --sw: #dcd8f5;
  --foam: rgba(220, 230, 255, 0.55);
  --glow: #fff38a;
  --water: #1c3d66;
  --weed: #2f8a55;
}
:root[data-theme='dark'] .sc-meadow {
  --sa: #2f7a4a; --sb: #3e8f57; --sc: #c45a88; --sd: #d9b23a; --se: #5d587e; --sf: #423d63;
  --pad: #24543a; --pad-line: #2f6b49; --glow: #d8ff7a;
}
:root[data-theme='dark'] .sc-river {
  --sa: #2c7a4a; --sb: #2f6b4a; --sc: #d9772f; --sd: #d9b23a; --se: #7a5c3c; --sf: #5a4028;
  --water: #1b4f80; --pad: #4a4130; --pad-line: #5e5238;
}
:root[data-theme='dark'] .sc-orchard {
  --sa: #2a7341; --sb: #4d4a2e; --sc: #e0574d; --sd: #d9962a; --se: #7a5636; --sf: #5a3d22;
  --pad: #4a3b28; --pad-line: #5e4a32; --glow: #d8ff7a;
}
:root[data-theme='dark'] .sc-bakery {
  --sa: #2f7f74; --sb: #5a4636; --sc: #c9545a; --sd: #ffcf5a; --se: #8a6440; --sf: #5e4026;
  --pad: #3a3352; --pad-line: #6a5a7a;
}
:root[data-theme='dark'] .sc-market {
  --sa: #2a7341; --sb: #5a4630; --sc: #d9465f; --sd: #ffc94a; --se: #7a5636; --sf: #4e3620;
  --pad: #4a2440; --pad-line: #7a3a62;
}
:root[data-theme='dark'] .sc-mountain {
  --sa: #4a4f7a; --sb: #5d6390; --sc: #e06a4a; --sd: #e0b040; --se: #9a7250; --sf: #5a4028;
  --water: #13335c; --sk: #e9e6ff;
  --pad: #3a3f66; --pad-line: #565c8a;
}
:root[data-theme='dark'] .sc-workshop {
  --sa: #5a74b8; --sb: #6a5238; --sc: #d9643f; --sd: #e0b040; --se: #9a7048; --sf: #5a3d22;
  --pad: #3e3224; --pad-line: #5e4a32;
}
:root[data-theme='dark'] .sc-builder {
  --sa: #3d7fbf; --sb: #2c4d78; --sc: #e0603f; --sd: #e0b040; --se: #8792ad; --sf: #2a3550; --sg: #13294a;
  --pad: #1e3558; --pad-line: #3d6596;
}
:root[data-theme='dark'] .sc-city {
  --sa: #4b4490; --sb: #3a3566; --sc: #c8304a; --sd: #e0b040; --se: #6a6684; --sf: #9a95b8;
  --pad: #2e2a48; --pad-line: #4c4678;
}
:root[data-theme='dark'] .sc-coast {
  --sa: #2c7a4a; --sb: #5a4e34; --sc: #c8384a; --sd: #ffd95a; --se: #5d6378; --sf: #a3abc6;
  --water: #1b4f80; --foam: rgba(150, 200, 255, 0.6); --pad: #3c3a34; --pad-line: #5e5a4a;
}
:root[data-theme='dark'] .sc-observatory {
  --sa: #6a6fe0; --sb: #3a3d80; --sc: #e06a4a; --sd: #ffd95a; --se: #4a4e86; --sf: #a3a8e0;
  --pad: #23255a; --pad-line: #4a4fa0;
}
:root[data-theme='dark'] .sc-fairground {
  --sa: #2a86c0; --sb: #2f6b50; --sc: #d0305f; --sd: #ffd95a; --se: #8a6a4a; --sf: #c8a8e0;
  --pad: #3a1d36; --pad-line: #7a3a6a;
}
:root[data-theme='dark'] .sc-harbour {
  --sa: #4d93d6; --sb: #1d4a72; --sc: #d0404c; --sd: #ffd95a; --se: #5d6c84; --sf: #a9c2ee;
  --water: #1b4f80; --foam: rgba(150, 200, 255, 0.6); --pad: #1a2d4e; --pad-line: #3d6596;
}
:root[data-theme='dark'] .sc-delta {
  --sa: #4f8f3a; --sb: #3d5a26; --sc: #e08a4c; --sd: #e6c14a; --se: #5a6650; --sf: #cfe39a;
  --water: #1d4f6e; --foam: rgba(140, 200, 240, 0.55); --pad: #222c16; --pad-line: #56702a;
}
:root[data-theme='dark'] .sc-castle {
  --sa: #3f8a50; --sb: #2c3648; --sc: #d0605a; --sd: #ffd95a; --se: #5a5a66; --sf: #b9c6dc;
  --water: #1f5a86; --foam: rgba(150, 210, 255, 0.6); --pad: #1e2636; --pad-line: #4a5a78;
}
:root[data-theme='dark'] .sc-mine {
  --sa: #5a7f3e; --sb: #4a3826; --sc: #b87a42; --sd: #ffd95a; --se: #5e4c3a; --sf: #e6cba8;
  --water: #2a7f96; --foam: rgba(170, 230, 245, 0.7); --pad: #2c2118; --pad-line: #7a5c3e;
}
:root[data-theme='dark'] .sc-gliders {
  --sa: #4c8a48; --sb: #24404a; --sc: #63bcc7; --sd: #ffd95a; --se: #40575c; --sf: #c4e6ec;
  --water: #e08a3c; --foam: rgba(255, 200, 150, 0.7); --pad: #15262c; --pad-line: #3f6a72;
}
:root[data-theme='dark'] .sc-summit {
  --sa: #3f8a58; --sb: #2b5878; --sc: #e07a4c; --sd: #ffd95a; --se: #5a5470; --sf: #c9b8e6;
  --water: #1f5a86; --foam: rgba(150, 210, 255, 0.6); --pad: #2e2238; --pad-line: #7a4e3e;
}
:root[data-theme='dark'] .sc-generic {
  --se: #5d587e; --sf: #423d63;
}
/* Lit windows and glowing things at night. */
:root[data-theme='dark'] .lit {
  fill: #ffd95a;
}
:root[data-theme='dark'] .m-cloud {
  opacity: 0.4;
}
:root[data-theme='dark'] .beam {
  opacity: 0.7;
}
/* harbour beacon at night: the beams glow */
:root[data-theme='dark'] .beam-line {
  stroke: #ffe680;
}
:root[data-theme='dark'] .jelly {
  fill: #c9a8ff;
}
:root[data-theme='dark'] .night-only {
  display: inline;
}

/* Gentle ambient motion, only when the user allows it (transform/opacity only: cheap to animate). */
@media (prefers-reduced-motion: no-preference) {
  .sway,
  .bob,
  .drift,
  .voyage,
  .drip,
  .twinkle {
    transform-box: fill-box;
    transform-origin: 50% 100%;
  }
  .spin,
  .spin-rev {
    transform-box: fill-box;
    transform-origin: 50% 50%;
    animation: spin 14s linear infinite;
  }
  .spin-rev {
    animation-direction: reverse;
    animation-duration: 9s;
  }
  .sway {
    animation: sway 4.5s ease-in-out infinite alternate;
  }
  .bob {
    animation: bob 3.2s ease-in-out infinite alternate;
  }
  .drift {
    animation: drift 9s ease-in-out infinite alternate;
  }
  .twinkle {
    animation: twinkle 2.8s ease-in-out infinite alternate;
  }
  /* harbour (cycle 27): the ship sails along its own arrow (24, −13), the compass needle swings */
  .voyage {
    animation: voyage 5s ease-in-out infinite alternate;
  }
  /* summit (cycle 28): melt water drips from the glacier */
  .drip {
    animation: drip 2.6s ease-in infinite;
  }
  .swing {
    transform-box: view-box;
    transform-origin: 0 0;
    animation: swing 6s ease-in-out infinite alternate;
  }
  .m-flower:nth-of-type(2n) .sway,
  .m-reeds:nth-of-type(2n) .sway {
    animation-delay: -2s;
  }
}
@keyframes sway {
  from { transform: rotate(-4deg); }
  to { transform: rotate(4deg); }
}
@keyframes bob {
  from { transform: translateY(-1.5px); }
  to { transform: translateY(1.5px); }
}
@keyframes drift {
  from { transform: translateX(-6px); }
  to { transform: translateX(6px); }
}
@keyframes spin {
  to { transform: rotate(360deg); }
}
@keyframes voyage {
  from { transform: translate(0, 0); }
  to { transform: translate(7.4px, -4px); }
}
@keyframes drip {
  0% { opacity: 0; transform: translateY(-6px); }
  30% { opacity: 1; }
  100% { opacity: 0; transform: translateY(4px); }
}
@keyframes swing {
  from { transform: rotate(-8deg); }
  to { transform: rotate(8deg); }
}
@keyframes twinkle {
  from { opacity: 0.25; }
  to { opacity: 1; }
}
</style>
