<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { L10n } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import MathText from '@/components/MathText.vue'

/** "Why?": what probably went wrong (the diagnosis of a wrong answer). */
defineProps<{
  message: L10n
  /** The quieter version of the offline review (no icon). */
  plain?: boolean
}>()
const { t } = useI18n()
const { l, locale } = useL10n()
</script>

<template>
  <div class="why-box" :class="{ plain }">
    <p class="why-title"><span v-if="!plain" class="why-icon" aria-hidden="true">?</span> {{ t('practice.why') }}</p>
    <p class="why-text"><MathText :text="l(message)" :locale="locale" /></p>
  </div>
</template>

<style scoped>
.why-box {
  margin: 0.6rem 0 0.2rem;
  padding: 0.6rem 0.75rem;
  border-radius: var(--radius-sm);
  background: var(--c-yellow-soft);
  border: 2px solid var(--c-yellow-line);
  color: var(--c-yellow-ink);
  text-align: left;
}
.why-title {
  margin: 0;
  display: flex;
  align-items: center;
  gap: 0.4rem;
  font-weight: 900;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  font-size: 0.9rem;
}
.why-icon {
  display: inline-grid;
  place-items: center;
  width: 1.5rem;
  height: 1.5rem;
  border-radius: 50%;
  background: var(--c-yellow);
  color: var(--c-on-yellow);
  font-weight: 900;
}
.why-text {
  margin: 0.3rem 0 0;
  font-weight: 700;
  line-height: 1.45;
  overflow-wrap: anywhere;
}
.plain .why-title {
  display: block;
  letter-spacing: normal;
}
.plain .why-text {
  margin-top: 0.25rem;
  line-height: inherit;
  overflow-wrap: inherit;
}
</style>
