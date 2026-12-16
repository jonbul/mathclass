<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { NumberLineData } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { nearestTick, numberLineTicks, ratValue, tickIndexOf } from '@/utils/interactive'
import { speakMath } from '@/utils/speech'
import MathText from '@/components/MathText.vue'
import NumberLineTrack from '@/components/NumberLineTrack.vue'

/**
 * Number line question (cycle 21): place the marker on a tick. Three ways, none required:
 * tap / click the line, drag the marker (snaps to ticks), or the keyboard — the marker is a
 * `role="slider"` (arrows step, Page Up / Page Down jump, Home / End go to the ends) whose value
 * is spoken as words ("3 over 4"). Check is enabled once the marker is placed. After the answer
 * the marker turns green / red and a ✓ pin marks the correct tick.
 */
const props = defineProps<{
  data: NumberLineData
  feedback: { correct: boolean; correct_answer: string | null } | null
  submitting: boolean
  /** The answer already given (resumed screens): shown with the feedback. */
  given?: string | null
  idBase?: string
}>()
const emit = defineEmits<{ submit: [answer: string] }>()

const { t } = useI18n()
const { locale } = useL10n()

const base = computed(() => props.idBase ?? 'nl')
const ticks = computed(() => numberLineTicks(props.data))
const last = computed(() => ticks.value.length - 1)
const mid = computed(() => Math.round(last.value / 2))
/** Chosen tick (-1 = not placed yet). */
const idx = ref(-1)
const dragging = ref(false)
const thumbEl = ref<HTMLElement | null>(null)
const areaEl = ref<HTMLElement | null>(null)

watch(
  () => props.given,
  (g) => {
    if (g != null) idx.value = tickIndexOf(ticks.value, g)
  },
  { immediate: true },
)

const locked = computed(() => !!props.feedback || props.submitting)
const placed = computed(() => idx.value >= 0)
const shownIdx = computed(() => (placed.value ? idx.value : mid.value))
const value = computed(() => (placed.value ? ticks.value[idx.value].text : ''))
const valueText = computed(() => (placed.value ? speakMath(value.value, locale.value) : t('interactive.notPlaced')))
/** Near the ends the bubble leans inwards so it is never cut off. */
const bubbleEdge = computed(() => {
  const p = ticks.value[shownIdx.value]?.pos ?? 0.5
  return p < 0.1 ? 'edge-l' : p > 0.9 ? 'edge-r' : ''
})
const correctIdx = computed(() => (props.feedback ? tickIndexOf(ticks.value, props.feedback.correct_answer) : -1))
const state = computed<'' | 'right' | 'wrong'>(() => (props.feedback ? (props.feedback.correct ? 'right' : 'wrong') : ''))
const ends = computed(() => ({
  min: speakMath(ticks.value[0]?.text ?? '', locale.value),
  max: speakMath(ticks.value[last.value]?.text ?? '', locale.value),
}))

function setIdx(i: number) {
  if (locked.value || !ticks.value.length) return
  idx.value = Math.max(0, Math.min(last.value, i))
}

function onKey(e: KeyboardEvent) {
  if (locked.value) return
  const page = Math.max(1, Math.round(ticks.value.length / 10))
  const from = idx.value
  let to: number | null = null
  switch (e.key) {
    case 'ArrowRight':
    case 'ArrowUp':
      to = placed.value ? from + 1 : mid.value
      break
    case 'ArrowLeft':
    case 'ArrowDown':
      to = placed.value ? from - 1 : mid.value
      break
    case 'PageUp':
      to = placed.value ? from + page : mid.value
      break
    case 'PageDown':
      to = placed.value ? from - page : mid.value
      break
    case 'Home':
      to = 0
      break
    case 'End':
      to = last.value
      break
    case ' ':
    case 'Enter':
      if (!placed.value) {
        to = mid.value
        break
      }
      if (e.key === 'Enter') {
        e.preventDefault()
        e.stopPropagation()
        check()
      }
      return
    default:
      return
  }
  e.preventDefault()
  e.stopPropagation()
  setIdx(to)
}

