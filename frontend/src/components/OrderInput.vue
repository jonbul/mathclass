<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { OrderData } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { announce } from '@/composables/useAnnouncer'
import { decodeIndices, encodeIndices } from '@/utils/interactive'
import { speakMath } from '@/utils/speech'
import MathText from '@/components/MathText.vue'

/**
 * Order question (cycle 21): sort the items. Dragging an item is optional (WCAG 2.5.7): every
 * item also has Move up / Move down buttons, and with a keyboard the item's handle picks it up
 * (Space / Enter), the arrow keys move it, Space / Enter drops it and Escape puts it back. Each
 * move is announced in the live region ("3/4 moved to position 2 of 4"). The answer is the item
 * indices in the chosen order ("3,1,0,2"). After the answer each position shows ✓ / ✗.
 */
const props = defineProps<{
  data: OrderData
  feedback: { correct: boolean; correct_answer: string | null } | null
  submitting: boolean
  given?: string | null
  idBase?: string
}>()
const emit = defineEmits<{ submit: [answer: string] }>()

const { t } = useI18n()
const { locale } = useL10n()

const base = computed(() => props.idBase ?? 'ord')
const n = computed(() => props.data.items.length)
/** Current order: item indices, top to bottom. */
const order = ref<number[]>(props.data.items.map((_, i) => i))
watch(
  () => props.given,
  (g) => {
    const list = decodeIndices(g, n.value)
    if (list) order.value = list
  },
  { immediate: true },
)
/** Item index being moved with the keyboard (null = none) and where it started. */
const grabbed = ref<number | null>(null)
let grabFrom = -1
const handles = ref<HTMLElement[]>([])
const listEl = ref<HTMLElement | null>(null)
const locked = computed(() => !!props.feedback || props.submitting)
const correctList = computed(() => (props.feedback ? decodeIndices(props.feedback.correct_answer, n.value) : null))
const asc = computed(() => props.data.direction !== 'desc')

const spoken = (item: number) => speakMath(props.data.items[item] ?? '', locale.value)
const posOf = (item: number) => order.value.indexOf(item) + 1

function rowState(pos: number): '' | 'right' | 'wrong' {
  if (!correctList.value) return ''
  return correctList.value[pos] === order.value[pos] ? 'right' : 'wrong'
}

function focusHandle(item: number) {
  nextTick(() => {
    const el = handles.value.find((h) => h?.dataset.item === String(item))
    el?.focus({ preventScroll: true })
  })
}

/** Move `item` to position `to` (0-based); announce unless quiet. */
function moveTo(item: number, to: number, quiet = false): boolean {
  if (locked.value) return false
  const from = order.value.indexOf(item)
  const dest = Math.max(0, Math.min(n.value - 1, to))
  if (from < 0 || dest === from) return false
  const next = order.value.slice()
  next.splice(from, 1)
  next.splice(dest, 0, item)
  order.value = next
  if (!quiet) announce(t('interactive.moved', { item: spoken(item), pos: dest + 1, total: n.value }))
  return true
}

function moveBy(item: number, delta: number, refocus: 'handle' | 'button' = 'button') {
  if (moveTo(item, order.value.indexOf(item) + delta) && refocus === 'handle') focusHandle(item)
}

/** Move buttons: keep focus on the same button of the moved item when it still exists. */
function moveButton(item: number, delta: number) {
  const cls = delta < 0 ? 'mv-up' : 'mv-down'
  moveBy(item, delta)
  nextTick(() => {
    const row = listEl.value?.querySelector(`[data-row-item="${item}"]`)
    const same = row?.querySelector(`.${cls}`) as HTMLButtonElement | null
    if (same && !same.disabled) same.focus({ preventScroll: true })
    else (row?.querySelector('.mv-up:not(:disabled), .mv-down:not(:disabled)') as HTMLElement | null)?.focus({ preventScroll: true })
  })
}

