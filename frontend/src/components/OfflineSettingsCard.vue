<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useOfflineStore } from '@/stores/offline'

/**
 * Profile → "Offline practice" (cycle 41): keep an offline pack on this device or not (to save
 * storage). The choice is per device; turning it off deletes the pack (played sessions still sync).
 */
const { t } = useI18n()
const offline = useOfflineStore()
const busy = ref(false)
const saved = ref(false)

async function toggle(e: Event) {
  const on = (e.target as HTMLInputElement).checked
  busy.value = true
  saved.value = false
  try {
    await offline.setEnabled(on)
    saved.value = true
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <section class="card offline-card" aria-labelledby="po-title" data-testid="offline-settings">
    <h2 id="po-title">{{ t('offline.settingsTitle') }}</h2>
    <label class="switch-row">
      <input
        type="checkbox"
        role="switch"
        class="switch"
        :checked="offline.enabled"
        :disabled="busy"
        aria-describedby="po-hint po-count"
        data-testid="offline-toggle"
        @change="toggle"
      />
      <span class="switch-label">{{ t('offline.settingsSwitch') }}</span>
    </label>
    <p id="po-hint" class="muted small">{{ t('offline.settingsHint') }}</p>
    <p id="po-count" class="small count" data-testid="offline-count">
      <template v-if="offline.enabled && offline.downloading">{{ t('offline.settingsDownloading') }}</template>
      <template v-else-if="offline.enabled">{{ t('offline.settingsCount', { n: offline.sessionsLeft }, offline.sessionsLeft) }}</template>
    </p>
    <p v-if="offline.pending" class="small">{{ t('offline.pending', { n: offline.pending }, offline.pending) }}</p>
    <p v-if="saved" class="saved" role="status">{{ t('profile.saved') }}</p>
  </section>
</template>

<style scoped>
.offline-card h2 {
  margin: 0;
}
.small {
  font-size: 0.92rem;
  margin: 0.35rem 0 0;
}
.muted {
  color: var(--c-muted);
  font-weight: 600;
}
.count {
  font-weight: 800;
}
.count:empty {
  display: none;
}
.switch-row {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  margin-top: 0.5rem;
  min-height: 44px;
  cursor: pointer;
  font-weight: 800;
}
.switch-label {
  min-width: 0;
  overflow-wrap: anywhere;
}
.switch {
  appearance: none;
  flex: none;
  width: 52px;
  height: 30px;
  border-radius: 999px;
  background: var(--c-locked);
  position: relative;
  margin: 0;
  cursor: pointer;
  transition: background 0.2s ease;
}
.switch::after {
  content: '';
  position: absolute;
  top: 3px;
  left: 3px;
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background: #fff;
  box-shadow: 0 2px 4px rgba(var(--shadow-rgb), 0.25);
  transition: transform 0.2s ease;
}
.switch:checked {
  background: var(--c-green);
}
.switch:checked::after {
  transform: translateX(22px);
}
.switch:disabled {
  opacity: 0.6;
}
.switch:focus-visible {
  box-shadow: var(--focus);
}
.saved {
  color: var(--c-success);
  font-weight: 800;
  margin: 0.35rem 0 0;
}
@media (prefers-reduced-motion: reduce) {
  .switch,
  .switch::after {
    transition: none;
  }
}
</style>
