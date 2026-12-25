<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Question } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { choiceLabel } from '@/utils/choiceLabels'
import FigureView from '@/components/FigureView.vue'
import MathText from '@/components/MathText.vue'

/** A question to read, not to answer: the class's big screen, who watches a tie-break, and the reveal. */
const props = defineProps<{ question: Question; big?: boolean; answer?: string | null }>()
const { t } = useI18n()
const { l, locale } = useL10n()
const choices = computed(() => (props.question.kind === 'choice' ? (props.question.choices ?? []) : []))
const labelOf = (c: string) => choiceLabel(props.question, c, locale.value, (k) => t(k))
const isGraphs = computed(() => (props.question.figure as { type?: string } | null)?.type === 'graphs')
</script>

<template>
  <div class="lq" :class="{ big, story: !question.expression && !question.figure }">
    <p class="prompt"><MathText :text="l(question.prompt)" /></p>
    <FigureView v-if="question.figure && !isGraphs" :figure="question.figure" :locale="locale" />
    <p v-if="question.expression" class="expression"><MathText :text="question.expression" :locale="locale" display /></p>
    <FigureView v-if="isGraphs" :figure="question.figure" :locale="locale" />
    <ul v-if="choices.length" class="choices">
      <li v-for="(c, i) in choices" :key="i" class="choice" :class="{ right: answer === c }">
        <span v-if="answer === c" class="tick" aria-hidden="true">✓</span>
        <span v-if="labelOf(c)" class="word">{{ labelOf(c) }}</span><MathText v-else :text="c" :locale="locale" />
      </li>
    </ul>
  </div>
</template>

<style scoped>
.lq {
  text-align: center;
  min-width: 0;
}
.prompt {
  margin: 0 0 0.5rem;
  font-size: 1.1rem;
  font-weight: 800;
  color: var(--c-ink-soft);
  overflow-wrap: break-word;
}
.story .prompt {
  max-width: 38em;
  margin-inline: auto;
  text-align: start;
  line-height: 1.45;
  color: var(--c-ink);
}
.expression {
  margin: 0.25rem 0 0.75rem;
  font-family: var(--font-num);
  font-size: clamp(1.7rem, 8vw, 2.6rem);
  font-weight: 900;
  min-width: 0;
}
.choices {
  list-style: none;
  margin: 0.5rem 0 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.6rem;
}
.choice {
  max-width: 100%;
  min-width: 5rem;
  padding: 0.5rem 1rem;
  border: 3px solid var(--c-line);
  border-radius: 16px;
  background: var(--c-card);
  font-family: var(--font-num);
  font-size: 1.3rem;
  font-weight: 900;
  overflow-wrap: anywhere;
}
.choice.right {
  border-color: var(--c-green);
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.word {
  font-family: var(--font);
  font-size: 0.85em;
}
/* the class's big screen: read from the last row */
@media (min-width: 760px) {
  .big .prompt {
    font-size: clamp(1.7rem, 2.9vw, 3.4rem);
    line-height: 1.3;
  }
  .big .expression {
    font-size: clamp(3rem, 6.5vw, 7.5rem);
  }
  .big .choice {
    font-size: clamp(1.9rem, 3.2vw, 3.8rem);
    padding: 0.5em 1em;
  }
}
/* figures and tables have sizes of their own: grown for a classroom, then fitted by useFitScreen */
@media (min-width: 1000px) {
  .big :deep(.fig) {
    zoom: 1.25;
  }
}
@media (min-width: 1600px) {
  .big :deep(.fig) {
    zoom: 1.75;
  }
}
</style>
