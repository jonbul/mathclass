<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { ReviewQuestion } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { useOfflineStore } from '@/stores/offline'
import { useCurriculumStore } from '@/stores/curriculum'
import { enrichReview } from '@/utils/interactive'
import type { SyncedSession } from '@/offline/queue'
import StarRow from '@/components/StarRow.vue'
import MathText from '@/components/MathText.vue'
import FigureView from '@/components/FigureView.vue'
import AnswerView from '@/components/AnswerView.vue'

/**
 * The review after an offline sync (cycle 41): for each credited session, its score, stars and XP
 * and every question — right or wrong, the player's answer and the correct one, the explanation
 * and the "Why?" diagnosis (GET /sessions/{session_id}/review of the practice session it became).
 */
const { t } = useI18n()
const { l, locale } = useL10n()
const offline = useOfflineStore()
const curriculum = useCurriculumStore()

type Block = { s: SyncedSession; name: string; items: ReviewQuestion[] | null; failed: boolean }
const blocks = ref<Block[]>([])
const loading = ref(true)
const titleEl = ref<HTMLElement | null>(null)

const nameOf = (s: SyncedSession) => {
  const tt = s.title ?? curriculum.findSkill(s.skill_id)?.skill.title ?? null
  return tt ? l(tt) : t('offline.unknownSkill', { n: s.skill_id })
}
const empty = computed(() => !loading.value && !blocks.value.length)

onMounted(async () => {
  await offline.ready()
  offline.dismissToast()
  const sessions = offline.summary?.sessions ?? []
  blocks.value = sessions.map((s) => ({ s, name: nameOf(s), items: null, failed: false }))
  loading.value = false
  nextTick(() => titleEl.value?.focus({ preventScroll: true }))
  await Promise.all(
    blocks.value.map(async (b, i) => {
      if (!b.s.session_id) {
        blocks.value[i] = { ...b, failed: true }
        return
      }
      try {
        const r = await api.review(b.s.session_id)
        blocks.value[i] = { ...b, items: enrichReview(r.questions, b.s.questions) }
      } catch {
        blocks.value[i] = { ...b, failed: true }
      }
    }),
  )
})
</script>

<template>
  <div class="oreview" data-testid="offline-review">
    <h1 ref="titleEl" class="or-title" tabindex="-1">{{ t('offline.reviewTitle') }}</h1>
    <div v-if="loading" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <p v-else-if="empty" class="card">{{ t('offline.reviewEmpty') }}</p>

    <section v-for="(b, bi) in blocks" :key="b.s.offline_session_id" class="card or-block" :aria-labelledby="`or-h-${bi}`" data-testid="offline-review-block">
      <h2 :id="`or-h-${bi}`" class="or-skill">{{ b.name }}</h2>
      <StarRow :stars="b.s.stars" :size="32" :world="curriculum.findSkill(b.s.skill_id)?.world.key ?? null" class="or-stars" />
      <p class="or-score">
        {{ t('results.score', { correct: b.s.correct, total: b.s.total }) }}
        <span class="or-xp">· {{ t('results.xpGained', { xp: b.s.xp }) }}</span>
      </p>

      <div v-if="!b.items && !b.failed" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
      <p v-else-if="b.failed" class="muted" role="status">{{ t('offline.reviewFailed') }}</p>
      <ol v-else-if="b.items" class="review-list">
        <li v-for="(m, mi) in b.items" :key="m.id ?? mi" class="review-item" :class="m.correct ? 'ok' : 'bad'" data-testid="offline-review-item">
          <p class="ri-mark">
            <span class="ri-icon" aria-hidden="true">{{ m.correct ? '✓' : '✗' }}</span>
            {{ m.correct ? t('offline.correct') : t('offline.wrong') }}
          </p>
          <p v-if="m.prompt && l(m.prompt)" class="ri-prompt"><MathText :text="l(m.prompt)" /></p>
          <FigureView v-if="m.figure" :figure="m.figure" :locale="locale" size="sm" />
          <p v-if="m.expression" class="ri-expr"><MathText :text="m.expression" :locale="locale" display /></p>
          <dl class="ri-answers">
            <div class="ri-yours">
              <dt>{{ t('review.yourAnswer') }}</dt>
              <dd :class="{ struck: !m.correct && !!m.your_answer }">
                <AnswerView v-if="m.your_answer" :answer="m.your_answer" :question="m" :locale="locale" :tone="m.correct ? 'right' : 'wrong'" />
                <span v-else class="muted">{{ t('review.noAnswer') }}</span>
              </dd>
            </div>
            <div v-if="!m.correct" class="ri-correct">
              <dt>{{ t('review.correctAnswer') }}</dt>
              <dd><AnswerView :answer="m.correct_answer ?? '—'" :question="m" :locale="locale" tone="right" /></dd>
            </div>
          </dl>
          <div v-if="!m.correct && m.diagnosis && l(m.diagnosis.message)" class="why-box">
            <p class="why-title">{{ t('practice.why') }}</p>
            <p class="why-text"><MathText :text="l(m.diagnosis.message)" :locale="locale" /></p>
          </div>
          <p v-if="m.explanation && l(m.explanation)" class="ri-expl"><MathText :text="l(m.explanation)" :locale="locale" /></p>
        </li>
      </ol>
    </section>

    <div class="row">
      <RouterLink to="/learn" class="btn btn-lg btn-yellow">{{ t('results.backToMap') }}</RouterLink>
    </div>
  </div>
</template>

<style scoped>
.oreview {
  max-width: 640px;
  margin: 0 auto;
}
.or-title {
  margin: 0 0 1rem;
  font-size: clamp(1.5rem, 6vw, 2rem);
  overflow-wrap: anywhere;
}
.or-title:focus {
  outline: none;
}
.or-title:focus-visible {
  box-shadow: var(--focus);
  border-radius: 12px;
}
.or-block {
  margin-bottom: 1rem;
  min-width: 0;
}
.or-skill {
  margin: 0;
  font-size: 1.3rem;
  overflow-wrap: anywhere;
}
.or-stars {
  margin: 0.4rem 0;
}
.or-score {
  font-weight: 800;
  font-size: 1.1rem;
  margin: 0 0 0.75rem;
}
.or-xp {
  color: var(--c-ink-soft);
}
.muted {
  color: var(--c-muted);
  font-weight: 600;
}
.row {
  display: flex;
  justify-content: center;
  margin-top: 1rem;
}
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
  overflow-wrap: anywhere;
}
.ri-answers {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin: 0;
}
.ri-answers > div {
  flex: 1 1 8rem;
  min-width: 0;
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
.ok .ri-yours {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.ri-yours dd.struck {
  text-decoration: line-through;
  text-decoration-thickness: 2px;
}
.ri-correct {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.why-box {
  margin: 0.6rem 0 0.2rem;
  padding: 0.6rem 0.75rem;
  border-radius: var(--radius-sm);
  background: var(--c-yellow-soft);
  border: 2px solid var(--c-yellow-line);
  color: var(--c-yellow-ink);
}
.why-title {
  margin: 0;
  font-weight: 900;
  text-transform: uppercase;
  font-size: 0.9rem;
}
.why-text {
  margin: 0.25rem 0 0;
  font-weight: 700;
}
.ri-expl {
  margin: 0.5rem 0 0;
  font-weight: 600;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
</style>
