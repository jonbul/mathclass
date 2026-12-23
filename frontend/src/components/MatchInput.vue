<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { MatchData } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { announce } from '@/composables/useAnnouncer'
import { decodeIndices, encodeMatch } from '@/utils/interactive'
import { matchLayout } from '@/utils/math'
import { speakMath } from '@/utils/speech'
import MathText from '@/components/MathText.vue'

/**
 * Match question (cycle 21): relate each left item to one right item. Tap / click (or Enter /
 * Space) an item on either side, then its partner on the other side. A pair shows the left
 * item's letter on both items plus a colour (never colour alone); choosing a paired item again
 * undoes that pair, and Undo / Start again remove the last / all pairs. Check is enabled when
 * every item is paired. Answer: for each left item, its right partner's index ("2,0,1").
 */
const props = defineProps<{
  data: MatchData
  feedback: { correct: boolean; correct_answer: string | null } | null
  submitting: boolean
  given?: string | null
  idBase?: string
}>()
const emit = defineEmits<{ submit: [answer: string] }>()

const { t } = useI18n()
const { locale } = useL10n()

type Side = 'left' | 'right'
const base = computed(() => props.idBase ?? 'match')
const n = computed(() => props.data.left.length)
/** One item per row on a phone when an item (a long set, a 3-column matrix) is too wide for half a screen. */
const layout = computed(() => matchLayout([...props.data.left, ...props.data.right]))
/** pairs[left] = right index (null = not paired yet). */
const pairs = ref<(number | null)[]>(props.data.left.map(() => null))
/** Order the pairs were made in (left indices), for Undo. */
const history = ref<number[]>([])
const sel = ref<{ side: Side; i: number } | null>(null)
const rootEl = ref<HTMLElement | null>(null)

watch(
  () => props.given,
  (g) => {
    const list = decodeIndices(g, n.value)
    if (list) {
      pairs.value = list
      history.value = list.map((_, i) => i)
    }
  },
  { immediate: true },
)

const locked = computed(() => !!props.feedback || props.submitting)
const pairedCount = computed(() => pairs.value.filter((p) => p != null).length)
const answer = computed(() => encodeMatch(pairs.value))
const correctList = computed(() => (props.feedback ? decodeIndices(props.feedback.correct_answer, n.value) : null))
const LETTERS = 'ABCDEFGH'
const letter = (i: number) => LETTERS[i] ?? String(i + 1)
const leftOf = (j: number) => pairs.value.indexOf(j)
const say = (s: string) => speakMath(s, locale.value)
const itemText = (side: Side, i: number) => (side === 'left' ? props.data.left[i] : props.data.right[i])

function rowState(i: number): '' | 'right' | 'wrong' {
  if (!correctList.value) return ''
  return pairs.value[i] === correctList.value[i] ? 'right' : 'wrong'
}

function makePair(l: number, r: number) {
  const next = pairs.value.slice()
  next[l] = r
  pairs.value = next
  history.value = [...history.value.filter((x) => x !== l), l]
  announce(t('interactive.paired', { left: say(props.data.left[l]), right: say(props.data.right[r]) }))
}
function removePair(l: number, quiet = false) {
  const r = pairs.value[l]
  if (r == null) return
  const next = pairs.value.slice()
  next[l] = null
  pairs.value = next
  history.value = history.value.filter((x) => x !== l)
  if (!quiet) announce(t('interactive.unpaired', { left: say(props.data.left[l]), right: say(props.data.right[r]) }))
}

function choose(side: Side, i: number) {
  if (locked.value) return
  const other: Side = side === 'left' ? 'right' : 'left'
  const pairedLeft = side === 'left' ? (pairs.value[i] != null ? i : -1) : leftOf(i)
  const wasPaired = pairedLeft >= 0
  const s = sel.value
  if (s && s.side === other) {
    if (wasPaired) removePair(pairedLeft, true)
    const l = side === 'left' ? i : s.i
    const r = side === 'left' ? s.i : i
    // the selected item may itself be paired (re-pairing it moves the pair)
    if (pairs.value[l] != null) removePair(l, true)
    const oldLeft = leftOf(r)
    if (oldLeft >= 0) removePair(oldLeft, true)
    makePair(l, r)
    sel.value = null
    return
  }
  if (wasPaired) {
    removePair(pairedLeft)
    sel.value = { side, i }
    return
  }
  if (s && s.side === side && s.i === i) {
    sel.value = null
    return
  }
  sel.value = { side, i }
  announce(t('interactive.selected', { item: say(itemText(side, i)) }))
}

