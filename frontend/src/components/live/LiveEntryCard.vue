<script setup lang="ts">
import { useI18n } from 'vue-i18n'

/** The way into Live Match, on Home and beside the duels. */
const { t } = useI18n()
</script>

<template>
  <RouterLink to="/live" class="card live-card" data-testid="live-card">
    <span class="live-icon" aria-hidden="true">🎯</span>
    <span class="live-text">
      <strong>{{ t('live.title') }}</strong>
      <span class="live-hint">{{ t('live.cardHint') }}</span>
    </span>
    <span class="chev" aria-hidden="true">›</span>
  </RouterLink>
</template>

<style scoped>
.live-card {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.9rem 1rem;
  text-decoration: none;
  color: var(--c-ink);
  min-width: 0;
}
.live-card:hover {
  border-color: var(--c-primary);
}
.live-icon {
  font-size: 1.8rem;
  flex: none;
}
.live-text {
  display: grid;
  flex: 1;
  min-width: 0;
}
.live-text strong {
  font-size: 1.1rem;
  font-weight: 900;
}
.live-hint {
  color: var(--c-ink-soft);
  font-size: 0.9rem;
  font-weight: 600;
  overflow-wrap: anywhere;
}
.chev {
  font-size: 1.6rem;
  font-weight: 900;
  color: var(--c-primary-dark);
}
</style>
