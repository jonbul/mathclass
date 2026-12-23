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

<style scoped src="@/styles/switch.css"></style>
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
.switch-label {
  min-width: 0;
  overflow-wrap: anywhere;
}
</style>
