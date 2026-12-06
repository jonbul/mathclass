<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { ANDROID_APK_URL, isNativeApp } from '@/utils/native'

defineProps<{ variant?: 'footer' | 'button' }>()
const { t } = useI18n()
/** Hidden inside the Android app itself. */
const show = !isNativeApp()
</script>

<template>
  <a
    v-if="show"
    :href="ANDROID_APK_URL"
    class="android-link"
    :class="variant === 'button' ? 'btn btn-ghost' : 'footer-link'"
    rel="noopener"
    data-testid="android-app-link"
  >
    <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
      <g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <rect x="6" y="2.5" width="12" height="19" rx="2.5" />
        <path d="M10.5 18.5h3M12 7v6.5M9.5 11l2.5 2.5 2.5-2.5" />
      </g>
    </svg>
    <span>{{ t('android.getApp') }}</span>
  </a>
</template>

<style scoped>
.android-link {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  min-height: 44px;
}
.footer-link {
  padding: 0 0.5rem;
  font-weight: 800;
  color: var(--c-primary-dark);
}
</style>
