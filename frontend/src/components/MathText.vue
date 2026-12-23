<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Locale } from '@/api/types'
import { vScrollFocus } from '@/utils/scrollFocus'
import MathTokens from './MathTokens.vue'
import {
  bindUnits,
  groupUnits,
  layoutExpression,
  localizeDecimals,
  localizePercent,
  parseMath,
  prettyMinus,
  braceElements,
  splitAtOperators,
  splitBraceList,
  textWidth,
  widthClass,
  type MathGroup,
  type MathToken,
} from '@/utils/math'

/**
 * Renders a question text with stacked fractions, superscript powers and square roots.
 * Pure HTML + CSS classes (CSP-safe). Each math piece is a labelled `role="img"` so screen readers
 * say "3 over 4" instead of "3 slash 4".
 *
 * Since cycle 17 equations never break across lines: in prose every equation is one
 * `white-space: nowrap` unit (`.m-unit`; a long one scrolls in its own box), and with `display`
 * (a question's expression, a lesson's maths line, a choice) the whole text is laid out by
 * `layoutExpression`: one unit per line, two or more given equations stacked and aligned on `=`,
 * sized down a little to fit its box and scrolling sideways inside that box when still too wide.
 */
const props = defineProps<{
  text: string
  locale?: Locale
  display?: boolean
  /** Inside a narrow box (a match item): a long brace list may break after its commas instead of scrolling (cycle 32). */
  wrap?: boolean
}>()
const { locale: uiLocale, t } = useI18n()
const scrollLabel = computed(() => t('a11y.mathScroll'))

/** The text with each number tied to its unit ("30 min": no break between them, cycle 31). */
const source = computed(() => bindUnits(props.text ?? ''))
const tokens = computed<MathToken[]>(() => {
  // Decimals only when asked (prompts may contain lists like "3,4"); the percent sign always follows the locale.
  const text = props.locale ? localizeDecimals(source.value, props.locale) : source.value
  return parseMath(prettyMinus(localizePercent(text, props.locale ?? (uiLocale.value as Locale))))
})
const groups = computed<MathGroup[]>(() => (props.display ? [] : groupUnits(tokens.value)))
const layout = computed(() => (props.display ? layoutExpression(source.value) : null))
/** Prose units wider than this (character cells) get their own horizontal scroll box. */
const LONG_UNIT = 18

// ---- an expression never needs sideways scrolling to be read (cycle 31) ----
// After rendering and on every resize the box is measured: too wide → the font steps down to a
// floor (70%), and only if it still does not fit the line breaks at top-level operators. The
// scroll box remains only as a last resort.
const FIT_FLOOR = 0.7
const boxEl = ref<HTMLElement | null>(null)
const fit = ref(1)
const wrapped = ref(false)
let fitting = false
let lastWidth = -1
let ro: ResizeObserver | undefined
const overflows = (el: HTMLElement) => el.scrollWidth > el.clientWidth + 1
/** Brace lists split into this many pieces when nothing else makes a long set definition fit (cycle 32). */
const chunks = ref(1)
const CHUNK_MAX = 6
/**
 * With `chunks` = k the widest line is cut into k pieces and every other long list into as many
 * pieces as keep it no wider than that (`ceil(width / (widest / k))`), so one short line never
 * leaves the whole expression small.
 */
