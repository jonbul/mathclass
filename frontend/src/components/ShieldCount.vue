<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { MAX_SHIELDS } from '@/utils/weeklyGoal'

/**
 * Streak shields held, "🛡 x N" (cycle 36), next to the streak. Screen readers hear
 * "2 streak shields"; the tooltip explains what a shield does. Hidden at 0 unless `showZero`.
 */
const props = withDefaults(defineProps<{ n: number; showZero?: boolean }>(), { showZero: false })
const { t } = useI18n()
const count = computed(() => Math.max(0, Math.min(MAX_SHIELDS, Math.floor(Number(props.n) || 0))))
</script>

<template>
  <span v-if="count > 0 || showZero" class="shields" :class="{ none: count === 0 }" :title="t('goals.shieldHelp')" data-testid="shield-count" :data-n="count">
    <span aria-hidden="true">{{ t('goals.shieldsShort', { n: count }) }}</span>
    <span class="sr-only">{{ t('goals.shieldsLabel', { n: count }, count) }}</span>
  </span>
</template>

<style scoped>
.shields {
  display: inline-flex;
  align-items: center;
  padding: 0.1rem 0.55rem;
  border-radius: 999px;
  background: var(--c-teal-soft);
  color: var(--c-teal-ink);
  font-weight: 800;
  font-size: 0.9rem;
  white-space: nowrap;
  font-family: var(--font-num);
}
.shields.none {
  /* dimmed but readable: ink-soft on locked-soft is ≥ 4.5:1 in both themes (locked-ink was 4.36) */
  background: var(--c-locked-soft);
  color: var(--c-ink-soft);
}
</style>
