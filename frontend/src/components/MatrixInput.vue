<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Locale } from '@/api/types'
import { editAnswer, keyLabel, keypadLayout } from '@/utils/answer'
import { decimalSeparator } from '@/utils/format'
import { isCoarsePointer } from '@/utils/device'
import { firstInvalidCell, firstZeroDenominator, initialCells, matrixAnswer, moveInGrid, sanitizeCell, type MatrixShape } from '@/utils/matrix'

/**
 * The answer of an `input: "matrix"` question (cycle 30, world 16): a grid of small boxes between
 * two square brackets, one per entry. Every box is labelled "row 1, column 2"; the arrow keys move
 * between boxes (left / right once the caret reaches the edge of the entry), Enter checks. Entries
 * may be negative (`-` or `−`) and fractions (`3/4`). Sends the canonical string of docs/API.md
 * (`[[1, -2], [3/4, 0]]`, utils/matrix.ts). On touch screens a small keypad types into the box
 * that has focus (minus and fraction keys included). Used by PracticeView and QuestionCard (exam,
 * daily, duel). Mount it with a `:key` per question so its state starts fresh.
 */
const props = withDefaults(
  defineProps<{
    shape: MatrixShape
    feedback: { correct: boolean } | null
    submitting: boolean
    locale: Locale
    /** id prefix of the boxes (`${idBase}-r1c2`); the prompt is `${idBase}-prompt`. */
    idBase?: string
    /** An earlier answer (a resumed exam) fills the boxes. */
    given?: string | null
  }>(),
  { idBase: 'answer', given: null },
)
const emit = defineEmits<{ submit: [answer: string] }>()
const { t } = useI18n()

const cells = ref<string[][]>(initialCells(props.shape, props.given))
const hint = ref('')
const root = ref<HTMLFormElement | null>(null)
const active = ref<[number, number]>([0, 0])
const coarse = isCoarsePointer()
const keypad = computed(() => keypadLayout({ input: 'fraction', decimal: decimalSeparator(props.locale), negatives: true }))
/** Width of an entry in character cells (at least 3): the boxes grow with what is typed and the font shrinks to keep the grid on screen. */
const cellChars = (v: string) => Math.max(3, v.length)
const colChars = computed(() => {
  let sum = 0
  for (let c = 0; c < props.shape.cols; c++) sum += Math.max(...cells.value.map((row) => cellChars(row[c] ?? '')))
  return sum
})
const locked = computed(() => !!props.feedback || props.submitting)
const boxId = (r: number, c: number) => `${props.idBase}-r${r + 1}c${c + 1}`
const box = (r: number, c: number) => root.value?.querySelector<HTMLInputElement>(`[data-cell="${r}-${c}"]`) ?? null

function focusBox(r: number, c: number, select = true) {
  const el = box(r, c)
  if (!el) return
  el.focus({ preventScroll: true })
  if (select) el.select()
  active.value = [r, c]
}
defineExpose({ focus: () => nextTick(() => focusBox(0, 0, false)) })

function onInput(r: number, c: number, e: Event) {
  const el = e.target as HTMLInputElement
  const v = sanitizeCell(el.value)
  if (v !== el.value) el.value = v
  cells.value[r][c] = v
  hint.value = ''
}

function onKeydown(r: number, c: number, e: KeyboardEvent) {
  if (e.key === 'Enter') {
    e.preventDefault()
    submit()
    return
  }
  const el = e.target as HTMLInputElement
  // left / right move within the entry first, then to the next box
  if (e.key === 'ArrowLeft' && (el.selectionStart ?? 0) > 0) return
  if (e.key === 'ArrowRight' && (el.selectionEnd ?? el.value.length) < el.value.length) return
  if ((e.key === 'Home' || e.key === 'End') && el.value) return
  const to = moveInGrid(e.key, r, c, props.shape.rows, props.shape.cols)
  if (!to) return
  e.preventDefault()
  focusBox(to[0], to[1])
}

/** On-screen keypad: edit the box that had focus last, at its caret. */
function press(k: string) {
  if (locked.value) return
  const [r, c] = active.value
  const el = box(r, c)
  const cur = cells.value[r][c]
  const { value, caret } = editAnswer(cur, el?.selectionStart ?? null, el?.selectionEnd ?? null, k)
  const v = sanitizeCell(value)
  cells.value[r][c] = v
  hint.value = ''
  if (el) {
    el.value = v
    if (document.activeElement !== el) el.focus({ preventScroll: true })
    try {
      el.setSelectionRange(Math.min(caret, v.length), Math.min(caret, v.length))
    } catch {
      /* selection APIs may be refused */
    }
  }
}

function submit() {
  if (locked.value) return
  const bad = firstInvalidCell(cells.value)
  if (bad) {
    hint.value = t(cells.value[bad[0]][bad[1]].trim() ? 'matrixInput.notNumber' : 'matrixInput.incomplete', { r: bad[0] + 1, c: bad[1] + 1 })
    focusBox(bad[0], bad[1])
    return
  }
  const zero = firstZeroDenominator(cells.value)
  if (zero) {
    hint.value = t('matrixInput.zeroDenominator', { r: zero[0] + 1, c: zero[1] + 1 })
    focusBox(zero[0], zero[1])
    return
  }
  emit('submit', matrixAnswer(cells.value))
}
</script>

