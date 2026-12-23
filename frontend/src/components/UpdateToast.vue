<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { applyUpdate, dismissUpdate, updateReady } from '@/pwa/register'
import ToastClose from './ToastClose.vue'

/** "New version available — Reload" (cycle 18). Never reloads by itself. */
const { t } = useI18n()
</script>

<template>
  <div class="update-wrap" aria-live="polite">
    <Transition name="update">
      <div v-if="updateReady" class="update-toast" role="status" data-testid="update-toast">
        <span class="msg">{{ t('pwa.updateAvailable') }}</span>
        <button type="button" class="btn btn-yellow reload" data-testid="update-reload" @click="applyUpdate">{{ t('pwa.updateReload') }}</button>
        <ToastClose class="later" :label="t('pwa.updateLater')" data-testid="update-later" @click="dismissUpdate" />
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.update-wrap {
  position: fixed;
  left: 0;
  right: 0;
  bottom: calc(1rem + env(safe-area-inset-bottom));
  display: flex;
  justify-content: center;
  pointer-events: none;
  z-index: 40;
  padding: 0 0.75rem;
}
/* Above the bottom tab bar on small screens. */
@media (max-width: 759px) {
  .update-wrap {
    bottom: calc(4.75rem + env(safe-area-inset-bottom));
  }
}
.update-toast {
  pointer-events: auto;
  display: flex;
  align-items: center;
  gap: 0.6rem;
  max-width: 30rem;
  background: var(--c-ink);
  color: var(--c-card);
  padding: 0.45rem 0.45rem 0.45rem 1rem;
  border-radius: 16px;
  font-weight: 800;
  box-shadow: 0 10px 30px rgba(var(--shadow-rgb), 0.3);
}
.msg {
  flex: 1;
  min-width: 0;
}
.reload {
  min-height: 44px;
  padding: 0.4rem 1rem;
  font-size: 1rem;
  white-space: nowrap;
}
.update-enter-active,
.update-leave-active {
  transition: all 0.25s ease;
}
.update-enter-from,
.update-leave-to {
  opacity: 0;
  transform: translateY(20px);
}
@media (prefers-reduced-motion: reduce) {
  .update-enter-active,
  .update-leave-active {
    transition: none;
  }
}
</style>
