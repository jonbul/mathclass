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
import ReviewItems from '@/components/play/ReviewItems.vue'

/**
 * The review after an offline sync (cycle 41): for each credited session, its score, stars and XP
 * and every question — right or wrong, the player's answer and the correct one, the explanation
 * and the "Why?" diagnosis (GET /sessions/{session_id}/review of the practice session it became).
 */
const { t } = useI18n()
const { l } = useL10n()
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
      <ReviewItems v-else-if="b.items" :items="b.items" graded />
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
</style>
