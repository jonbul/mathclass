<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { AnswerResult, Question } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import {
  TYPED_KEY,
  editAnswer,
  hintExample,
  inputHintKey,
  inputMode,
  isSubmittable,
  keyLabel,
  keypadLayout,
  sanitizeWithCaret,
} from '@/utils/answer'
import { decimalSeparator } from '@/utils/format'
import { isCoarsePointer } from '@/utils/device'
import MathText from '@/components/MathText.vue'
import { choiceLabel } from '@/utils/choiceLabels'
import { choicesLayout, layoutExpression, textWidth } from '@/utils/math'
import FigureView from '@/components/FigureView.vue'
import InteractiveInput from '@/components/InteractiveInput.vue'
import MatrixInput from '@/components/MatrixInput.vue'
import { matrixShape } from '@/utils/matrix'
import { interactiveKind } from '@/utils/interactive'

/**
 * One question of every screen that asks questions (practice, mistakes, exam, daily, duel, offline):
 * prompt, figure, expression, choices or the answer box with the on-screen keypad, and the physical
 * keyboard. No lesson, hint, "Why?" or XP here: the parent shows the feedback and moves on.
 * Mount it with a `:key` per question so its state starts fresh.
 */
const props = defineProps<{
  question: Question
  feedback: AnswerResult | null
  submitting: boolean
  /** Minus key / hint for negative answers. */
  negatives: boolean
  /** The question's skill key (cycle 26: euro amounts get their own hint). */
  skillKey?: string
  /** Keyboard shortcuts are live (off while a dialog is open or the screen is finishing). */
  active: boolean
  /** id of the answer input (the label points at it). */
  inputId?: string
  /** The answer already given (resumed interactive questions show their arrangement). */
  given?: string | null
  /** Cycle 41 (offline): the answer is saved but not judged — locked like after feedback, no colours. */
  saved?: boolean
  /**
   * Practice: a wrong answer shows the right one (the exam-style screens never do), the choices
   * react to a press, and focus scrolls the question into view (the others start each question at
   * the top of the page).
   */
  practice?: boolean
}>()
const emit = defineEmits<{
  submit: [answer: string]
  next: []
  /** Check with nothing in the box. */
  empty: []
}>()

const { t } = useI18n()
const { l, locale } = useL10n()
/** Choice labels (cycle 24): the word to show for a raw choice ("likely" → "Probable"), or null. */
const labelOf = (c: string) => choiceLabel(props.question, c, locale.value, (k) => t(k))

const coarse = isCoarsePointer()
const showKeypad = ref(coarse)
const input = ref('')
const inputHint = ref('')
const chosen = ref<string | null>(null)
const inputEl = ref<HTMLInputElement | null>(null)
const questionEl = ref<HTMLElement | null>(null)

const id = computed(() => props.inputId ?? 'q-answer')
const decimalKey = computed(() => decimalSeparator(locale.value))
const choices = computed(() => props.question.choices ?? [])
/** Long choices (an equation) get wider cells, the longest ones a row each: text is never clipped. */
const choicesClass = computed(() => [
  `choices-${choicesLayout(choices.value.filter((c) => !labelOf(c)))}`,
  // an equation or a polynomial (cycle 46) is too small to read in half of a 320px screen
  // statements about a graph (cycle 48) are whole sentences: a row each
  // (so are the reasons of a half-plane question, cycle 49)
  { 'choices-long': choices.value.some((c) => /[=<>]/.test(labelOf(c) ?? '') || (labelOf(c) ?? '').length > 36) },
  { 'choices-row': choices.value.some((c) => !labelOf(c) && textWidth(c) > (c.includes(' = ') ? 8 : 11)) },
])
const isChoice = computed(() => props.question.kind === 'choice' && choices.value.length > 0)
/** match / order / number_line (cycle 21). */
const iKind = computed(() => interactiveKind(props.question))
/** An everyday word problem (cycle 45): the prompt is the whole question, there is no expression. */
const isStory = computed(() => !props.question.expression && !iKind.value && !props.question.figure)
/** Several graphs to choose from (cycle 48). */
const isGraphs = computed(() => (props.question.figure as { type?: string } | null)?.type === 'graphs')
/** A system of three or more lines, Ruffini's table (cycle 46) or several graphs: tall, its first line must show too. */
const isTall = computed(() => isGraphs.value || (props.question.figure as { type?: string } | null)?.type === 'ruffini' || layoutExpression(props.question.expression ?? '').lines.length > 3)
/** `input: "matrix"` (cycle 30): the grid of boxes instead of the answer box. */
const mShape = computed(() => (isChoice.value || iKind.value ? null : matrixShape(props.question)))
const matrixEl = ref<{ focus: () => void } | null>(null)
const inputType = computed(() => props.question.input ?? null)
const keypadInfo = computed(() => keypadLayout({ input: inputType.value, decimal: decimalKey.value, negatives: props.negatives }))
const hintText = computed(() => {
  const example = hintExample(inputType.value, decimalKey.value, props.skillKey)
  return t(inputHintKey(inputType.value, props.negatives, props.skillKey), { decimal: example, example })
})
const answerInputMode = computed(() => (showKeypad.value ? 'none' : inputMode(inputType.value, props.negatives)))

