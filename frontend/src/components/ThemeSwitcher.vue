<script setup lang="ts">
import { computed, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { useHeaderMenu } from '@/composables/useHeaderMenu'
import { useAuthStore } from '@/stores/auth'
import { THEME_PREFS, resolvedTheme, themePref, type ThemePref } from '@/utils/theme'

/**
 * Colour theme switcher (System / Light / Dark).
 * `menu` (header): a compact button + menu, same keyboard model as the language switcher.
 * `radios` (profile): a visible radio group.
 */
const props = withDefaults(defineProps<{ variant?: 'menu' | 'radios' }>(), { variant: 'menu' })

const { t } = useI18n()
const auth = useAuthStore()
const uid = useId()
const menuId = `theme-menu-${uid}`

const current = computed(() => themePref.value)
/** Icon of the toggle: what is shown now (sun / moon), with an "A" badge when following the device. */
const shown = computed(() => resolvedTheme.value)
const { open, closeMenu, toggle, onMenuKey, onToggleKey } = useHeaderMenu(() => THEME_PREFS.indexOf(current.value))

function choose(p: ThemePref, refocus = true) {
  if (props.variant === 'menu') closeMenu(refocus)
  if (p !== current.value) auth.setTheme(p)
}

function onRadio(e: Event) {
  const v = (e.target as HTMLInputElement).value as ThemePref
  choose(v, false)
}
</script>

<template>
  <div v-if="variant === 'menu'" ref="menuRoot" class="theme">
    <button
      ref="menuButton"
      type="button"
      class="theme-toggle"
      aria-haspopup="menu"
      :aria-expanded="open"
      :aria-controls="menuId"
      :title="t('theme.label')"
      data-testid="theme-toggle"
      @click="toggle"
      @keydown="onToggleKey"
    >
      <svg class="t-icon" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
        <g v-if="shown === 'dark'" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linejoin="round">
          <path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z" fill="currentColor" fill-opacity="0.25" />
        </g>
        <g v-else fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round">
          <circle cx="12" cy="12" r="4.2" fill="currentColor" fill-opacity="0.25" />
          <path d="M12 2.5v2.2M12 19.3v2.2M2.5 12h2.2M19.3 12h2.2M5.3 5.3l1.6 1.6M17.1 17.1l1.6 1.6M18.7 5.3l-1.6 1.6M6.9 17.1l-1.6 1.6" />
        </g>
      </svg>
      <span v-if="current === 'system'" class="auto-dot" aria-hidden="true">A</span>
      <span class="sr-only">{{ t('theme.label') }}: {{ t(`theme.${current}`) }}</span>
    </button>
    <ul v-if="open" :id="menuId" class="theme-menu" role="menu" :aria-label="t('theme.label')" @keydown="onMenuKey">
      <li v-for="p in THEME_PREFS" :key="p" role="none">
        <button
          type="button"
          role="menuitemradio"
          class="theme-item"
          :class="{ active: current === p }"
          :aria-checked="current === p"
          :data-theme-pref="p"
          tabindex="-1"
          @click="choose(p)"
        >
          <span class="swatch" :class="`sw-${p}`" aria-hidden="true" />
          <span class="item-name">{{ t(`theme.${p}`) }}</span>
          <svg v-if="current === p" class="check" viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
            <path d="M5 12.5l4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        </button>
      </li>
    </ul>
  </div>

  <fieldset v-else class="theme-radios">
    <legend class="sr-only">{{ t('theme.label') }}</legend>
    <label v-for="p in THEME_PREFS" :key="p" class="theme-radio" :class="{ active: current === p }">
      <input type="radio" :name="`theme-${uid}`" :value="p" :checked="current === p" @change="onRadio" />
      <span class="swatch big" :class="`sw-${p}`" aria-hidden="true" />
      <span class="radio-name">{{ t(`theme.${p}`) }}</span>
    </label>
  </fieldset>
</template>

<style scoped src="@/styles/header-menu.css"></style>
<style scoped>
.theme-toggle {
  position: relative;
  display: inline-grid;
  place-items: center;
  width: 44px;
  padding: 0;
  color: var(--c-on-header);
}
.auto-dot {
  position: absolute;
  right: 3px;
  bottom: 3px;
  width: 15px;
  height: 15px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  background: var(--c-yellow);
  color: #1d1640;
  font-size: 0.6rem;
  font-weight: 900;
  line-height: 1;
}
.theme-menu {
  border: 1px solid var(--c-line);
}

/* Little previews: a sun-lit page, a night page, and half of each. */
.swatch {
  flex: none;
  width: 26px;
  height: 26px;
  border-radius: 8px;
  border: 2px solid var(--c-line-strong);
}
.sw-light {
  background: linear-gradient(135deg, #ffffff 0 55%, #ffc61a 55% 100%);
}
.sw-dark {
  background: linear-gradient(135deg, #1d1a3b 0 55%, #6448f7 55% 100%);
}
.sw-system {
  background: linear-gradient(135deg, #ffffff 0 50%, #1d1a3b 50% 100%);
}

.theme-radios {
  border: 0;
  margin: 0.5rem 0 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.5rem;
}
.theme-radio {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.35rem;
  min-height: 44px;
  padding: 0.7rem 0.4rem;
  border: 2px solid var(--c-line);
  border-radius: var(--radius-sm);
  background: var(--c-surface-2);
  font-weight: 800;
  cursor: pointer;
  text-align: center;
}
.theme-radio.active {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
}
.theme-radio input {
  position: absolute;
  opacity: 0;
  inset: 0;
  margin: 0;
  cursor: pointer;
}
.theme-radio:has(input:focus-visible) {
  box-shadow: var(--focus);
}
.swatch.big {
  width: 40px;
  height: 40px;
  border-radius: 12px;
}
.radio-name {
  font-size: 0.95rem;
  overflow-wrap: anywhere;
}
</style>