// ---- keyboard pick-up / drop on the handle
function toggleGrab(item: number) {
  // the click a browser fires right after a drag is not a pick-up
  const afterDrag = Date.now() - dragEndedAt < 400
  dragEndedAt = 0
  if (locked.value || afterDrag) return
  if (grabbed.value === item) {
    grabbed.value = null
    announce(t('interactive.dropped', { item: spoken(item), pos: posOf(item), total: n.value }))
  } else {
    grabbed.value = item
    grabFrom = order.value.indexOf(item)
    announce(t('interactive.grabbed', { item: spoken(item), pos: posOf(item), total: n.value }))
  }
}
function onHandleKey(item: number, e: KeyboardEvent) {
  if (locked.value || grabbed.value !== item) return
  if (e.key === 'ArrowUp' || e.key === 'ArrowLeft') {
    e.preventDefault()
    moveBy(item, -1, 'handle')
  } else if (e.key === 'ArrowDown' || e.key === 'ArrowRight') {
    e.preventDefault()
    moveBy(item, 1, 'handle')
  } else if (e.key === 'Home') {
    e.preventDefault()
    if (moveTo(item, 0)) focusHandle(item)
  } else if (e.key === 'End') {
    e.preventDefault()
    if (moveTo(item, n.value - 1)) focusHandle(item)
  } else if (e.key === 'Escape') {
    e.preventDefault()
    e.stopPropagation()
    moveTo(item, grabFrom, true)
    grabbed.value = null
    announce(t('interactive.cancelled', { item: spoken(item), pos: posOf(item), total: n.value }))
    focusHandle(item)
  } else if (e.key === 'Tab') {
    grabbed.value = null
  }
}

// ---- pointer drag (optional)
const dragItem = ref<number | null>(null)
let startY = 0
let moved = false
let dragEndedAt = 0
function onPointerDown(item: number, e: PointerEvent) {
  if (locked.value || (e.button != null && e.button > 0)) return
  dragItem.value = item
  startY = e.clientY
  moved = false
  try {
    ;(e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId)
  } catch {
    /* synthetic events */
  }
}
function onPointerMove(e: PointerEvent) {
  const item = dragItem.value
  if (item == null || !listEl.value) return
  if (!moved && Math.abs(e.clientY - startY) < 6) return
  moved = true
  e.preventDefault()
  const rows = Array.from(listEl.value.querySelectorAll<HTMLElement>('[data-row-item]'))
  let to = rows.length - 1
  for (let i = 0; i < rows.length; i++) {
    const r = rows[i].getBoundingClientRect()
    if (e.clientY < r.top + r.height / 2) {
      to = i
      break
    }
  }
  moveTo(item, to, true)
}
function onPointerUp() {
  const item = dragItem.value
  dragItem.value = null
  if (item == null || !moved) return
  dragEndedAt = Date.now()
  announce(t('interactive.moved', { item: spoken(item), pos: posOf(item), total: n.value }))
}

function check() {
  if (locked.value) return
  grabbed.value = null
  emit('submit', encodeIndices(order.value))
}

function focus() {
  nextTick(() => handles.value[0]?.focus({ preventScroll: true }))
}
defineExpose({ focus })
</script>

