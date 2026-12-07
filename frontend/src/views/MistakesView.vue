<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { MistakesOverview } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { errorKey } from '@/utils/errors'
import { FIXED_TARGET, MISTAKES_SESSION_SIZE, MISTAKES_XP, hiddenCount, progressDots, toBugFixer, topicKey } from '@/utils/mistakes'
import ConfettiBurst from '@/components/ConfettiBurst.vue'

/**
 * `/mistakes` (cycle 16): the player's open mistake topics with their "fixed" progress (●○) and a
 * Start button; an empty list is a celebration.
 */
const { t } = useI18n()
const { l } = useL10n()

const data = ref<MistakesOverview | null>(null)
const loading = ref(true)
const error = ref<unknown>(null)

const topics = computed(() => data.value?.topics ?? [])
const target = computed(() => data.value?.fixed_target || FIXED_TARGET)
const more = computed(() => hiddenCount(data.value?.open_count ?? 0, topics.value.length))
const toBadge = computed(() => toBugFixer(data.value?.fixed_total ?? 0))

async function load() {
  loading.value = true
  error.value = null
  try {
    data.value = await api.mistakes()
  } catch (e) {
    error.value = e
  } finally {
    loading.value = false
  }
}
onMounted(load)
</script>

<template>
  <div class="mistakes">
    <header class="m-head">
      <p class="m-icon" aria-hidden="true">🐞</p>
      <h1>{{ t('mistakes.title') }}</h1>
      <p v-if="topics.length" class="intro">
        {{ t('mistakes.intro', { days: data?.window_days ?? 30, n: target }) }}
      </p>
    </header>

    <div v-if="loading && !data" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>

    <div v-else-if="error && !data" class="card center" data-testid="mistakes-error">
      <p role="alert" class="err-text">{{ t('mistakes.loadError') }} {{ t(errorKey(error)) }}</p>
      <button type="button" class="btn" @click="load">{{ t('common.retry') }}</button>
    </div>

    <section v-else-if="data && !topics.length" class="empty card" data-testid="mistakes-empty">
      <ConfettiBurst />
      <p class="empty-emoji" aria-hidden="true">🌟</p>
      <h2 class="empty-title">{{ t('mistakes.emptyTitle') }}</h2>
      <p class="empty-text">{{ t('mistakes.emptyText') }}</p>
      <p v-if="data.fixed_total" class="fixed-total" data-testid="mistakes-fixed-total">
        ✓ {{ t('mistakes.fixedTotal', { n: data.fixed_total }) }}
      </p>
      <RouterLink to="/learn" class="btn btn-lg btn-yellow">{{ t('results.backToMap') }}</RouterLink>
    </section>

    <template v-else-if="data">
      <div class="start card">
        <p class="start-hint" data-testid="mistakes-start-hint">
          {{ t('mistakes.startHint', { n: data.session_size || MISTAKES_SESSION_SIZE, xp: MISTAKES_XP }) }}
        </p>
        <RouterLink :to="{ name: 'mistakes-play' }" class="btn btn-lg btn-green start-btn" data-testid="mistakes-start">
          {{ t('mistakes.start') }}
        </RouterLink>
        <p v-if="data.fixed_total || toBadge" class="fixed-total" data-testid="mistakes-fixed-total">
          <span v-if="data.fixed_total">✓ {{ t('mistakes.fixedTotal', { n: data.fixed_total }) }}</span>
          <span v-if="toBadge && data.fixed_total" aria-hidden="true"> · </span>
          <span v-if="toBadge">{{ t('mistakes.badgeHint', { n: toBadge }) }}</span>
        </p>
      </div>

      <ul class="topics" data-testid="mistakes-list">
        <li v-for="tp in topics" :key="topicKey(tp)" class="topic card" data-testid="mistakes-topic">
          <div class="tp-text">
            <p class="tp-label">{{ l(tp.label) }}</p>
            <p class="tp-skill">{{ l(tp.skill_title) }}</p>
            <p class="tp-seen">{{ t('mistakes.seen', { n: tp.count }, tp.count) }}</p>
          </div>
          <div
            class="tp-progress"
            role="img"
            :aria-label="t('mistakes.progressLabel', { n: tp.fixed_progress, total: tp.fixed_target || target })"
            data-testid="mistakes-progress"
          >
            <span
              v-for="(on, di) in progressDots(tp.fixed_progress, tp.fixed_target || target)"
              :key="di"
              class="dot"
              :class="{ on }"
              aria-hidden="true"
            >{{ on ? '●' : '○' }}</span>
          </div>
        </li>
      </ul>
      <p v-if="more" class="more muted" data-testid="mistakes-more">{{ t('mistakes.more', { n: more }, more) }}</p>
    </template>
  </div>
</template>

<style scoped>
.mistakes {
  max-width: 640px;
  margin: 0 auto;
}
.m-head {
  text-align: center;
  margin-bottom: 1rem;
}
.m-icon {
  margin: 0;
  font-size: 2.6rem;
}
.m-head h1 {
  margin: 0.2rem 0 0.4rem;
  overflow-wrap: anywhere;
}
.intro {
  margin: 0 auto;
  max-width: 34rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.center {
  text-align: center;
}
.err-text {
  font-weight: 700;
}
.start {
  text-align: center;
  margin-bottom: 1rem;
  border: 3px solid var(--c-green-line);
}
.start-hint {
  margin: 0 0 0.6rem;
  font-weight: 800;
  color: var(--c-ink-soft);
}
.start-btn {
  max-width: 100%;
}
.fixed-total {
  margin: 0.7rem 0 0;
  font-weight: 800;
  color: var(--c-green-ink);
  overflow-wrap: anywhere;
}
.topics {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.6rem;
}
.topic {
  display: flex;
  align-items: center;
  gap: 0.8rem;
  padding: 0.8rem 1rem;
  animation: bounce-in 0.3s ease both;
}
.tp-text {
  flex: 1;
  min-width: 0;
}
.tp-label {
  margin: 0;
  font-weight: 900;
  font-size: 1.05rem;
  overflow-wrap: anywhere;
}
.tp-skill {
  margin: 0.1rem 0 0;
  font-weight: 700;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
.tp-seen {
  margin: 0.15rem 0 0;
  font-size: 0.85rem;
  font-weight: 700;
  color: var(--c-muted);
}
.tp-progress {
  flex: none;
  display: flex;
  gap: 0.2rem;
  font-size: 1.5rem;
  line-height: 1;
  color: var(--c-line-strong);
}
.dot.on {
  color: var(--c-green-ink);
}
.more {
  text-align: center;
  margin-top: 0.8rem;
}
.muted {
  color: var(--c-muted);
  font-weight: 700;
}
.empty {
  position: relative;
  overflow: hidden;
  text-align: center;
  padding: 1.5rem 1rem;
}
.empty-emoji {
  margin: 0;
  font-size: 3rem;
}
.empty-title {
  margin: 0.3rem 0;
  overflow-wrap: anywhere;
}
.empty-text {
  margin: 0 0 1rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.empty .fixed-total {
  margin: 0 0 1rem;
}
</style>