// A refused answer (network, server error) frees the choice again.
watch(
  () => [props.submitting, props.feedback] as const,
  ([s, f]) => {
    if (!s && !f) chosen.value = null
  },
)

function submit(answer: string) {
  if (props.feedback || props.submitting) return
  const value = answer.trim()
  if (!isChoice.value && !iKind.value && !mShape.value && !isSubmittable(value)) {
    inputHint.value = t('practice.empty')
    emit('empty')
    inputEl.value?.focus({ preventScroll: !props.practice })
    return
  }
  chosen.value = isChoice.value ? answer : null
  emit('submit', value)
}

/** Focus the question (choices) or the answer box; only practice may scroll the page to the question. */
function focus() {
  nextTick(() => {
    if (isChoice.value || iKind.value) questionEl.value?.focus({ preventScroll: !props.practice })
    else if (mShape.value) matrixEl.value?.focus()
    else inputEl.value?.focus({ preventScroll: true })
    if (isStory.value || isTall.value) showStory()
  })
}
/**
 * After "Next" a small screen stays scrolled down at the button, past the start of a long story or system: bring
 * its first line back below the (sticky) header. Does nothing when it already shows. Measured from the
 * layout (offsetTop), not from the box on screen: the card is still bouncing in.
 */
function showStory() {
  const el = questionEl.value
  if (!el?.offsetHeight) return
  let y = -window.scrollY
  for (let e: HTMLElement | null = el; e; e = e.offsetParent as HTMLElement | null) y += e.offsetTop
  const header = Math.max(0, document.querySelector('.header')?.getBoundingClientRect().bottom ?? 0)
  if (y < header + 12 || y > window.innerHeight / 2) window.scrollBy({ top: y - header - 20 })
}
/** Another try (Live Match): the old answer is selected, so typing replaces it and it can also be corrected. */
function select() {
  const el = inputEl.value
  if (!el) return
  el.focus({ preventScroll: true })
  el.select()
}
defineExpose({ focus, select })

