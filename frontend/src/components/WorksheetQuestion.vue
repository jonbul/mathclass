<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { L10n, Locale, WorksheetQuestion } from '@/api/types'
import { pickL10n } from '@/utils/l10n'
import { answerSpace, expressionOnFigure, paperForm, paperTicks, range } from '@/utils/worksheet'
import { emojiKey } from '@/utils/emojiNames'
import FigureView from '@/components/FigureView.vue'
import MathText from '@/components/MathText.vue'
import NumberLineTrack from '@/components/NumberLineTrack.vue'

/**
 * One question of a printable worksheet (cycle 38), drawn for paper: the prompt, the figure in
 * black and white, the expression, then the paper form — lettered choices to circle, match items
 * numbered with a box for the partner's letter, lettered items to order, a number line to mark,
 * an empty matrix grid, or an answer line. Nothing here is interactive. Every text is in the
 * sheet's language (`locale`), which may differ from the app's.
 */
const props = defineProps<{ question: WorksheetQuestion; locale: Locale }>()
const { t } = useI18n()
const tl = (k: string, p: Record<string, unknown> = {}) => t(k, p, { locale: props.locale })
const l = (v: Parameters<typeof pickL10n>[0]) => pickL10n(v, props.locale)

const q = computed(() => props.question)
const form = computed(() => paperForm(q.value))
const space = computed(() => answerSpace(q.value))
const ticks = computed(() => (form.value === 'number_line' ? paperTicks(q.value) : []))
const desc = computed(() => q.value.order?.direction === 'desc')
const id = computed(() => `ws-q${q.value.number}`)
/** Charts and coordinate grids get more room on paper (readable axis numbers, cycle 38 QA). */
const figType = computed(() => String((q.value.figure as { type?: unknown } | null)?.type ?? ''))
const isChart = computed(() => ['graph', 'bar_chart', 'table', 'pie_chart', 'ruffini', 'graphs'].includes(figType.value))
/** The expression line, unless it only repeats the figure (a lone "?", the triangle's known angles). */
const showExpr = computed(() => !!q.value.expression && !expressionOnFigure(q.value))
/**
 * Colour-coded emoji (🔴 🟦 💚, 🐱 🐶 …) lose their colour on a black-and-white printer: a small
 * key names every emoji the question's texts use (the figure's own names first).
 */
const emojiLegend = computed(() => {
  const x = q.value
  const f = (x.figure ?? {}) as { categories?: unknown; category_names?: unknown; sectors?: unknown }
  const names: Record<string, Partial<L10n>> = {}
  if (Array.isArray(f.categories) && Array.isArray(f.category_names))
    f.categories.forEach((c, i) => {
      const n = (f.category_names as unknown[])[i]
      if (typeof c === 'string' && n && typeof n === 'object') names[c] = n as Partial<L10n>
    })
  if (Array.isArray(f.sectors))
    for (const s of f.sectors as { label?: unknown; name?: unknown }[])
      if (typeof s?.label === 'string' && s.name && typeof s.name === 'object') names[s.label] = s.name as Partial<L10n>
  const texts = [
    x.expression,
    l(x.prompt),
    ...(x.choices ?? []).map((c) => c.text),
    ...(x.match?.left ?? []),
    ...(x.match?.right ?? []).map((r) => r.text),
    ...(x.order?.items ?? []).map((r) => r.text),
  ]
  return emojiKey(texts, props.locale, names)
})
</script>

