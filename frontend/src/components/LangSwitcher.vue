<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { LOCALES, type Locale } from '@/api/types'
import { useAuthStore } from '@/stores/auth'

const { t, locale } = useI18n()
const auth = useAuthStore()

// Language names are always shown in their own language.
const NAMES: Record<Locale, string> = { eu: 'Euskara', es: 'Español', en: 'English' }
const current = computed(() => locale.value as Locale)

function choose(l: Locale) {
  if (l !== current.value) auth.setLocale(l)
}
</script>

<template>
  <div class="lang" role="group" :aria-label="t('lang.label')">
    <button
      v-for="l in LOCALES"
      :key="l"
      type="button"
      class="lang-btn"
      :class="{ active: current === l }"
      :aria-pressed="current === l"
      :lang="l"
      :title="NAMES[l]"
      @click="choose(l)"
    >
      <span aria-hidden="true">{{ l.toUpperCase() }}</span>
      <span class="sr-only">{{ NAMES[l] }}</span>
    </button>
  </div>
</template>

<style scoped>
.lang {
  display: inline-flex;
  background: rgba(255, 255, 255, 0.18);
  border-radius: 999px;
  padding: 3px;
  gap: 2px;
}
.lang-btn {
  min-width: 44px;
  min-height: 40px;
  border: 0;
  border-radius: 999px;
  background: transparent;
  color: #fff;
  font: inherit;
  font-weight: 800;
  font-size: 0.9rem;
  cursor: pointer;
  transition: background 0.15s ease;
}
.lang-btn:hover {
  background: rgba(255, 255, 255, 0.16);
}
.lang-btn.active {
  background: #fff;
  color: var(--c-primary-dark);
}
.lang-btn:focus-visible {
  box-shadow: 0 0 0 3px var(--c-yellow);
}
</style>