function undo() {
  const l = history.value[history.value.length - 1]
  if (l == null || locked.value) return
  removePair(l)
  sel.value = null
}
function reset() {
  if (locked.value || !pairedCount.value) return
  pairs.value = props.data.left.map(() => null)
  history.value = []
  sel.value = null
  announce(t('interactive.resetDone'))
  focus()
}

function check() {
  if (locked.value || !answer.value) return
  sel.value = null
  emit('submit', answer.value)
}

/** Colour slot of a pair (by its left index); the letter is the non-colour cue. */
const pairClass = (l: number) => `pair-${l % 4}`

function focus() {
  nextTick(() => (rootEl.value?.querySelector('.mt-item') as HTMLElement | null)?.focus({ preventScroll: true }))
}
defineExpose({ focus })
</script>

<template>
  <div ref="rootEl" class="mt-input" data-testid="match-input">
    <p :id="`${base}-help`" class="ia-help">{{ t('interactive.matchHelp') }}</p>
    <div class="mt-cols" :class="`mt-${layout}`" :data-layout="layout">
      <div class="mt-col" role="group" :aria-label="t('interactive.matchLeft')">
        <button
          v-for="(item, i) in data.left"
          :key="`l${i}`"
          type="button"
          class="mt-item mt-left"
          :class="[
            pairs[i] != null ? `paired ${pairClass(i)}` : '',
            rowState(i) ? `is-${rowState(i)}` : '',
            { selected: sel?.side === 'left' && sel.i === i },
          ]"
          :aria-pressed="sel?.side === 'left' && sel.i === i ? 'true' : 'false'"
          :aria-describedby="`${base}-help`"
          :aria-disabled="feedback ? 'true' : undefined"
          :disabled="submitting && !feedback"
          :data-left="i"
          @click="choose('left', i)"
        >
          <span class="mt-badge" aria-hidden="true">{{ letter(i) }}</span>
          <span class="mt-val"><MathText :text="item" :locale="locale" wrap /></span>
          <span v-if="pairs[i] != null" class="sr-only"
            >, {{ t('interactive.matchedWith', { item: say(data.right[pairs[i]!]) }) }}</span
          >
          <span v-if="rowState(i)" class="mt-mark" :class="`m-${rowState(i)}`">
            <span aria-hidden="true">{{ rowState(i) === 'right' ? '✓' : '✗' }}</span>
            <span class="sr-only">, {{ rowState(i) === 'right' ? t('interactive.rowRight') : t('interactive.rowWrong') }}</span>
          </span>
        </button>
      </div>
      <div class="mt-col" role="group" :aria-label="t('interactive.matchRight')">
        <button
          v-for="(item, j) in data.right"
          :key="`r${j}`"
          type="button"
          class="mt-item mt-right"
          :class="[leftOf(j) >= 0 ? `paired ${pairClass(leftOf(j))}` : '', { selected: sel?.side === 'right' && sel.i === j }]"
          :aria-pressed="sel?.side === 'right' && sel.i === j ? 'true' : 'false'"
          :aria-describedby="`${base}-help`"
          :aria-disabled="feedback ? 'true' : undefined"
          :disabled="submitting && !feedback"
          :data-right="j"
          @click="choose('right', j)"
        >
          <span class="mt-badge" :class="{ empty: leftOf(j) < 0 }" aria-hidden="true">{{ leftOf(j) >= 0 ? letter(leftOf(j)) : '' }}</span>
          <span class="mt-val"><MathText :text="item" :locale="locale" wrap /></span>
          <span v-if="leftOf(j) >= 0" class="sr-only">, {{ t('interactive.matchedWith', { item: say(data.left[leftOf(j)]) }) }}</span>
        </button>
      </div>
    </div>
    <template v-if="!feedback">
      <p class="mt-count" data-testid="match-count">{{ t('interactive.matchCount', { n: pairedCount, total: n }) }}</p>
      <div class="mt-tools">
        <button type="button" class="btn btn-ghost mt-tool" :disabled="!history.length || submitting" data-testid="match-undo" @click="undo">
          <span aria-hidden="true">↶</span> {{ t('interactive.undo') }}
        </button>
        <button type="button" class="btn btn-ghost mt-tool" :disabled="!pairedCount || submitting" data-testid="match-reset" @click="reset">
          {{ t('interactive.reset') }}
        </button>
      </div>
      <button type="button" class="btn btn-lg btn-green check" :disabled="!answer || submitting" data-testid="ia-check" @click="check">
        {{ t('practice.check') }}
      </button>
    </template>
  </div>
</template>