<template>
  <li class="ws-q" :class="[`ws-f-${form}`, { 'ws-has-fig': !!q.figure, 'ws-chart': isChart, 'ws-graph': figType === 'graph' }]" :value="q.number" :data-format="form" data-testid="ws-question">
    <div class="ws-q-body">
      <p :id="`${id}-p`" class="ws-prompt"><MathText :text="l(q.prompt)" :locale="locale" /></p>
      <p v-if="q.instruction" class="ws-instr">{{ l(q.instruction) }}</p>
      <FigureView v-if="q.figure && figType !== 'graphs'" :figure="q.figure" :locale="locale" paper />
      <p v-if="showExpr" class="ws-expr"><MathText :text="q.expression" :locale="locale" display wrap /></p>
      <!-- graphs to choose from (cycle 48) go after the function -->
      <FigureView v-if="figType === 'graphs'" :figure="q.figure" :locale="locale" paper />
      <p v-if="emojiLegend.length" class="ws-legend" data-testid="ws-legend">
        <span v-for="e in emojiLegend" :key="e.emoji" class="ws-legend-item"><span class="ws-legend-emoji">{{ e.emoji }}</span> {{ e.name }}</span>
      </p>

      <ul v-if="form === 'choice'" class="ws-choices" data-testid="ws-choices">
        <li v-for="c in q.choices!" :key="c.letter" class="ws-choice">
          <span class="ws-letter">{{ c.letter }}</span>
          <span v-if="c.label" class="ws-choice-word">{{ l(c.label) }}</span>
          <MathText v-else :text="c.text" :locale="locale" wrap />
        </li>
      </ul>

      <div v-else-if="form === 'match'" class="ws-match">
        <ol class="ws-match-left">
          <li v-for="(item, i) in q.match!.left" :key="i">
            <span class="ws-num">{{ i + 1 }}</span>
            <span class="ws-item"><MathText :text="item" :locale="locale" wrap /></span>
            <span class="ws-box" aria-hidden="true" />
          </li>
        </ol>
        <ul class="ws-match-right">
          <li v-for="r in q.match!.right" :key="r.letter">
            <span class="ws-letter">{{ r.letter }}</span>
            <span class="ws-item"><MathText :text="r.text" :locale="locale" wrap /></span>
          </li>
        </ul>
      </div>

      <template v-else-if="form === 'order'">
        <ul class="ws-order-items">
          <li v-for="it in q.order!.items" :key="it.letter">
            <span class="ws-letter">{{ it.letter }}</span>
            <span class="ws-item"><MathText :text="it.text" :locale="locale" wrap /></span>
          </li>
        </ul>
        <p class="ws-order-slots" aria-hidden="true">
          <template v-for="i in range(q.order!.items.length)" :key="i">
            <span class="ws-box" /><span v-if="i < q.order!.items.length - 1" class="ws-rel">{{ desc ? '>' : '<' }}</span>
          </template>
        </p>
      </template>

      <div v-else-if="form === 'number_line'" class="ws-nl">
        <p class="sr-only">{{ tl('interactive.numberLineLabel', { min: q.number_line!.min, max: q.number_line!.max }) }}</p>
        <NumberLineTrack :ticks="ticks" :locale="locale" />
      </div>

      <div v-else-if="form === 'matrix'" class="ws-matrix-wrap">
        <p class="sr-only">{{ tl('matrixInput.group', { r: q.matrix!.rows, c: q.matrix!.cols }) }}</p>
        <div class="ws-matrix" aria-hidden="true" :style="{ '--cols': q.matrix!.cols }">
          <template v-for="r in range(q.matrix!.rows)" :key="r">
            <span v-for="c in range(q.matrix!.cols)" :key="`${r}-${c}`" class="ws-cell" />
          </template>
        </div>
      </div>

      <p v-else class="ws-answer" :data-space="space">
        <span class="ws-answer-label">{{ tl('worksheet.answer') }}:</span>
        <span v-if="space === 'time'" class="ws-slots" aria-hidden="true"><span class="ws-blank short" /> : <span class="ws-blank short" /></span>
        <span v-else-if="space === 'point'" class="ws-slots" aria-hidden="true">( <span class="ws-blank short" /> , <span class="ws-blank short" /> )</span>
        <span v-else class="ws-blank" aria-hidden="true" />
      </p>
    </div>
  </li>
</template>

<style scoped>
.ws-q {
  break-inside: avoid;
  page-break-inside: avoid;
  padding: 0.35rem 0 0.9rem;
  border-bottom: 1px solid #bbb;
  min-width: 0;
}
.ws-q::marker {
  font-weight: 900;
}
.ws-prompt {
  margin: 0 0 0.15rem;
  font-weight: 700;
  overflow-wrap: anywhere;
}
.ws-instr {
  margin: 0 0 0.25rem;
  font-size: 0.88em;
  font-style: italic;
}
.ws-expr {
  margin: 0.2rem 0 0.4rem;
  font-family: var(--font-num);
  font-size: 1.35em;
  font-weight: 800;
  text-align: center;
  min-width: 0;
}
.ws-legend {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.2rem 1rem;
  margin: 0 0 0.35rem;
  font-size: 0.9em;
  font-weight: 700;
}
.ws-legend-item {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding: 0 0.4rem;
  border: 1px solid #000;
  border-radius: 999px;
}
.ws-q :deep(.fig) {
  margin: 0.25rem auto;
}
.ws-q :deep(.fig-svg) {
  max-height: 200px;
  width: auto;
}
.ws-chart :deep(.fig-svg) {
  max-height: 260px;
}
/* a question with a figure (wide paper and print): the text and answer space on the left, the
   drawing on the right, so a sheet of figures takes about half the pages */