const splitter = (texts: string[]) => {
  const widest = Math.max(0, ...texts.map(textWidth))
  return (t: string) => {
    if (chunks.value < 2 || braceElements(t) < 4) return [t]
    const n = Math.ceil(textWidth(t) / (widest / chunks.value) - 0.05)
    return n < 2 ? [t] : splitBraceList(t, n)
  }
}
const hasLongList = computed(() => {
  const l = layout.value
  return !!l && !l.counting && l.lines.some((ln) => braceElements(ln.rhs ?? ln.text) >= 4)
})
const shownLines = computed(() => {
  const l = layout.value
  if (!l) return []
  if (l.stacked || l.counting) return l.lines
  const base = wrapped.value ? l.lines.flatMap((ln) => splitAtOperators(ln.text).map((text) => ({ text }))) : l.lines
  if (chunks.value < 2) return base
  const split = splitter(base.map((ln) => ln.text))
  return base.flatMap((ln) => split(ln.text).map((text) => ({ text })))
})
/** A stacked expression's lines with their long right sides (or whole lines) in pieces. */
const stackLines = computed(() => {
  const l = layout.value
  if (!l?.stacked) return []
  const split = splitter(l.lines.map((ln) => ln.rhs ?? ln.text))
  return l.lines.map((ln) => ({ ...ln, parts: split(ln.lhs !== undefined ? (ln.rhs ?? '') : ln.text) }))
})
/** The layout's width class, from what is shown once a list has been split (the font grows back). */
const shownWidth = computed(() => {
  const l = layout.value
  if (!l || chunks.value < 2) return l?.width ?? 0
  if (!l.stacked) return Math.max(...shownLines.value.map((ln) => textWidth(ln.text)))
  const sl = stackLines.value
  const w = (xs: string[]) => Math.max(0, ...xs.map(textWidth))
  const lw = w(sl.filter((ln) => ln.lhs !== undefined).map((ln) => ln.lhs!))
  const rw = w(sl.filter((ln) => ln.lhs !== undefined).flatMap((ln) => ln.parts))
  const full = w(sl.filter((ln) => ln.lhs === undefined).flatMap((ln) => ln.parts))
  return Math.max(lw + rw + 2, full)
})
/** Below this share of the box's own font size a long set definition is better split than shrunk (cycle 32). */
const READABLE = 0.62
async function refit() {
  const box = boxEl.value
  const l = layout.value
  if (!box || !l || l.counting || fitting) return
  fitting = true
  const shrink = () => Math.max(FIT_FLOOR, Math.min(1, (box.clientWidth / box.scrollWidth) * 0.97))
  const small = () => {
    const ex = box.firstElementChild as HTMLElement | null
    return !!ex && parseFloat(getComputedStyle(ex).fontSize) < parseFloat(getComputedStyle(box).fontSize) * READABLE
  }
  // fits, and is not so small that a long set definition should be split instead
  const good = () => !overflows(box) && !(hasLongList.value && small())
  try {
    fit.value = 1
    wrapped.value = false
    chunks.value = 1
    await nextTick()
    if (good()) return
    if (overflows(box)) {
      fit.value = shrink()
      await nextTick()
      if (good()) return
    }
    if (!l.stacked && overflows(box)) {
      wrapped.value = true
      await nextTick()
      if (!overflows(box)) return
      fit.value = Math.min(fit.value, shrink())
      await nextTick()
      if (!overflows(box)) return
    }
    // last: a long set definition breaks after its commas (`{1, 2, 3,` / `4, 5, 6}`), in as many pieces as it takes
    if (!hasLongList.value) return
    for (let k = 2; k <= CHUNK_MAX; k++) {
      chunks.value = k
      fit.value = 1
      await nextTick()
      if (good()) return
      if (overflows(box)) {
        fit.value = shrink()
        await nextTick()
        if (good()) return
      }
    }
  } finally {
    fitting = false
    lastWidth = box.clientWidth
  }
}
onMounted(() => {
  if (!props.display) return
  void refit()
  if (typeof ResizeObserver !== 'undefined' && boxEl.value) {
    ro = new ResizeObserver(() => {
      if (boxEl.value && boxEl.value.clientWidth !== lastWidth && !fitting) void refit()
    })
    ro.observe(boxEl.value)
  }
})
watch([source, () => props.locale, uiLocale], () => nextTick(refit))
onBeforeUnmount(() => ro?.disconnect())

const unitClass = (g: MathGroup) => {
  // a short equation stays one unbreakable run; one wider than a line (`A ∪ B = {1, 3, 4, 5, 7, 9, 10}`) may
  // break at its spaces (after the commas of a set, before `=`) instead of scrolling or being cut (cycle 32)
  if (g.width > LONG_UNIT || (props.wrap && g.tokens.some((tk) => tk.type === 'text' && tk.text.includes('{')))) return 'm-unit-wrap'
  return 'm-unit'
}
</script>