<template>
  <div class="ord-input" data-testid="order-input">
    <p :id="`${base}-help`" class="ia-help">{{ t('interactive.orderHelp') }}</p>
    <p class="ord-end" aria-hidden="true">
      <span class="ord-arrow">▲</span> {{ asc ? t('interactive.smallest') : t('interactive.largest') }}
    </p>
    <ol ref="listEl" class="ord-list" :aria-label="asc ? t('interactive.orderListAsc') : t('interactive.orderListDesc')">
      <li
        v-for="(item, pos) in order"
        :key="item"
        class="ord-row"
        :class="[rowState(pos) ? `is-${rowState(pos)}` : '', { grabbed: grabbed === item, dragging: dragItem === item }]"
        :data-row-item="item"
      >
        <span class="ord-pos" aria-hidden="true">{{ pos + 1 }}</span>
        <button
          :ref="(el) => { if (el) handles[pos] = el as HTMLElement }"
          type="button"
          class="ord-handle"
          :data-item="item"
          :aria-pressed="grabbed === item ? 'true' : 'false'"
          :aria-describedby="`${base}-help`"
          :disabled="locked && !feedback"
          :aria-disabled="feedback ? 'true' : undefined"
          @click="toggleGrab(item)"
          @keydown="onHandleKey(item, $event)"
          @pointerdown="onPointerDown(item, $event)"
          @pointermove="onPointerMove"
          @pointerup="onPointerUp"
          @pointercancel="onPointerUp"
        >
          <span class="grip" aria-hidden="true">⠿</span>
          <span class="ord-val"><MathText :text="data.items[item]" :locale="locale" /></span>
          <span class="sr-only">, {{ t('interactive.position', { pos: pos + 1, total: order.length }) }}</span>
          <span v-if="rowState(pos)" class="ord-mark" :class="`m-${rowState(pos)}`">
            <span aria-hidden="true">{{ rowState(pos) === 'right' ? '✓' : '✗' }}</span>
            <span class="sr-only">, {{ rowState(pos) === 'right' ? t('interactive.rowRight') : t('interactive.rowWrong') }}</span>
          </span>
        </button>
        <span v-if="!feedback" class="ord-moves">
          <button
            type="button"
            class="mv mv-up"
            :disabled="pos === 0 || locked"
            :aria-label="t('interactive.moveUp', { item: spoken(item) })"
            @click="moveButton(item, -1)"
          >
            <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true"><path d="M6 15l6-6 6 6" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" /></svg>
          </button>
          <button
            type="button"
            class="mv mv-down"
            :disabled="pos === order.length - 1 || locked"
            :aria-label="t('interactive.moveDown', { item: spoken(item) })"
            @click="moveButton(item, 1)"
          >
            <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true"><path d="M6 9l6 6 6-6" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" /></svg>
          </button>
        </span>
      </li>
    </ol>
    <p class="ord-end" aria-hidden="true">
      <span class="ord-arrow">▼</span> {{ asc ? t('interactive.largest') : t('interactive.smallest') }}
    </p>
    <button v-if="!feedback" type="button" class="btn btn-lg btn-green check" :disabled="submitting" data-testid="ia-check" @click="check">
      {{ t('practice.check') }}
    </button>
  </div>
</template>

<style scoped>
.ord-input {
  display: grid;
  gap: 0.5rem;
}
.ia-help {
  margin: 0;
  font-size: 0.9rem;
  color: var(--c-muted);
}
.ord-end {
  margin: 0;
  font-size: 0.85rem;
  font-weight: 800;
  color: var(--c-ink-soft);
  text-align: left;
}
.ord-arrow {
  font-size: 0.7rem;
}
.ord-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.5rem;
}
.ord-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
}
.ord-pos {
  flex: none;
  width: 1.6rem;
  font-weight: 900;
  color: var(--c-ink-soft);
}
.ord-handle {
  flex: 1;
  min-width: 0;
  min-height: 56px;
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.4rem 0.75rem;
  border-radius: 14px;
  border: 3px solid var(--c-line-strong);
  background: var(--c-card);
  color: var(--c-ink);
  font: inherit;
  font-family: var(--font-num);
  font-size: 1.35rem;
  font-weight: 900;
  text-align: left;
  cursor: grab;
  touch-action: none;
  box-shadow: 0 3px 0 var(--c-line);
}
.ord-handle:disabled,
.ord-handle[aria-disabled='true'] {
  cursor: default;
}
.grip {
  color: var(--c-muted);
  font-size: 1.1rem;
}
.ord-val {
  flex: 1;
  min-width: 0;
}
.ord-row.grabbed .ord-handle,
.ord-row.dragging .ord-handle {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
  border-style: dashed;
}
.ord-row.is-right .ord-handle {
  border-color: var(--c-green-strong);
  background: var(--c-green-soft);
}
.ord-row.is-wrong .ord-handle {
  border-color: var(--c-red-strong);
  background: var(--c-red-soft);
}
.ord-mark {
  font-weight: 900;
}
.m-right {
  color: var(--c-green-ink);
}
.m-wrong {
  color: var(--c-red-ink);
}
.ord-moves {
  flex: none;
  display: flex;
  gap: 0.35rem;
}
.mv {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  border: 2px solid var(--c-line-strong);
  background: var(--c-card);
  color: var(--c-ink);
  display: grid;
  place-items: center;
  cursor: pointer;
  touch-action: manipulation;
}
.mv:hover:not(:disabled) {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
}
.mv:disabled {
  opacity: 0.4;
  cursor: default;
}
.check {
  justify-self: center;
  width: min(100%, 280px);
  margin-top: 0.25rem;
}

/* low-resolution screens (cycle 31) */
@media (max-width: 380px) {
  .ord-row {
    gap: 0.3rem;
  }
  .ord-val {
    font-size: 1rem;
    overflow-wrap: anywhere;
  }
}
</style>
