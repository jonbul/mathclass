<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useBadgesStore } from '@/stores/badges'
import { useL10n } from '@/composables/useL10n'
import { formatDate } from '@/utils/format'
import BadgeIcon from '@/components/BadgeIcon.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'

const { t } = useI18n()
const { l, locale } = useL10n()
const store = useBadgesStore()
const loading = ref(!store.loaded)
const error = ref<unknown>(null)

async function load() {
  loading.value = true
  error.value = null
  try {
    await store.load(true)
  } catch (e) {
    error.value = e
  } finally {
    loading.value = false
  }
}
onMounted(load)

const list = computed(() => store.badges)
</script>

<template>
  <div class="badges-page">
    <header class="head">
      <h1>{{ t('badges.title') }}</h1>
      <p class="muted">{{ t('badges.subtitle') }}</p>
      <p v-if="store.loaded" class="count">
        <span class="count-icon" aria-hidden="true">🏅</span>
        {{ t('badges.earnedCount', { n: store.earnedCount, total: store.total }) }}
      </p>
    </header>

    <div v-if="loading && !store.loaded" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <ErrorAlert v-else-if="error && !store.loaded" :error="error" retry @retry="load" />
    <p v-else-if="store.loaded && !list.length" class="card empty">{{ t('badges.empty') }}</p>

    <ul v-if="list.length" class="grid">
      <li
        v-for="b in list"
        :key="b.key"
        class="badge card"
        :class="b.earned_at ? 'earned' : 'locked'"
        :data-key="b.key"
      >
        <BadgeIcon :icon="b.icon" :badge-key="b.key" :category="b.category" :earned="!!b.earned_at" :size="72" />
        <div class="info">
          <h2 class="b-title">{{ l(b.title) }}</h2>
          <p class="b-desc">{{ l(b.description) }}</p>
          <p v-if="b.earned_at" class="b-date">
            <span class="sr-only">{{ t('badges.earned') }}. </span>{{ t('badges.earnedOn', { date: formatDate(b.earned_at, locale) }) }}
          </p>
          <template v-else>
            <p class="b-locked"><span aria-hidden="true">🔒 </span>{{ t('badges.locked') }}</p>
            <div v-if="b.progress && b.progress.target > 0" class="b-progress">
              <progress
                :value="Math.min(b.progress.current, b.progress.target)"
                :max="b.progress.target"
                :aria-label="t('badges.progressLabel', { title: l(b.title), current: Math.min(b.progress.current, b.progress.target), target: b.progress.target })"
              />
              <span class="b-prog-text" aria-hidden="true">
                {{ t('badges.progress', { current: Math.min(b.progress.current, b.progress.target), target: b.progress.target }) }}
              </span>
            </div>
          </template>
        </div>
      </li>
    </ul>
  </div>
</template>

<style scoped>
.badges-page {
  max-width: 960px;
  margin: 0 auto;
  display: grid;
  gap: 1rem;
}
.head h1 {
  margin-bottom: 0.25rem;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.count {
  margin: 0.5rem 0 0;
  font-weight: 800;
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
.count-icon {
  font-size: 1.3rem;
}
.empty {
  text-align: center;
}
.grid {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: 1fr;
  gap: 0.75rem;
}
.badge {
  display: flex;
  gap: 0.9rem;
  align-items: flex-start;
  padding: 1rem;
  min-width: 0;
}
.badge.earned {
  border: 2px solid var(--c-yellow-line);
  background: linear-gradient(160deg, var(--c-yellow-soft), var(--c-card) 70%);
}
.badge.earned:hover :deep(.badge-icon) {
  transform: rotate(-6deg) scale(1.05);
}
.badge.locked {
  background: var(--c-surface-2);
  color: var(--c-ink-soft);
}
.info {
  min-width: 0;
  flex: 1;
}
.b-title {
  font-size: 1.05rem;
  margin: 0 0 0.15rem;
  overflow-wrap: anywhere;
}
.b-desc {
  margin: 0 0 0.35rem;
  font-size: 0.95rem;
  overflow-wrap: anywhere;
}
.b-date {
  margin: 0;
  font-weight: 800;
  font-size: 0.88rem;
  color: var(--c-yellow-ink);
}
.b-locked {
  margin: 0 0 0.3rem;
  font-weight: 800;
  font-size: 0.85rem;
  color: var(--c-muted);
}
.b-progress {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
progress {
  appearance: none;
  flex: 1;
  min-width: 0;
  height: 12px;
  border: 0;
  border-radius: 999px;
  background: var(--c-line);
  overflow: hidden;
}
progress::-webkit-progress-bar {
  background: var(--c-line);
  border-radius: 999px;
}
progress::-webkit-progress-value {
  background: linear-gradient(90deg, var(--c-teal), var(--c-primary));
  border-radius: 999px;
}
progress::-moz-progress-bar {
  background: linear-gradient(90deg, var(--c-teal), var(--c-primary));
  border-radius: 999px;
}
.b-prog-text {
  font-family: var(--font-num);
  font-weight: 800;
  font-size: 0.85rem;
  white-space: nowrap;
}
@media (min-width: 600px) {
  .grid {
    grid-template-columns: repeat(2, 1fr);
  }
}
@media (min-width: 900px) {
  .grid {
    grid-template-columns: repeat(3, 1fr);
  }
}
</style>