<template>
  <span v-if="layout" ref="boxEl" v-scroll-focus="scrollLabel" class="m-expr-box"
    ><span v-if="layout.counting" class="m-count" data-testid="m-count"
      ><span v-for="(row, ri) in layout.counting" :key="ri" class="m-count-row"
        ><span v-for="(grp, gi) in row" :key="gi" class="m-count-group">{{ grp }}</span></span
      ></span
    ><span v-else class="m-expr" :class="[layout.stacked ? 'm-stack' : 'm-flow', widthClass(shownWidth)]"
      :style="fit < 1 ? { '--m-fit': String(fit) } : undefined"
      ><template v-if="layout.stacked"
        ><span v-for="(ln, li) in stackLines" :key="li" class="m-line"
          ><template v-if="ln.lhs !== undefined"
            ><span class="m-lhs m-unit"><MathText :text="ln.lhs" :locale="locale" /></span
            ><span class="m-eq">=</span
            ><span class="m-rhs m-unit" :class="{ 'm-pieces': ln.parts.length > 1 }"
              ><template v-for="(part, pi) in ln.parts" :key="pi"
                ><span v-if="ln.parts.length > 1" class="m-piece"><MathText :text="part" :locale="locale" /></span
                ><MathText v-else :text="part" :locale="locale" /></template></span></template
          ><span v-else class="m-full m-unit" :class="{ 'm-pieces': ln.parts.length > 1 }"
            ><template v-for="(part, pi) in ln.parts" :key="pi"
              ><span v-if="ln.parts.length > 1" class="m-piece"><MathText :text="part" :locale="locale" /></span
              ><MathText v-else :text="part" :locale="locale" /></template></span
          ><span v-if="li < stackLines.length - 1" class="sr-only">, </span></span
      ></template
      ><template v-else
        ><span v-for="(ln, li) in shownLines" :key="li" class="m-line m-unit"><MathText :text="ln.text" :locale="locale" /></span
      ></template></span
  ></span>
  <span v-else class="m-text"
    ><template v-for="(g, gi) in groups" :key="gi"
      ><span v-if="g.unit" v-scroll-focus="scrollLabel" :class="unitClass(g)"><MathTokens :tokens="g.tokens" /></span
      ><MathTokens v-else :tokens="g.tokens" /></template
  ></span>
</template>

