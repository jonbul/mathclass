<script setup lang="ts">
/** History tab: the finished cycles timeline (unchanged from before cycle 23). */
import { useI18n } from 'vue-i18n'
import type { HistoryEntry } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { formatDateTime } from '@/utils/format'

defineProps<{ history: HistoryEntry[] }>()

const { t } = useI18n()
const { locale } = useL10n()
</script>

<template>
  <section aria-labelledby="hi-h" class="block">
    <h2 id="hi-h">{{ t('claude.history') }}</h2>
    <ol v-if="history.length" class="timeline">
      <li v-for="(h, i) in history" :key="`${h.cycle}-${h.commit}-${i}`" class="tl-item">
        <span class="tl-dot" aria-hidden="true">{{ h.cycle }}</span>
        <div class="card tl-card">
          <p class="tl-kicker">
            {{ t('claude.cycle', { n: h.cycle }) }} ·
            {{ t('claude.merged', { date: formatDateTime(h.merged_at, locale) }) }}
          </p>
          <h3>{{ h.title }}</h3>
          <p v-if="h.summary" class="tl-summary">{{ h.summary }}</p>
          <p class="tl-meta">
            <code v-if="h.branch">{{ h.branch }}</code>
            <code v-if="h.commit">{{ h.commit.slice(0, 10) }}</code>
            <span class="pill">{{ t('claude.qaRounds', { n: h.qa_rounds ?? 0 }) }}</span>
          </p>
        </div>
      </li>
    </ol>
    <p v-else class="card muted">{{ t('claude.noHistory') }}</p>
  </section>
</template>

<style scoped>
.block h2 {
  margin-bottom: 0.75rem;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
code {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  background: var(--c-surface-2);
  border-radius: 6px;
  padding: 0.05rem 0.4rem;
  font-size: 0.88em;
  word-break: break-all;
}
.timeline {
  list-style: none;
  padding: 0 0 0 1.4rem;
  margin: 0;
  position: relative;
  display: grid;
  gap: 1rem;
}
.timeline::before {
  content: '';
  position: absolute;
  left: 1.4rem;
  top: 0.5rem;
  bottom: 0.5rem;
  width: 4px;
  margin-left: -2px;
  background: linear-gradient(var(--c-primary), var(--c-pink));
  border-radius: 4px;
}
.tl-item {
  position: relative;
  padding-left: 1.6rem;
}
.tl-dot {
  position: absolute;
  left: 0;
  top: 0.9rem;
  transform: translateX(-50%);
  width: 34px;
  height: 34px;
  border-radius: 50%;
  background: var(--c-card);
  border: 4px solid var(--c-primary);
  display: grid;
  place-items: center;
  font-weight: 900;
  font-size: 0.85rem;
  color: var(--c-primary-dark);
}
.tl-card {
  padding: 1rem;
}
.tl-kicker {
  margin: 0;
  font-size: 0.82rem;
  font-weight: 800;
  color: var(--c-muted);
}
.tl-card h3 {
  margin: 0.2rem 0 0.3rem;
}
.tl-summary {
  color: var(--c-ink-soft);
  white-space: pre-line;
}
.tl-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
  margin: 0;
  align-items: center;
}
</style>