function posFromEvent(e: PointerEvent | MouseEvent): number {
  const track = areaEl.value?.querySelector('.nl-track') as HTMLElement | null
  const r = (track ?? areaEl.value)?.getBoundingClientRect()
  if (!r || !r.width) return 0
  return (e.clientX - r.left) / r.width
}

function onPointerDown(e: PointerEvent) {
  if (locked.value || (e.button != null && e.button > 0)) return
  e.preventDefault()
  dragging.value = true
  try {
    areaEl.value?.setPointerCapture?.(e.pointerId)
  } catch {
    /* synthetic events have no active pointer */
  }
  setIdx(nearestTick(ticks.value, posFromEvent(e)))
}
function onPointerMove(e: PointerEvent) {
  if (!dragging.value) return
  setIdx(nearestTick(ticks.value, posFromEvent(e)))
}
function onPointerUp() {
  if (!dragging.value) return
  dragging.value = false
  thumbEl.value?.focus({ preventScroll: true })
}
onBeforeUnmount(() => (dragging.value = false))

function check() {
  if (locked.value || !placed.value) return
  emit('submit', value.value)
}

function focus() {
  nextTick(() => thumbEl.value?.focus({ preventScroll: true }))
}
defineExpose({ focus })
</script>

<template>
  <div class="nl-input" :class="{ dragging }" data-testid="number-line-input">
    <p :id="`${base}-help`" class="ia-help">{{ t('interactive.numberLineHelp') }}</p>
    <div
      ref="areaEl"
      class="nl-area"
      :class="{ locked }"
      data-testid="nl-area"
      @pointerdown="onPointerDown"
      @pointermove="onPointerMove"
      @pointerup="onPointerUp"
      @pointercancel="onPointerUp"
    >
      <NumberLineTrack :ticks="ticks" :locale="locale" :correct="feedback && !feedback.correct ? correctIdx : -1" />
      <div class="nl-overlay">
        <div
          v-if="ticks.length"
          ref="thumbEl"
          role="slider"
          tabindex="0"
          class="nl-thumb"
          :class="[state ? `is-${state}` : '', { ghost: !placed }]"
          :style="{ left: `${ticks[shownIdx].pos * 100}%` }"
          :aria-label="t('interactive.numberLineLabel', ends)"
          :aria-valuemin="ratValue(ticks[0].value)"
          :aria-valuemax="ratValue(ticks[last].value)"
          :aria-valuenow="ratValue(ticks[shownIdx].value)"
          :aria-valuetext="valueText"
          :aria-readonly="feedback ? 'true' : undefined"
          :aria-describedby="`${base}-help`"
          data-testid="nl-thumb"
          @keydown="onKey"
        >
          <span aria-hidden="true">{{ state === 'right' ? '✓' : state === 'wrong' ? '✗' : placed ? '' : '?' }}</span>
          <!-- the value above the thumb, so a finger on it never hides it (cycle 31); the slider
               itself announces it through aria-valuetext -->
          <span
            v-if="placed"
            class="nl-bubble"
            :class="bubbleEdge"
            :data-state="state || undefined"
            aria-hidden="true"
            data-testid="nl-bubble"
            ><MathText :text="value" :locale="locale"
          /></span>
        </div>
      </div>
    </div>
    <p class="nl-value" data-testid="nl-value">
      <template v-if="placed">
        {{ t('interactive.yourValue') }} <strong><MathText :text="value" :locale="locale" /></strong>
      </template>
      <span v-else class="muted">{{ t('interactive.notPlaced') }}</span>
    </p>
    <button
      v-if="!feedback"
      type="button"
      class="btn btn-lg btn-green check"
      :disabled="!placed || submitting"
      data-testid="ia-check"
      @click="check"
    >
      {{ t('practice.check') }}
    </button>
  </div>
