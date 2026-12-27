<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { LiveTopEntry } from '@/api/types'
import { medal } from '@/utils/live'
import LiveFace from './LiveFace.vue'

/** The first three places (shared places allowed). Nobody else is ever listed. */
defineProps<{ top: LiveTopEntry[]; more?: number | null; meId: number; big?: boolean }>()
const { t } = useI18n()
</script>

<template>
  <section class="top3" :class="{ big }" :aria-label="t('live.top')" data-testid="live-top">
    <h2 class="title">{{ t('live.top') }}</h2>
    <p v-if="!top.length" class="none">{{ t('live.topEmpty') }}</p>
    <ul v-else class="list">
      <li v-for="e in top" :key="e.id" class="entry" :class="[`p${e.position}`, { me: e.id === meId }]" :data-position="e.position">
        <span class="medal" aria-hidden="true">{{ medal(e.position) }}</span>
        <span class="sr-only">{{ t('live.place', { n: e.position }) }}:</span>
        <LiveFace :id="e.id" :name="e.name" :avatar="e.avatar" :size="big ? 'md' : 'sm'" />
        <strong class="name">{{ e.name }}<span v-if="e.id === meId" class="you"> · {{ t('live.you') }}</span></strong>
        <span class="score">{{ t('live.points', { n: e.score }, e.score) }}</span>
      </li>
    </ul>
    <p v-if="more" class="none">{{ t('live.topMore', { n: more }, more) }}</p>
  </section>
</template>

<style scoped>
.top3 {
  min-width: 0;
}
.title {
  margin: 0 0 0.4rem;
  font-size: 1.05rem;
}
.none {
  margin: 0.35rem 0 0;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.4rem;
}
.entry {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.4rem 0.8rem 0.4rem 0.5rem;
  border: 2px solid var(--c-line);
  border-radius: 14px;
  background: var(--c-card);
  min-width: 0;
}
.entry.p1 {
  border-color: var(--c-yellow);
}
.entry.me {
  background: var(--c-primary-soft);
}
.medal {
  flex: none;
  font-size: 1.5rem;
}
.name {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}
.you {
  color: var(--c-ink-soft);
}
.score {
  flex: none;
  font-family: var(--font-num);
  font-weight: 900;
}
@media (min-width: 760px) {
  .big .title {
    font-size: clamp(1.4rem, 2vw, 2.2rem);
  }
  .big .entry {
    font-size: clamp(1.3rem, 2vw, 2.2rem);
    padding: 0.6rem 1.1rem 0.6rem 0.8rem;
  }
  .big .medal {
    font-size: 1.4em;
  }
}
</style>
