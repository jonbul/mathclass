<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import { onReconnect } from '@/offline/connectivity'
import type { MistakesOverview } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { dotsText, hiddenCount, showMistakesCard, topicKey, topicName, topTopics } from '@/utils/mistakes'

/**
 * "Fix my mistakes" card on the Learn page (cycle 16): how many topics are open and the top 3,
 * with a link to /mistakes. Shown only when there is something to fix; any load error (or an API
 * without the feature) simply leaves it out — it is an invitation, not an alarm.
 */
const { t } = useI18n()
const { l } = useL10n()

const data = ref<MistakesOverview | null>(null)
const visible = computed(() => showMistakesCard(data.value))
const top = computed(() => topTopics(data.value?.topics ?? []))
const open = computed(() => Math.max(data.value?.open_count ?? 0, data.value?.topics.length ?? 0))
const more = computed(() => hiddenCount(open.value, top.value.length))

let failed = false
async function load() {
  failed = false
  try {
    data.value = await api.mistakes()
  } catch {
    failed = true
    data.value = null
  }
}
onMounted(load)
// loaded with no connection: try again when it is back
onBeforeUnmount(
  onReconnect(() => {
    if (failed) load()
  }),
)
defineExpose({ load })
</script>

<template>
  <section v-if="visible && data" class="mcard card" aria-labelledby="mistakes-card-title" data-testid="mistakes-card">
    <div class="mc-icon" aria-hidden="true">🐞</div>
    <div class="mc-body">
      <p class="mc-kicker">{{ t('mistakes.cardKicker') }}</p>
      <h2 id="mistakes-card-title" class="mc-title" data-testid="mistakes-card-count">
        {{ t('mistakes.cardTitle', { n: open }, open) }}
      </h2>
      <p class="mc-text">{{ t('mistakes.cardText') }}</p>
      <ul class="mc-topics">
        <li v-for="tp in top" :key="topicKey(tp)" data-testid="mistakes-card-topic">
          <span class="mc-dots" aria-hidden="true">{{ dotsText(tp.fixed_progress, tp.fixed_target) }}</span>
          {{ topicName(tp, l) }}
        </li>
        <li v-if="more" class="mc-more" data-testid="mistakes-card-more">{{ t('mistakes.cardMore', { n: more }) }}</li>
      </ul>
      <RouterLink :to="{ name: 'mistakes' }" class="btn btn-green mc-btn" data-testid="mistakes-card-link">
        {{ t('mistakes.cardButton') }}
      </RouterLink>
    </div>
  </section>
</template>

<style scoped>
.mcard {
  display: flex;
  gap: 0.9rem;
  align-items: flex-start;
  margin: 0 auto 1.5rem;
  max-width: 640px;
  padding: 1rem 1.1rem;
  border: 3px solid var(--c-green-line);
  background:
    radial-gradient(120% 90% at 100% 0%, var(--c-green-soft) 0%, transparent 60%),
    var(--c-card);
  animation: bounce-in 0.3s ease both;
  overflow: hidden;
}
.mc-icon {
  flex: none;
  width: 3.2rem;
  height: 3.2rem;
  display: grid;
  place-items: center;
  font-size: 2rem;
  border-radius: 50%;
  background: var(--c-green-soft);
}
.mc-body {
  flex: 1;
  min-width: 0;
}
.mc-kicker {
  margin: 0;
  font-weight: 900;
  font-size: 0.8rem;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--c-green-ink);
}
.mc-title {
  margin: 0.15rem 0 0.25rem;
  font-size: clamp(1.15rem, 5vw, 1.4rem);
  overflow-wrap: anywhere;
}
.mc-text {
  margin: 0 0 0.5rem;
  font-weight: 700;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
.mc-topics {
  list-style: none;
  margin: 0 0 0.7rem;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.35rem;
}
.mc-topics li {
  max-width: 100%;
  font-size: 0.85rem;
  font-weight: 800;
  padding: 0.2rem 0.65rem;
  border-radius: 999px;
  background: var(--c-surface-2, var(--c-primary-soft));
  color: var(--c-ink);
  overflow-wrap: anywhere;
}
.mc-dots {
  color: var(--c-green-ink);
  letter-spacing: 0.05em;
  margin-right: 0.15rem;
}
.mc-topics .mc-more {
  background: transparent;
  color: var(--c-muted);
}
.mc-btn {
  max-width: 100%;
}
</style>
