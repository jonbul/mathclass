<script setup lang="ts">
import type { Locale } from '@/api/types'
import type { Tick } from '@/utils/interactive'
import MathText from '@/components/MathText.vue'

/**
 * The drawing of a number line (cycle 21): the line, a tick per step, the printed labels and up
 * to two markers (the player's and the correct one). Decorative (aria-hidden): NumberLineInput
 * puts the slider on top, AnswerView adds the value as text.
 */
defineProps<{
  ticks: Tick[]
  locale: Locale
  /** Tick index of the main marker (-1 = none). */
  marker?: number
  /** Marker state: '' (choosing), 'right', 'wrong'. */
  markerState?: '' | 'right' | 'wrong'
  /** Tick index of the correct value shown next to a wrong marker (-1 = none). */
  correct?: number
  compact?: boolean
}>()
</script>

<template>
  <div class="nl-track" :class="{ compact }" aria-hidden="true">
    <div class="nl-line" />
    <span
      v-for="(tk, i) in ticks"
      :key="i"
      class="nl-tick"
      :class="{ major: !!tk.label }"
      :style="{ left: `${tk.pos * 100}%` }"
    />
    <span
      v-for="(tk, i) in ticks"
      v-show="tk.label"
      :key="`l${i}`"
      class="nl-label"
      :style="{ left: `${tk.pos * 100}%` }"
      ><MathText :text="tk.label ?? ''" :locale="locale"
    /></span>
    <span
      v-if="correct != null && correct >= 0 && correct !== marker"
      class="nl-pin nl-pin-correct"
      data-testid="nl-correct"
      :style="{ left: `${ticks[correct].pos * 100}%` }"
      >✓</span
    >
    <span
      v-if="marker != null && marker >= 0 && compact"
      class="nl-pin"
      :class="markerState ? `nl-pin-${markerState}` : ''"
      :style="{ left: `${ticks[marker].pos * 100}%` }"
      >{{ markerState === 'wrong' ? '✗' : markerState === 'right' ? '✓' : '' }}</span
    >
  </div>
</template>

<style scoped>
.nl-track {
  position: relative;
  height: 84px;
  margin: 0 18px;
}
.nl-track.compact {
  height: 80px;
}
.nl-line {
  position: absolute;
  left: -12px;
  right: -12px;
  top: 22px;
  height: 4px;
  border-radius: 2px;
  background: var(--c-ink-soft);
}
.nl-tick {
  position: absolute;
  top: 16px;
  width: 2px;
  height: 16px;
  margin-left: -1px;
  background: var(--c-ink-soft);
}
.nl-tick.major {
  top: 12px;
  height: 24px;
  width: 3px;
  margin-left: -1.5px;
  background: var(--c-ink);
}
.nl-label {
  position: absolute;
  top: 38px;
  transform: translateX(-50%);
  font-family: var(--font-num);
  font-weight: 800;
  font-size: 0.95rem;
  color: var(--c-ink);
  white-space: nowrap;
}
.nl-pin {
  position: absolute;
  top: 6px;
  width: 26px;
  height: 26px;
  margin-left: -13px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  font-size: 0.85rem;
  font-weight: 900;
  border: 3px solid var(--c-primary);
  background: var(--c-primary-soft);
  color: var(--c-ink);
}
.nl-pin-right,
.nl-pin-correct {
  border-color: var(--c-green-strong);
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.nl-pin-wrong {
  border-color: var(--c-red-strong);
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
</style>
