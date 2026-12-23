<script setup lang="ts">
import { computed, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { LOCALES, type Locale } from '@/api/types'
import { useHeaderMenu } from '@/composables/useHeaderMenu'
import { useAuthStore } from '@/stores/auth'

const { t, locale } = useI18n()
const auth = useAuthStore()

// Language names are always shown in their own language.
const NAMES: Record<Locale, string> = { eu: 'Euskara', es: 'Español', ca: 'Català', gl: 'Galego', en: 'English' }
const current = computed(() => locale.value as Locale)

const menuId = `lang-menu-${useId()}`
const { open, closeMenu, toggle, onMenuKey, onToggleKey } = useHeaderMenu(() => LOCALES.indexOf(current.value))

function choose(l: Locale) {
  closeMenu(true)
  if (l !== current.value) auth.setLocale(l)
}
</script>

<template>
  <div ref="menuRoot" class="lang">
    <button
      ref="menuButton"
      type="button"
      class="lang-toggle"
      aria-haspopup="menu"
      :aria-expanded="open"
      :aria-controls="menuId"
      :title="t('lang.label')"
      @click="toggle"
      @keydown="onToggleKey"
    >
      <svg class="globe" viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
        <circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="2" />
        <path d="M3 12h18M12 3c3 3.2 3 14.8 0 18M12 3c-3 3.2-3 14.8 0 18" fill="none" stroke="currentColor" stroke-width="2" />
      </svg>
      <span class="code" aria-hidden="true">{{ current.toUpperCase() }}</span>
      <span class="sr-only">{{ t('lang.label') }}: {{ NAMES[current] }}</span>
      <svg class="chev" :class="{ up: open }" viewBox="0 0 24 24" width="14" height="14" aria-hidden="true">
        <path d="M6 9l6 6 6-6" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </button>
    <ul v-if="open" :id="menuId" class="lang-menu" role="menu" :aria-label="t('lang.label')" @keydown="onMenuKey">
      <li v-for="l in LOCALES" :key="l" role="none">
        <button
          type="button"
          role="menuitemradio"
          class="lang-item"
          :class="{ active: current === l }"
          :aria-checked="current === l"
          :lang="l"
          tabindex="-1"
          @click="choose(l)"
        >
          <span class="item-code" aria-hidden="true">{{ l.toUpperCase() }}</span>
          <span class="item-name">{{ NAMES[l] }}</span>
          <svg v-if="current === l" class="check" viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
            <path d="M5 12.5l4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        </button>
      </li>
    </ul>
  </div>
</template>

<style scoped src="@/styles/header-menu.css"></style>
<style scoped>
.lang-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding: 0 0.7rem;
  color: #fff;
  font-weight: 800;
  font-size: 0.9rem;
}
.code {
  min-width: 1.6em;
  text-align: center;
}
.chev {
  transition: transform 0.15s ease;
}
.chev.up {
  transform: rotate(180deg);
}
@media (prefers-reduced-motion: reduce) {
  .chev {
    transition: none;
  }
}
.item-code {
  display: inline-flex;
  justify-content: center;
  min-width: 2.2rem;
  padding: 0.15rem 0;
  border-radius: 999px;
  background: var(--c-bg);
  font-size: 0.78rem;
  font-weight: 900;
  color: var(--c-ink-soft);
}
.lang-item.active .item-code {
  background: var(--c-primary);
  color: #fff;
}
</style>