function setCaret(el: HTMLInputElement, pos: number) {
  try {
    el.setSelectionRange(pos, pos)
  } catch {
    /* some input types refuse selection APIs */
  }
}
function onInput(e: Event) {
  const el = e.target as HTMLInputElement
  const { value, caret } = sanitizeWithCaret(el.value, el.selectionStart)
  if (value !== el.value) {
    el.value = value
    setCaret(el, caret)
  }
  input.value = value
  inputHint.value = ''
}
function keypad(k: string) {
  if (props.feedback || props.submitting) return
  inputHint.value = ''
  const el = inputEl.value
  const cur = el ? el.value : input.value
  const { value, caret } = editAnswer(cur, el?.selectionStart ?? null, el?.selectionEnd ?? null, k)
  input.value = value
  if (el) {
    el.value = value
    if (document.activeElement !== el) el.focus({ preventScroll: true })
    setCaret(el, caret)
  }
}
function onKey(e: KeyboardEvent) {
  if (!props.active || e.ctrlKey || e.metaKey || e.altKey) return
  const tag = (e.target as HTMLElement | null)?.tagName
  const interactive = tag === 'INPUT' || tag === 'BUTTON' || tag === 'A' || tag === 'TEXTAREA'
  if (e.key === 'Enter') {
    if (interactive) return
    e.preventDefault()
    if (props.feedback) emit('next')
    else if (!isChoice.value && !iKind.value && !mShape.value) submit(input.value)
    return
  }
  if (props.feedback || tag === 'INPUT' || iKind.value || mShape.value) return
  if (isChoice.value && /^[1-9]$/.test(e.key)) {
    const c = choices.value[Number(e.key) - 1]
    if (c !== undefined) {
      e.preventDefault()
      submit(c)
    }
  } else if (!isChoice.value && TYPED_KEY.test(e.key)) {
    e.preventDefault()
    keypad(e.key)
    inputEl.value?.focus({ preventScroll: !props.practice })
  } else if (!isChoice.value && e.key === 'Backspace') {
    e.preventDefault()
    keypad('back')
  }
}
function choiceState(c: string): string {
  if (!props.feedback) return chosen.value === c ? 'pending' : ''
  if (props.practice && c === props.feedback.correct_answer) return 'right'
  if (c === chosen.value) return props.feedback.correct && !props.practice ? 'right' : 'wrong'
  return 'dim'
}

onMounted(() => window.addEventListener('keydown', onKey))
onBeforeUnmount(() => window.removeEventListener('keydown', onKey))
</script>

<template>
  <section class="qcard card" :class="{ 'is-practice': practice, ok: feedback?.correct, bad: feedback && !feedback.correct }">
    <h1 :id="`${id}-prompt`" ref="questionEl" class="prompt" :class="{ story: isStory }" tabindex="-1"><MathText :text="l(question.prompt)" /></h1>
    <FigureView v-if="question.figure && !isGraphs" :figure="question.figure" :locale="locale" />
    <p :id="`${id}-expr`" v-if="question.expression" class="expression"><MathText :text="question.expression" :locale="locale" display /></p>
    <!-- graphs to choose from (cycle 48) go after the function -->
    <FigureView v-if="isGraphs" :figure="question.figure" :locale="locale" />

    <div v-if="isChoice" class="choices" :class="choicesClass" role="group" :aria-label="t('practice.chooseAnswer')">
      <button
        v-for="(c, ci) in choices"
        :key="c + ci"
        type="button"
        class="choice"
        :class="choiceState(c)"
        :disabled="!!feedback || submitting"
        @click="submit(c)"
      >
        <span v-if="!coarse" class="kbd" aria-hidden="true">{{ ci + 1 }}</span>
        <span class="choice-val"><span v-if="labelOf(c)" class="choice-word">{{ labelOf(c) }}</span><MathText v-else :text="c" :locale="locale" display /></span>
      </button>
    </div>

    <InteractiveInput
      v-else-if="iKind"
      :question="question"
      :feedback="feedback"
      :submitting="submitting"
      :given="given"
      :id-base="id"
      :reveal="practice"
      @submit="submit"
    />

    <MatrixInput
      v-else-if="mShape"
      ref="matrixEl"
      :shape="mShape"
      :feedback="feedback"
      :submitting="submitting"
      :locale="locale"
      :id-base="id"
      :given="given"
      @submit="submit"
    />

    <form v-else class="answer-form" novalidate @submit.prevent="submit(input)">
      <label :for="id" class="sr-only">{{ t('practice.yourAnswer') }}</label>
      <input
        :id="id"
        ref="inputEl"
        :value="input"
        class="answer-input"
        :class="{ ok: feedback?.correct, bad: feedback && !feedback.correct }"
        type="text"
        :inputmode="answerInputMode"
        autocomplete="off"
        autocorrect="off"
        autocapitalize="off"
        spellcheck="false"
        enterkeyhint="done"
        maxlength="24"
        placeholder="?"
        :readonly="!!feedback || submitting"
        :aria-describedby="isStory ? `${id}-prompt ${id}-hint` : `${id}-prompt ${id}-expr ${id}-hint`"
        @input="onInput"
      />
      <button v-if="!feedback && !saved" type="submit" class="btn btn-lg btn-green check" :disabled="submitting">
        {{ t('practice.check') }}
      </button>
      <p :id="`${id}-hint`" class="hint" :class="{ warn: inputHint }">{{ inputHint || hintText }}</p>
      <div v-if="showKeypad && !feedback && !saved" class="keypad" role="group" :aria-label="t('practice.keypad')">
        <button
          v-for="k in keypadInfo.keys"
          :key="k"
          type="button"
          class="key"
          :data-key="k"
          @pointerdown.prevent
          @click="keypad(k)"
        >
          {{ keyLabel(k) }}
        </button>
        <button
          type="button"
          class="key key-back"
          :class="`span-${keypadInfo.backSpan}`"
          :aria-label="t('practice.backspace')"
          @pointerdown.prevent
          @click="keypad('back')"
        >
          ⌫
        </button>
      </div>
    </form>
  </section>