<template>
  <form ref="root" class="mx-form" novalidate data-testid="matrix-input" @submit.prevent="submit">
    <div
      class="mx"
      data-testid="matrix-box"
      role="group"
      :aria-label="t('matrixInput.group', { r: shape.rows, c: shape.cols })"
      :aria-describedby="`${idBase}-prompt ${idBase}-mx-hint`"
    >
      <span class="mx-br mx-br-l" aria-hidden="true"></span>
      <div class="mx-grid" :class="`mx-c${shape.cols}`" :style="{ '--cols': shape.cols, '--rc': colChars }">
        <template v-for="(row, r) in cells" :key="r">
          <input
            v-for="(v, c) in row"
            :id="boxId(r, c)"
            :key="`${r}-${c}`"
            :value="v"
            :style="{ '--n': cellChars(v) }"
            class="mx-cell"
            :class="{ ok: feedback?.correct, bad: feedback && !feedback.correct }"
            type="text"
            :inputmode="coarse ? 'none' : 'text'"
            autocomplete="off"
            autocorrect="off"
            autocapitalize="off"
            spellcheck="false"
            enterkeyhint="done"
            maxlength="8"
            placeholder="?"
            :aria-label="t('matrixInput.cell', { r: r + 1, c: c + 1 })"
            :readonly="locked"
            :data-cell="`${r}-${c}`"
            @input="onInput(r, c, $event)"
            @keydown="onKeydown(r, c, $event)"
            @focus="active = [r, c]"
          />
        </template>
      </div>
      <span class="mx-br mx-br-r" aria-hidden="true"></span>
    </div>
    <button v-if="!feedback" type="submit" class="btn btn-lg btn-green check" :disabled="submitting">
      {{ t('practice.check') }}
    </button>
    <p :id="`${idBase}-mx-hint`" class="hint" :class="{ warn: hint }" aria-live="polite">{{ hint || t('matrixInput.hint') }}</p>
    <div v-if="coarse && !feedback" class="keypad" role="group" :aria-label="t('practice.keypad')">
      <button v-for="k in keypad.keys" :key="k" type="button" class="key" :data-key="k" @pointerdown.prevent @click="press(k)">
        {{ keyLabel(k) }}
      </button>
      <button type="button" class="key key-back" :class="`span-${keypad.backSpan}`" :aria-label="t('practice.backspace')" @pointerdown.prevent @click="press('back')">
        ⌫
      </button>
    </div>
  </form>
</template>

<style scoped>
.mx-form {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.75rem;
}
.mx {
  /* the box is as wide as its column: the grid measures it (cqi) to size the entries */
  display: flex;
  justify-content: center;
  align-items: stretch;
  width: 100%;
  max-width: 100%;
  container-type: inline-size;
}
.mx-br {
  flex: none;
  width: 0.7rem;
  border: 3px solid var(--c-ink);
}
.mx-br-l {
  border-right: none;
  border-radius: 4px 0 0 4px;
}
.mx-br-r {
  border-left: none;
  border-radius: 0 4px 4px 0;
}
.mx-grid {
  --mx-gap: 0.5rem;
  /* room for the characters of one row: the box minus brackets, padding, gaps and each entry's padding and border */
  --mx-room: calc(100cqi - 1.4rem - 6px - 0.8rem - (var(--cols, 2) - 1) * var(--mx-gap) - var(--cols, 2) * (1.2rem + 6px));
  display: grid;
  grid-template-columns: repeat(var(--cols, 2), auto);
  gap: var(--mx-gap);
  padding: 0.5rem 0.4rem;
  min-width: 0;
}
.mx-cell {
  /* grows with what is typed (a negative fraction like -31/52 stays whole); the font shrinks when the row would not fit */
  width: calc(var(--n, 3) * 0.68em + 1.2rem);
  min-height: 48px;
  padding: 0.35rem 0.1rem;
  font: 900 min(1.35rem, calc(var(--mx-room) / (var(--rc, 6) * 0.68))) var(--font-num);
  text-align: center;
  color: var(--c-ink);
  background: var(--c-card);
  border: 3px solid var(--c-line-strong);
  border-radius: 12px;
  box-sizing: border-box;
}
.mx-cell::placeholder {
  color: var(--c-ink-soft);
  opacity: 0.6;
}
.mx-cell:focus-visible {
  outline: none;
  border-color: var(--c-primary);
  box-shadow: var(--focus);
}
.mx-cell.ok {
  border-color: var(--c-green-strong);
}
.mx-cell.bad {
  border-color: var(--c-red-strong);
}
.hint {
  margin: 0;
  font-size: 0.9rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.hint.warn {
  color: var(--c-red-strong);
}
.keypad {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 0.5rem;
  width: 100%;
  max-width: 320px;
}
.key {
  min-height: 48px;
  font: 900 1.3rem var(--font-num);
  border-radius: 14px;
  border: 2px solid var(--c-line-strong);
  background: var(--c-card);
  color: var(--c-ink);
  cursor: pointer;
}
.key.span-2 {
  grid-column: span 2;
}
.key.span-3 {
  grid-column: span 3;
}
</style>