</template>

<style scoped>
.nl-input {
  display: grid;
  gap: 0.6rem;
  justify-items: stretch;
}
.ia-help {
  margin: 0;
  font-size: 0.9rem;
  color: var(--c-muted);
}
.nl-area {
  position: relative;
  /* room above the line for the value bubble */
  padding: 3rem 0 0.25rem;
  touch-action: none;
  cursor: pointer;
  user-select: none;
  -webkit-user-select: none;
}
.nl-area.locked {
  cursor: default;
}
.nl-overlay {
  position: absolute;
  top: 3.25rem;
  left: 18px;
  right: 18px;
  height: 48px;
  pointer-events: none;
}
.nl-thumb {
  position: absolute;
  top: 6px;
  width: 36px;
  height: 36px;
  margin-left: -18px;
  border-radius: 50%;
  border: 3px solid var(--c-primary-shadow);
  background: var(--c-primary);
  color: var(--c-on-primary);
  display: grid;
  place-items: center;
  font-weight: 900;
  box-shadow: 0 3px 0 var(--c-primary-shadow);
  pointer-events: auto;
  cursor: grab;
  transition: left 0.12s ease;
}
.dragging .nl-thumb {
  cursor: grabbing;
  transition: none;
}
.nl-thumb.ghost {
  background: var(--c-card);
  color: var(--c-ink-soft);
  border-style: dashed;
  border-color: var(--c-field-line);
  box-shadow: none;
}
.nl-thumb.is-right {
  background: var(--c-green-soft);
  border-color: var(--c-green-strong);
  color: var(--c-green-ink);
  box-shadow: none;
}
.nl-thumb.is-wrong {
  background: var(--c-red-soft);
  border-color: var(--c-red-strong);
  color: var(--c-red-ink);
  box-shadow: none;
}
.nl-thumb:focus {
  outline: none;
}
.nl-thumb:focus-visible {
  box-shadow: var(--focus);
}
.nl-bubble {
  position: absolute;
  bottom: calc(100% + 8px);
  left: 50%;
  transform: translateX(-50%);
  min-width: 2.4rem;
  max-width: 7rem;
  padding: 0.15rem 0.6rem;
  border-radius: 12px;
  border: 2px solid var(--c-primary-shadow);
  background: var(--c-card);
  color: var(--c-ink);
  font-family: var(--font-num);
  font-size: 1.15rem;
  font-weight: 900;
  line-height: 1.25;
  text-align: center;
  white-space: nowrap;
  pointer-events: none;
  box-shadow: 0 2px 0 var(--c-primary-shadow);
}
/* a little pointer towards the thumb */
.nl-bubble::after {
  content: '';
  position: absolute;
  top: 100%;
  left: 50%;
  width: 10px;
  height: 10px;
  margin: -6px 0 0 -5px;
  background: inherit;
  border: inherit;
  border-top: 0;
  border-left: 0;
  transform: rotate(45deg);
}
.nl-bubble.edge-l {
  left: -6px;
  transform: none;
}
.nl-bubble.edge-l::after {
  left: 24px;
}
.nl-bubble.edge-r {
  left: auto;
  right: -6px;
  transform: none;
}
.nl-bubble.edge-r::after {
  left: auto;
  right: 19px;
  margin-right: 0;
}
.nl-bubble[data-state='right'] {
  border-color: var(--c-green-strong);
}
.nl-bubble[data-state='wrong'] {
  border-color: var(--c-red-strong);
}
.nl-value {
  margin: 0;
  min-height: 1.6em;
  font-size: 1.05rem;
  color: var(--c-ink);
}
.check {
  justify-self: center;
  width: min(100%, 280px);
}
@media (prefers-reduced-motion: reduce) {
  .nl-thumb {
    transition: none;
  }
}

@media (max-height: 640px) {
  .nl-area {
    padding-top: 2.6rem;
  }
  .nl-overlay {
    top: 2.85rem;
  }
}
</style>
