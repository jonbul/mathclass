<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { currentInstallMode, promptInstall } from '@/pwa/install'

/** Profile card (cycle 18): "Install app" when the browser offers it; the iOS Safari hint otherwise. */
const { t } = useI18n()
const mode = computed(() => currentInstallMode())
</script>

<template>
  <section v-if="mode !== 'none'" class="card install-card" aria-labelledby="pi-title" data-testid="install-card">
    <h2 id="pi-title">{{ t('pwa.installTitle') }}</h2>
    <p class="muted">{{ t('pwa.installText') }}</p>
    <button v-if="mode === 'prompt'" type="button" class="btn btn-ghost" data-testid="install-button" @click="promptInstall">
      <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
        <path d="M12 3v11M7.5 9.5 12 14l4.5-4.5M5 17v2.5h14V17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
      <span>{{ t('pwa.installButton') }}</span>
    </button>
    <p v-else class="ios-hint" data-testid="install-ios-hint">
      <svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true" focusable="false">
        <path d="M12 3v12M8 7l4-4 4 4M7 11H5.5v9.5h13V11H17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
      <span>{{ t('pwa.iosHint') }}</span>
    </p>
  </section>
</template>

<style scoped>
.install-card {
  display: grid;
  gap: 0.6rem;
  justify-items: start;
}
.install-card h2 {
  margin: 0;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.ios-hint {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin: 0;
  font-weight: 800;
  color: var(--c-primary-dark);
}
.ios-hint svg {
  flex: none;
}
</style>