<style>
/* ---- unbreakable equations (cycle 17) ---- */
.m-unit {
  white-space: nowrap;
}
/* a long equation inside a sentence: still one line, scrolling sideways inside its own box */
.m-unit-long {
  display: inline-block;
  max-width: 100%;
  overflow-x: auto;
  overflow-y: hidden;
  vertical-align: bottom;
  padding: 0.12em 0;
}
/* inside a displayed expression the expression box itself scrolls: no second scroll box */
.m-expr .m-unit-long {
  display: inline;
  max-width: none;
  overflow: visible;
  padding: 0;
}
/* a displayed expression: fills its box, shrinks a little to fit, then scrolls inside the box */
.m-expr-box {
  display: block;
  max-width: 100%;
  container-type: inline-size;
  overflow-x: auto;
  overflow-y: hidden;
  padding: 0.1em 0;
  /* scroll cue (cycle 30): a soft edge on the side that still has hidden maths; it vanishes when nothing is hidden */
  background:
    linear-gradient(to right, var(--c-card, #fff) 30%, transparent) left center / 2.4em 100% no-repeat local,
    linear-gradient(to left, var(--c-card, #fff) 30%, transparent) right center / 2.4em 100% no-repeat local,
    linear-gradient(to right, color-mix(in srgb, var(--c-primary) 45%, transparent), transparent) left center / 0.9em 100% no-repeat scroll,
    linear-gradient(to left, color-mix(in srgb, var(--c-primary) 45%, transparent), transparent) right center / 0.9em 100% no-repeat scroll;
}
.m-expr {
  --m-w: 10;
  max-width: none;
  vertical-align: middle;
  /* 0.64em ≈ one character cell of the bold rounded number font; never below half size (then it scrolls) */
  font-size: calc(max(0.5em, min(1em, calc(100cqi / (var(--m-w) * 0.64)))) * var(--m-fit, 1));
}
.m-flow {
  display: inline-flex;
  flex-wrap: wrap;
  justify-content: center;
  align-items: baseline;
  column-gap: 0.4em;
  row-gap: 0.15em;
}
/* counting objects: tidy groups of 5 (two per row) that wrap instead of scrolling */
.m-count {
  display: flex;
  flex-direction: column;
  align-items: center;
  row-gap: 0.15em;
  font-size: min(1em, calc(100cqi / 11));
  line-height: 1.2;
}
.m-count-row {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  column-gap: 0.6em;
}
.m-count-group {
  white-space: nowrap;
}
/* two or more equations: one per line, aligned on "=" */
.m-stack {
  display: inline-grid;
  grid-template-columns: auto auto auto;
  column-gap: 0.3em;
  row-gap: 0.1em;
  align-items: baseline;
}
.m-line {
  white-space: nowrap;
}
.m-stack .m-line {
  display: contents;
}
.m-lhs {
  justify-self: end;
}
.m-rhs {
  justify-self: start;
}
.m-full {
  grid-column: 1 / -1;
  justify-self: center;
}
/* a set definition in pieces (cycle 32): one piece per line, the later ones under the first element */
.m-pieces {
  display: inline-flex;
  flex-direction: column;
}
.m-pieces .m-piece {
  white-space: nowrap;
}
.m-pieces .m-piece + .m-piece {
  padding-left: 0.55em;
}
/* a long equation in prose, or a set in a match item: breaks at its spaces (a number is never cut) */
.m-unit-wrap {
  white-space: normal;
  overflow-wrap: normal;
}
/* inside a displayed expression the fit rule (shrink, split) decides: no breaks of its own */
.m-expr .m-unit-wrap {
  white-space: nowrap;
}
.m-w-6 { --m-w: 6; }
.m-w-8 { --m-w: 8; }
.m-w-10 { --m-w: 10; }
.m-w-12 { --m-w: 12; }
.m-w-14 { --m-w: 14; }
.m-w-16 { --m-w: 16; }
.m-w-18 { --m-w: 18; }
.m-w-20 { --m-w: 20; }
.m-w-22 { --m-w: 22; }
.m-w-24 { --m-w: 24; }
.m-w-26 { --m-w: 26; }
.m-w-28 { --m-w: 28; }
.m-w-30 { --m-w: 30; }
.m-w-32 { --m-w: 32; }
.m-w-34 { --m-w: 34; }
.m-w-36 { --m-w: 36; }
.m-w-38 { --m-w: 38; }
.m-w-40 { --m-w: 40; }
.m-w-42 { --m-w: 42; }
.m-w-44 { --m-w: 44; }
.m-w-46 { --m-w: 46; }
.m-w-48 { --m-w: 48; }

.m-lim {
  display: inline-flex;
  flex-direction: column;
  align-items: center;
  vertical-align: middle;
  line-height: 1;
  margin-right: 0.15em;
  white-space: nowrap;
}
.m-lim-sub {
  font-size: 0.6em;
  margin-top: 0.1em;
}
.m-int {
  display: inline-flex;
  align-items: center;
  vertical-align: middle;
  white-space: nowrap;
  margin-right: 0.1em;
}
.m-int-sign {
  font-size: 1.5em;
  line-height: 1;
  font-style: italic;
  font-weight: 400;
}
.m-int-lims {
  display: inline-flex;
  flex-direction: column;
  justify-content: space-between;
  align-self: stretch;
  font-size: 0.6em;
  line-height: 1;
  margin-left: 0.05em;
  padding: 0.05em 0;
}
/* the sign leans to the right: its top must not touch the upper limit (cycle 48) */
.m-int-hi {
  margin-left: 0.45em;
}
.m-int-lo {
  margin-left: -0.3em;
}
.m-fn,
.m-prime,
.m-mop,
.m-impl {
  white-space: nowrap;
}
/* inverse ⁻¹ / transpose ᵀ / complement ᶜ (cycle 30): the glyph is already raised */
.m-mop-mark {
  margin-left: 0.03em;
}
/* a matrix (cycle 30): a grid of entries between two square brackets drawn with borders */
.m-mat {
  display: inline-flex;
  align-items: stretch;
  vertical-align: middle;
  margin: 0.1em 0.15em;
  white-space: nowrap;
}
.m-mat-br {
  width: 0.28em;
  border: max(2px, 0.07em) solid currentColor;
}
.m-mat-l {
  border-right: none;
}
.m-mat-r {
  border-left: none;
}
.m-mat-grid {
  display: inline-grid;
  grid-template-columns: repeat(2, auto);
  align-items: center;
  column-gap: 0.15em;
  padding: 0.08em 0.05em;
  font-size: 0.86em;
  line-height: 1.2;
}
.m-mat-c1 { grid-template-columns: auto; }
.m-mat-c3 { grid-template-columns: repeat(3, auto); }
.m-mat-c4 { grid-template-columns: repeat(4, auto); }
.m-mat-cell {
  padding: 0.04em 0.28em;
  text-align: center;
  justify-self: center;
}
/* a prime ′ in its own font: system-ui fallbacks may draw it as an acute accent ´ */
.m-prime-glyph {
  font-family: var(--font-prime);
}
/* the prime would touch a slanted f: a little room */
.m-prime-mark {
  margin-left: 0.08em;
}
.m-frac {
  display: inline-flex;
  flex-direction: column;
  align-items: stretch;
  vertical-align: middle;
  text-align: center;
  font-size: 0.78em;
  line-height: 1.05;
  margin: 0 0.12em;
  white-space: nowrap;
}
.m-num {
  padding: 0 0.18em 0.06em;
  border-bottom: max(2px, 0.075em) solid currentColor;
}
.m-den {
  padding: 0.08em 0.18em 0;
}
/* Leibniz notation dy/dx (cycle 29): the d is an operator, upright; the letters keep their style */
.m-d {
  font-style: normal;
}
.m-deriv .m-exp {
  margin-left: 0.02em;
}
/* f′(x): the argument right after the prime (cycle 29) */
.m-prime-arg {
  margin-left: 0.04em;
}
.m-pow {
  white-space: nowrap;
}
.m-exp {
  font-size: 0.6em;
  line-height: 0;
  vertical-align: super;
  margin-left: 0.04em;
}
/* a fractional exponent (cycle 28): a small stacked fraction raised beside the base */
.m-exp-frac {
  display: inline-flex;
  flex-direction: column;
  align-items: stretch;
  text-align: center;
  font-size: 0.56em;
  line-height: 1.05;
  vertical-align: 0.75em;
  margin-left: 0.08em;
}
.m-exp-num {
  padding: 0 0.12em 0.04em;
  border-bottom: max(1.5px, 0.09em) solid currentColor;
}
.m-exp-den {
  padding: 0.04em 0.12em 0;
}
/* logarithm base and series subscripts (cycle 28) */
.m-log,
.m-subs {
  white-space: nowrap;
}
.m-sub {
  font-size: 0.62em;
  line-height: 0;
  vertical-align: -0.3em;
  margin-left: 0.03em;
}
.m-log-name + .m-log-arg {
  margin-left: 0.22em;
}
.m-log .m-sub + .m-log-arg {
  margin-left: 0.14em;
}
/* `ln(2x + 1)`, `log₂(8)`: a bracket right after the name, no gap (cycle 29, docs/API.md) */
.m-log-name + .m-log-arg-br,
.m-log .m-sub + .m-log-arg-br {
  margin-left: 0.04em;
}
.m-root-index {
  align-self: flex-start;
  font-size: 0.55em;
  line-height: 1;
  margin-right: -0.3em;
}
.m-bar {
  white-space: nowrap;
  letter-spacing: 0.04em;
}
.m-sqrt {
  display: inline-flex;
  align-items: stretch;
  white-space: nowrap;
}
.m-rad {
  padding-right: 0.02em;
}
.m-arg {
  border-top: max(2px, 0.07em) solid currentColor;
  padding: 0.04em 0.1em 0;
  margin-top: 0.12em;
}
.m-expr-box:focus-visible,
.m-unit-long:focus-visible {
  outline: 3px solid var(--c-primary);
  outline-offset: 2px;
}
</style>