</template>

<style scoped>
.qcard {
  text-align: center;
  padding: 1.5rem 1.25rem;
  border-width: 3px;
  animation: bounce-in 0.3s ease both;
}
.qcard.ok {
  border-color: var(--c-green);
}
.qcard.bad {
  border-color: var(--c-red);
}
.prompt {
  font-size: 1.15rem;
  font-weight: 800;
  color: var(--c-ink-soft);
  margin: 0 0 0.5rem;
}
.prompt:focus {
  outline: none;
}
.prompt:focus-visible {
  box-shadow: var(--focus);
}
/* an everyday word problem (cycle 45): the story is the question, so it reads as a paragraph */
.prompt.story {
  margin: 0 auto 1rem;
  max-width: 34rem;
  text-align: start;
  font-size: 1.15rem;
  font-weight: 700;
  line-height: 1.45;
  color: var(--c-ink);
  overflow-wrap: break-word;
}
.expression {
  font-family: var(--font-num);
  font-size: clamp(2.2rem, 10vw, 3.4rem);
  font-weight: 900;
  margin: 0.25rem 0 1.25rem;
  color: var(--c-ink);
  letter-spacing: 0.02em;
  min-width: 0;
}
.choices {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
  gap: 0.75rem;
}
/* long choices (cycle 27): wider cells, or one per row, so the text keeps a readable size, unclipped */
.choices.choices-wide {
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 210px), 1fr));
}
.choices.choices-long {
  grid-template-columns: 1fr;
}
/* a labelled choice (cycle 24): a word, not a number — normal font, smaller, wraps */
.choice-word {
  display: block;
  font-family: var(--font);
  font-size: 1.05rem;
  line-height: 1.2;
  overflow-wrap: anywhere;
}
.choice {
  position: relative;
  min-height: 72px;
  border-radius: 16px;
  border: 3px solid var(--c-line);
  background: var(--c-card);
  font: inherit;
  font-family: var(--font-num);
  font-size: 1.7rem;
  font-weight: 900;
  color: var(--c-ink);
  cursor: pointer;
  box-shadow: 0 4px 0 var(--c-line);
  touch-action: manipulation;
}
.choice:hover:not(:disabled) {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
}
.choice:disabled {
  cursor: default;
}
.choice.pending {
  border-color: var(--c-primary);
}
.choice.right {
  border-color: var(--c-green);
  background: var(--c-green-soft);
  box-shadow: 0 4px 0 var(--c-green);
}
.choice.wrong {
  border-color: var(--c-red);
  background: var(--c-red-soft);
  box-shadow: 0 4px 0 var(--c-red);
}
.choice.dim {
  opacity: 0.55;
}
/* on the border (cycle 46): never over a long choice */
.kbd {
  position: absolute;
  top: -10px;
  left: 10px;
  line-height: 1.3;
  background: var(--c-card);
  font-size: 0.75rem;
  font-weight: 800;
  color: var(--c-muted);
  border: 1.5px solid var(--c-line);
  border-radius: 6px;
  padding: 0 0.3rem;
  font-family: var(--font);
}
.answer-form {
  display: grid;
  gap: 0.75rem;
  justify-items: center;
}
.answer-input {
  width: min(100%, 280px);
  min-height: 72px;
  text-align: center;
  font-family: var(--font-num);
  font-size: 2.2rem;
  font-weight: 900;
  color: var(--c-ink);
  border: 3px solid var(--c-field-line);
  border-radius: 18px;
  background: var(--c-surface-2);
  caret-color: var(--c-primary);
}
.answer-input:focus {
  outline: none;
  border-color: var(--c-primary);
  box-shadow: 0 0 0 5px color-mix(in srgb, var(--c-primary) 28%, transparent);
}
.answer-input.ok {
  border-color: var(--c-green);
  background: var(--c-green-soft);
}
.answer-input.bad {
  border-color: var(--c-red);
  background: var(--c-red-soft);
  text-decoration: line-through;
}
.check {
  width: min(100%, 280px);
}
.hint {
  margin: 0;
  font-size: 0.9rem;
  color: var(--c-muted);
}
.hint.warn {
  color: var(--c-danger);
  font-weight: 800;
}
.keypad {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 0.5rem;
  width: min(100%, 300px);
}
.key {
  min-height: 56px;
  border-radius: 14px;
  border: 2px solid var(--c-line);
  background: var(--c-card);
  font: inherit;
  font-family: var(--font-num);
  font-size: 1.5rem;
  font-weight: 900;
  color: var(--c-ink);
  box-shadow: 0 3px 0 var(--c-line);
  cursor: pointer;
  touch-action: manipulation;
}
.key:active {
  transform: translateY(2px);
  box-shadow: 0 1px 0 var(--c-line);
  background: var(--c-primary-soft);
}
.key-back {
  color: var(--c-danger);
}
.key-back.span-2 {
  grid-column: span 2;
}
.key-back.span-3 {
  grid-column: span 3;
}
@media (pointer: coarse) {
  .kbd {
    display: none;
  }
}

