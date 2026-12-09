<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Locale } from '@/api/types'
import { interactiveKind, matchRows, numberLineTicks, orderItems, tickIndexOf, type InteractiveLike } from '@/utils/interactive'
import { choiceLabel, type ChoiceLabelled } from '@/utils/choiceLabels'
import MathText from '@/components/MathText.vue'
import NumberLineTrack from '@/components/NumberLineTrack.vue'

/**
 * An answer as the player sees it in feedback and reviews: plain maths for typed / choice
 * questions; for the interactive kinds (cycle 21) the arrangement it encodes — the pairs of a
 * match ("3 × 4 ↔ 12"), the items of an order in that order, a number line with the value
 * marked. A labelled choice (cycle 24) shows its label. An answer that does not decode falls back
 * to its text.
 */
const props = defineProps<{
  answer: string
  question?: (InteractiveLike & ChoiceLabelled) | null
  locale: Locale
  /** Marks the arrangement as the correct one (green) or a wrong one (red). */
  tone?: 'right' | 'wrong' | ''
}>()
const { t } = useI18n()

const kind = computed(() => interactiveKind(props.question))
const rows = computed(() => (kind.value === 'match' ? matchRows(props.question!.match!, props.answer) : null))
const items = computed(() => (kind.value === 'order' ? orderItems(props.question!.order!, props.answer) : null))
const ticks = computed(() => (kind.value === 'number_line' ? numberLineTicks(props.question!.number_line!) : []))
const tick = computed(() => tickIndexOf(ticks.value, props.answer))
const desc = computed(() => props.question?.order?.direction === 'desc')
/** A labelled choice (cycle 24): the word in the user's language instead of the raw key. */
const word = computed(() => (kind.value ? null : choiceLabel(props.question, props.answer, props.locale, (k) => t(k))))
</script>

<template>
  <ul v-if="rows" class="av av-pairs" :class="tone ? `tone-${tone}` : ''" data-testid="answer-pairs">
    <li v-for="(r, i) in rows" :key="i">
      <span class="av-chip"><MathText :text="r.left" :locale="locale" /></span>
      <span class="av-link" aria-hidden="true">↔</span>
      <span class="sr-only">{{ t('interactive.with') }}</span>
      <span class="av-chip"><MathText :text="r.right" :locale="locale" /></span>
    </li>
  </ul>
  <ol v-else-if="items" class="av av-order" :class="tone ? `tone-${tone}` : ''" data-testid="answer-order">
    <li v-for="(it, i) in items" :key="i">
      <span class="av-chip"><MathText :text="it" :locale="locale" /></span>
      <span v-if="i < items.length - 1" class="av-link" aria-hidden="true">{{ desc ? '>' : '<' }}</span>
    </li>
  </ol>
  <span v-else-if="kind === 'number_line' && tick >= 0" class="av av-line" :class="tone ? `tone-${tone}` : ''" data-testid="answer-line">
    <span class="av-value"><MathText :text="answer" :locale="locale" /></span>
    <NumberLineTrack class="av-track" :ticks="ticks" :locale="locale" :marker="tick" :marker-state="tone || ''" compact />
  </span>
  <span v-else-if="word" class="av-word" data-testid="answer-word">{{ word }}</span>
  <MathText v-else :text="answer" :locale="locale" />
</template>

<style scoped>
.av {
  margin: 0.25rem 0 0;
  padding: 0;
  list-style: none;
  font-family: var(--font-num);
  font-weight: 800;
}
.av-pairs {
  display: grid;
  gap: 0.3rem;
}
.av-pairs li,
.av-order {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.35rem;
}
.av-order li {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
}
.av-chip {
  display: inline-block;
  padding: 0.1rem 0.5rem;
  border-radius: 10px;
  border: 2px solid var(--c-line-strong);
  background: var(--c-card);
  color: var(--c-ink);
}
.tone-right .av-chip {
  border-color: var(--c-green-strong);
}
.tone-wrong .av-chip {
  border-color: var(--c-red-strong);
}
.av-link {
  color: var(--c-ink-soft);
}
.av-line {
  display: block;
  min-width: min(100%, 260px);
}
.av-value {
  display: inline-block;
}
.av-track {
  margin-top: 0.25rem;
}
</style>