<style scoped>
.mt-input {
  display: grid;
  gap: 0.6rem;
}
.ia-help {
  margin: 0;
  font-size: 0.9rem;
  color: var(--c-muted);
}
.mt-cols {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  gap: 0.75rem 1rem;
}
.mt-col {
  display: grid;
  gap: 0.5rem;
  align-content: start;
  min-width: 0;
}
.mt-item {
  position: relative;
  min-height: 56px;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.4rem 0.6rem;
  border-radius: 14px;
  border: 3px solid var(--c-line-strong);
  background: var(--c-card);
  color: var(--c-ink);
  font: inherit;
  font-family: var(--font-num);
  font-size: 1.2rem;
  font-weight: 900;
  text-align: left;
  cursor: pointer;
  touch-action: manipulation;
  box-shadow: 0 3px 0 var(--c-line);
}
.mt-item:hover:not([aria-disabled='true']):not(:disabled) {
  border-color: var(--c-primary);
}
.mt-item[aria-disabled='true'] {
  cursor: default;
}
.mt-item.selected {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
  border-style: dashed;
}
.mt-val {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}
.mt-badge {
  flex: none;
  width: 1.7rem;
  height: 1.7rem;
  border-radius: 50%;
  display: grid;
  place-items: center;
  font-family: var(--font);
  font-size: 0.85rem;
  font-weight: 900;
  border: 2px solid var(--c-field-line);
  background: var(--c-surface-2, var(--c-card));
  color: var(--c-ink);
}
.mt-badge.empty {
  border-style: dashed;
}
/* pair colours (+ the letter, never colour alone) */
.paired.pair-0 { border-color: var(--c-primary); background: var(--c-primary-soft); }
.paired.pair-1 { border-color: var(--c-teal); background: var(--c-teal-soft); }
.paired.pair-2 { border-color: var(--c-orange); background: var(--c-orange-soft); }
.paired.pair-3 { border-color: var(--c-pink); background: var(--c-pink-soft); }
.paired.pair-0 .mt-badge { background: var(--c-primary); border-color: var(--c-primary); color: var(--c-on-primary); }
.paired.pair-1 .mt-badge { background: var(--c-teal-soft); border-color: var(--c-teal-ink); color: var(--c-teal-ink); }
.paired.pair-2 .mt-badge { background: var(--c-orange-soft); border-color: var(--c-orange-ink); color: var(--c-orange-ink); }
.paired.pair-3 .mt-badge { background: var(--c-pink-soft); border-color: var(--c-pink-ink); color: var(--c-pink-ink); }
.mt-item.is-right {
  border-color: var(--c-green-strong);
}
.mt-item.is-wrong {
  border-color: var(--c-red-strong);
}
/* on the corner of the item (cycle 46): never over what it says */
.mt-mark {
  position: absolute;
  top: -0.6rem;
  right: -0.45rem;
  display: grid;
  place-items: center;
  width: 1.4rem;
  height: 1.4rem;
  border: 2px solid currentColor;
  border-radius: 50%;
  background: var(--c-card);
  font-family: var(--font);
  font-size: 0.85rem;
  font-weight: 900;
  line-height: 1;
}
.m-right {
  color: var(--c-green-ink);
}
.m-wrong {
  color: var(--c-red-ink);
}
.mt-count {
  margin: 0;
  font-size: 0.9rem;
  font-weight: 800;
  color: var(--c-ink-soft);
}
.mt-tools {
  display: flex;
  gap: 0.5rem;
  justify-content: center;
  flex-wrap: wrap;
}
.mt-tool {
  min-height: 44px;
}
.check {
  justify-self: center;
  width: min(100%, 280px);
}

/* a wide item (cycle 32): a single column on a phone, left items first, then the right ones */
@media (max-width: 560px) {
  .mt-stacked {
    grid-template-columns: minmax(0, 1fr);
  }
}

/* low-resolution screens (cycle 31): smaller items, units never split from their number */
@media (max-width: 380px) {
  .mt-cols {
    gap: 0.5rem;
  }
  .mt-item {
    min-height: 48px;
    gap: 0.3rem;
    padding: 0.3rem 0.4rem;
    border-width: 2px;
    font-size: 1rem;
    line-height: 1.2;
  }
  .mt-badge {
    width: 1.4rem;
    height: 1.4rem;
    font-size: 0.72rem;
  }
}
@media (max-height: 640px) {
  .mt-input {
    gap: 0.4rem;
  }
  .mt-col {
    gap: 0.35rem;
  }
  .mt-item {
    min-height: 46px;
  }
  .mt-tools {
    gap: 0.35rem;
  }
  .mt-tool {
    min-height: 40px;
  }
}
</style>