/* ---- low-resolution screens (cycle 31): 320 / 360 / 375 px wide, up to 640 px tall ----
   text shrinks or wraps, nothing is cut, the buttons stay in reach */
@media (max-width: 380px) {
  .qcard {
    padding: 1rem 0.75rem;
  }
  .prompt,
  .prompt.story {
    font-size: 1.05rem;
  }
  .prompt.story {
    line-height: 1.4;
  }
  .expression {
    font-size: clamp(1.7rem, 9vw, 2.4rem);
    margin-bottom: 0.9rem;
  }
  .choices,
  .choices.choices-wide {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 96px), 1fr));
    gap: 0.5rem;
  }
  .choices.choices-long,
  .choices.choices-row {
    grid-template-columns: 1fr;
  }
  .choice {
    min-height: 60px;
    font-size: 1.35rem;
    padding: 0.35rem 0.4rem;
    overflow-wrap: anywhere;
  }
  .keypad {
    gap: 0.4rem;
  }
}
@media (max-height: 640px) {
  .qcard {
    padding-top: 0.75rem;
    padding-bottom: 0.75rem;
  }
  .prompt {
    margin-bottom: 0.25rem;
  }
  .prompt.story {
    margin-bottom: 0.6rem;
    line-height: 1.35;
  }
  .expression {
    font-size: clamp(1.7rem, 8vw, 2.4rem);
    margin: 0.15rem 0 0.6rem;
  }
  .choice {
    min-height: 56px;
  }
  .key {
    min-height: 44px;
    font-size: 1.3rem;
  }
  .keypad {
    gap: 0.35rem;
  }
}
/* Practice only */
.is-practice {
  transition: border-color 0.2s ease;
}
.is-practice .choice {
  transition:
    transform 0.08s ease,
    border-color 0.15s ease,
    background 0.15s ease;
}
.is-practice .choice:active:not(:disabled) {
  transform: translateY(3px);
  box-shadow: 0 1px 0 var(--c-line);
}
.is-practice .choice.right {
  animation: pop 0.4s ease both;
}
</style>
