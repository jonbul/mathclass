<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { ReviewQuestion } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import AnswerView from '@/components/AnswerView.vue'
import FigureView from '@/components/FigureView.vue'
import MathText from '@/components/MathText.vue'
import WhyBox from './WhyBox.vue'

/**
 * Reviewed questions: the player's answer, the correct one, "Why?" and the explanation. After a
 * session the list holds the mistakes only; the offline review (`graded`) lists every question,
 * because nothing was said while playing, so each one starts with "Correct" / "Not quite".
 */
defineProps<{ items: ReviewQuestion[]; graded?: boolean }>()
const { t } = useI18n()
const { l, locale } = useL10n()
</script>

<template>
  <ol class="review-list" :class="{ graded }">
    <li
      v-for="(m, mi) in items"
      :key="m.id ?? mi"
      class="review-item"
      :class="graded && (m.correct ? 'ok' : 'bad')"
      :data-testid="graded ? 'offline-review-item' : undefined"
    >
      <p v-if="graded" class="ri-mark">
        <span class="ri-icon" aria-hidden="true">{{ m.correct ? '✓' : '✗' }}</span>
        {{ m.correct ? t('offline.correct') : t('offline.wrong') }}
      </p>
      <p v-if="m.prompt && l(m.prompt)" class="ri-prompt"><MathText :text="l(m.prompt)" /></p>
      <FigureView v-if="m.figure" :figure="m.figure" :locale="locale" size="sm" />
      <template v-if="m.expression"><p class="ri-expr"><MathText :text="m.expression" :locale="locale" display /></p></template>
      <dl class="ri-answers">
        <div class="ri-yours">
          <dt>{{ t('review.yourAnswer') }}</dt>
          <dd :class="{ struck: !m.correct && !!m.your_answer }">
            <AnswerView v-if="m.your_answer" :answer="m.your_answer" :question="m" :locale="locale" :tone="m.correct ? 'right' : 'wrong'" />
            <span v-else class="no-answer">{{ t('review.noAnswer') }}</span>
          </dd>
        </div>
        <div v-if="!m.correct" class="ri-correct">
          <dt>{{ t('review.correctAnswer') }}</dt>
          <dd><AnswerView :answer="m.correct_answer ?? '—'" :question="m" :locale="locale" tone="right" /></dd>
        </div>
      </dl>
      <WhyBox v-if="!m.correct && m.diagnosis && l(m.diagnosis.message)" :message="m.diagnosis.message" :plain="graded" />
      <p v-if="m.explanation && l(m.explanation)" class="ri-expl"><MathText :text="l(m.explanation)" :locale="locale" /></p>
    </li>
  </ol>
</template>

<style scoped>
.review-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.75rem;
}
.review-item {
  border: 2px solid var(--c-line);
  border-left: 6px solid var(--c-red);
  border-radius: var(--radius-sm);
  padding: 0.75rem 0.85rem;
  background: var(--c-card);
  min-width: 0;
}
.ri-prompt {
  margin: 0;
  font-weight: 700;
  color: var(--c-ink-soft);
  font-size: 0.95rem;
}
.ri-expr {
  margin: 0.2rem 0 0.5rem;
  font-family: var(--font-num);
  font-weight: 900;
  font-size: 1.5rem;
  min-width: 0;
}
.ri-answers {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin: 0;
}
.ri-answers > div {
  flex: 1 1 8rem;
  border-radius: 10px;
  padding: 0.35rem 0.6rem;
}
.ri-answers dt {
  font-size: 0.8rem;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}
.ri-answers dd {
  margin: 0;
  font-family: var(--font-num);
  font-weight: 900;
  font-size: 1.25rem;
  overflow-wrap: anywhere;
}
.ri-yours {
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
.ri-yours dd.struck {
  text-decoration: line-through;
  text-decoration-thickness: 2px;
}
.ri-yours .no-answer {
  color: var(--c-red-ink);
  font-style: italic;
  font-family: var(--font);
  font-size: 1.05rem;
}
.ri-correct {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.ri-expl {
  margin: 0.5rem 0 0;
  font-weight: 600;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
/* The offline review: right answers too. */
.review-item.ok {
  border-left-color: var(--c-green);
}
.ri-mark {
  margin: 0 0 0.25rem;
  font-weight: 900;
  display: flex;
  align-items: center;
  gap: 0.4rem;
}
.ri-icon {
  display: inline-grid;
  place-items: center;
  width: 1.6rem;
  height: 1.6rem;
  border-radius: 50%;
  color: #fff;
  background: var(--c-red);
}
.ok .ri-icon {
  background: var(--c-green-strong);
}
.ok .ri-yours {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.graded .ri-expr {
  overflow-wrap: anywhere;
}
.graded .ri-answers > div {
  min-width: 0;
}
.graded .no-answer {
  color: var(--c-muted);
  font: inherit;
  font-weight: 600;
}
</style>