@media (min-width: 640px), print {
  .ws-has-fig > .ws-q-body {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    column-gap: 1rem;
    row-gap: 0;
    align-content: start;
  }
  .ws-q-body > * {
    grid-column: 1;
  }
  .ws-has-fig > .ws-q-body > :deep(.fig) {
    grid-column: 2;
    grid-row: 1 / span 12;
    align-self: start;
    margin: 0;
    max-width: 46vw;
  }
  .ws-has-fig.ws-chart > .ws-q-body {
    grid-template-columns: minmax(0, 0.8fr) auto;
  }
  .ws-has-fig.ws-chart > .ws-q-body > :deep(.fig) {
    max-width: 58vw;
  }
  .ws-has-fig .ws-expr {
    text-align: left;
  }
  .ws-has-fig .ws-legend {
    justify-content: flex-start;
  }
}
.ws-letter,
.ws-num {
  display: inline-grid;
  place-items: center;
  flex: none;
  width: 1.6em;
  height: 1.6em;
  border: 1.5px solid #000;
  border-radius: 50%;
  font-weight: 900;
  font-size: 0.9em;
}
.ws-num {
  border-radius: 4px;
}
.ws-choices,
.ws-match-left,
.ws-match-right,
.ws-order-items {
  list-style: none;
  margin: 0.25rem 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem 1.4rem;
}
.ws-choice,
.ws-match li,
.ws-order-items li {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  min-width: 0;
  font-family: var(--font-num);
  font-weight: 700;
}
.ws-choice-word {
  font-family: var(--font);
}
.ws-item {
  min-width: 0;
  overflow-wrap: anywhere;
}
.ws-match {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  gap: 0.5rem 1.5rem;
}
.ws-match-left,
.ws-match-right {
  flex-direction: column;
  align-items: flex-start;
}
.ws-box {
  display: inline-block;
  flex: none;
  width: 2em;
  height: 1.6em;
  border: 1.5px solid #000;
  border-radius: 4px;
}
.ws-order-slots {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.35rem;
  margin: 0.35rem 0 0;
}
.ws-rel {
  font-weight: 900;
}
.ws-nl {
  padding: 0.25rem 1rem 0.5rem;
}
.ws-nl :deep(.nl-line),
.ws-nl :deep(.nl-tick) {
  background: #000;
}
.ws-nl :deep(.nl-label) {
  color: #000;
}
.ws-matrix {
  display: grid;
  grid-template-columns: repeat(var(--cols), 2.6em);
  gap: 0.35rem;
  justify-content: center;
  width: max-content;
  max-width: 100%;
  margin: 0.4rem auto;
  padding: 0.35rem 0.6rem;
  border-left: 2px solid #000;
  border-right: 2px solid #000;
  border-radius: 6px;
}
.ws-cell {
  height: 2.2em;
  border: 1.5px solid #000;
  border-radius: 3px;
}
.ws-answer {
  display: flex;
  align-items: flex-end;
  gap: 0.5rem;
  margin: 0.6rem 0 0;
  font-weight: 700;
}
.ws-slots {
  display: inline-flex;
  align-items: flex-end;
  gap: 0.3rem;
  font-weight: 900;
}
.ws-blank {
  display: inline-block;
  flex: 1;
  max-width: 14em;
  min-width: 4em;
  height: 1.3em;
  border-bottom: 1.5px solid #000;
}
.ws-blank.short {
  flex: none;
  min-width: 2.5em;
  width: 2.5em;
}
@media (max-width: 420px) {
  .ws-match {
    grid-template-columns: minmax(0, 1fr);
  }
  .ws-matrix {
    grid-template-columns: repeat(var(--cols), 2.1em);
  }
}
</style>
