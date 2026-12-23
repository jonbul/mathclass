<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import { useOfflineStore } from '@/stores/offline'
import { ANDROID_APK_URL, moveNoticeClosed, moveNoticeOpen } from '@/utils/native'
import ToastClose from './ToastClose.vue'

/**
 * Cycle 47: the old Android app (it opens the old address) asks to move to the new one. Only at the
 * top of these pages, in the flow of the page: never over a question. Closing it lasts one visit.
 */
const PAGES = ['home', 'login', 'learn', 'profile']
const STEPS = ['step1', 'step2', 'step3', 'step4'] as const
const { t } = useI18n()
const route = useRoute()
const offline = useOfflineStore()
const show = computed(() => moveNoticeOpen() && PAGES.includes(String(route.name)))
</script>

<template>
  <section v-if="show" class="card move" aria-labelledby="move-title" data-testid="move-app-notice">
    <div class="head">
      <h2 id="move-title">{{ t('android.move.title') }}</h2>
      <ToastClose :label="t('common.close')" data-testid="move-app-close" @click="moveNoticeClosed = true" />
    </div>
    <p v-if="offline.pending" class="pending" data-testid="move-app-pending">
      {{ t('android.move.pending', { n: offline.pending }, offline.pending) }}
    </p>
    <p>{{ t('android.move.text') }}</p>
    <ol>
      <li v-for="s in STEPS" :key="s">{{ t(`android.move.${s}`) }}</li>
    </ol>
    <a :href="ANDROID_APK_URL" class="btn" rel="noopener" data-testid="move-app-download">{{ t('android.move.download') }}</a>
  </section>
</template>

<style scoped>
.move {
  display: grid;
  gap: 0.6rem;
  justify-items: start;
  max-width: 640px;
  margin: 0 auto 1.5rem;
  border: 3px solid var(--c-primary);
  overflow-wrap: anywhere;
}
.head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.5rem;
  width: 100%;
}
.move h2 {
  margin: 0;
  font-size: 1.2rem;
}
.move p,
.move ol {
  margin: 0;
}
.move ol {
  padding-left: 1.4rem;
}
.pending {
  padding: 0.6rem 0.8rem;
  border: 2px solid var(--c-red-line);
  border-radius: 14px;
  background: var(--c-red-soft);
  color: var(--c-red-ink);
  font-weight: 700;
}
</style>
