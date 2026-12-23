<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { localeFailed } from '@/i18n'
import ToastClose from './ToastClose.vue'

/** "The language couldn't be downloaded" (cycle 42): the current language stays. Until closed or until a language is applied. */
const { t } = useI18n()
</script>

<template>
  <div class="lang-wrap" aria-live="polite">
    <div v-if="localeFailed" class="lang-toast" role="status" data-testid="lang-toast">
      <span class="lang-msg">{{ t('lang.failed') }}</span>
      <ToastClose :label="t('common.close')" data-testid="lang-toast-close" @click="localeFailed = false" />
    </div>
  </div>
</template>

<style scoped>
.lang-wrap {
  position: fixed;
  inset: calc(5rem + env(safe-area-inset-top)) 0.75rem auto;
  /* under the header (20): its open language menu must stay reachable to try again */
  z-index: 19;
  display: flex;
  justify-content: center;
  pointer-events: none;
}
.lang-toast {
  pointer-events: auto;
  display: flex;
  align-items: center;
  gap: 0.6rem;
  max-width: 30rem;
  padding: 0.45rem 0.45rem 0.45rem 1rem;
  border-radius: 16px;
  background: var(--c-ink);
  color: var(--c-card);
  font-weight: 800;
  box-shadow: 0 10px 30px rgba(var(--shadow-rgb), 0.3);
}
.lang-msg {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}
</style>
