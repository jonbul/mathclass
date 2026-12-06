<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, useId, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { LOCALES, type Locale } from '@/api/types'
import { useAuthStore } from '@/stores/auth'

const { t, locale } = useI18n()
const auth = useAuthStore()

// Language names are always shown in their own language.
const NAMES: Record<Locale, string> = { eu: 'Euskara', es: 'Español', ca: 'Català', gl: 'Galego', en: 'English' }
const current = computed(() => locale.value as Locale)

const menuId = `lang-menu-${useId()}`
const open = ref(false)
const root = ref<HTMLElement | null>(null)
const toggleBtn = ref<HTMLButtonElement | null>(null)
/** Menu items in display order. */
function menuItems(): HTMLButtonElement[] {
  return Array.from(root.value?.querySelectorAll<HTMLButtonElement>('.lang-item') ?? [])
}

function focusItem(i: number) {
  const items = menuItems()
  const n = items.length
  if (n) items[((i % n) + n) % n]?.focus()
}

async function openMenu(focus: 'current' | 'first' | 'last' = 'current') {
  open.value = true
  await nextTick()
  const idx = focus === 'first' ? 0 : focus === 'last' ? LOCALES.length - 1 : LOCALES.indexOf(current.value)
  focusItem(Math.max(0, idx))
}

function closeMenu(refocus = false) {
  if (!open.value) return
  open.value = false
  if (refocus) toggleBtn.value?.focus()
}

function toggle() {
  if (open.value) closeMenu()
  else openMenu()
}

function choose(l: Locale) {
  closeMenu(true)
  if (l !== current.value) auth.setLocale(l)
}

function onMenuKey(e: KeyboardEvent) {
  const i = menuItems().indexOf(document.activeElement as HTMLButtonElement)
  switch (e.key) {
    case 'ArrowDown':
      e.preventDefault()
      focusItem(i + 1)
      break
    case 'ArrowUp':
      e.preventDefault()
      focusItem(i - 1)
      break
    case 'Home':
      e.preventDefault()
      focusItem(0)
      break
    case 'End':
      e.preventDefault()
      focusItem(LOCALES.length - 1)
      break
    case 'Escape':
      e.preventDefault()
      closeMenu(true)
      break
    case 'Tab':
      closeMenu()
      break
  }
}

function onToggleKey(e: KeyboardEvent) {
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
    e.preventDefault()
    openMenu(e.key === 'ArrowDown' ? 'current' : 'last')
  } else if (e.key === 'Escape') {
    closeMenu()
  }
}

// Close on any pointer press outside the switcher.
function onDocPointer(e: Event) {
  if (root.value && !root.value.contains(e.target as Node)) closeMenu()
}
watch(open, (isOpen) => {
  if (isOpen) document.addEventListener('pointerdown', onDocPointer)
  else document.removeEventListener('pointerdown', onDocPointer)
})
onBeforeUnmount(() => document.removeEventListener('pointerdown', onDocPointer))
</script>

<template>
  <div ref="root" class="lang">
    <button
      ref="toggleBtn"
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

<style scoped>
.lang {
  position: relative;
  display: inline-flex;
}
.lang-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  min-height: 44px;
  padding: 0 0.7rem;
  border: 0;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.18);
  color: #fff;
  font: inherit;
  font-weight: 800;
  font-size: 0.9rem;
  cursor: pointer;
  transition: background 0.15s ease;
}
.lang-toggle:hover,
.lang-toggle[aria-expanded='true'] {
  background: rgba(255, 255, 255, 0.3);
}
.lang-toggle:focus-visible {
  box-shadow: 0 0 0 3px var(--c-yellow);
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
.lang-menu {
  position: absolute;
  top: calc(100% + 6px);
  right: 0;
  z-index: 40;
  min-width: 11.5rem;
  margin: 0;
  padding: 0.35rem;
  list-style: none;
  background: var(--c-card);
  color: var(--c-ink);
  border-radius: var(--radius-sm);
  box-shadow: 0 10px 30px rgba(var(--shadow-rgb), 0.22), 0 2px 0 rgba(var(--shadow-rgb), 0.08);
  animation: pop 0.12s ease-out;
}
@keyframes pop {
  from {
    opacity: 0;
    transform: translateY(-4px);
  }
}
@media (prefers-reduced-motion: reduce) {
  .lang-menu,
  .chev {
    animation: none;
    transition: none;
  }
}
.lang-item {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  width: 100%;
  min-height: 44px;
  padding: 0 0.7rem;
  border: 0;
  border-radius: 10px;
  background: transparent;
  color: inherit;
  font: inherit;
  font-weight: 700;
  text-align: left;
  cursor: pointer;
}
.lang-item:hover,
.lang-item:focus-visible {
  background: var(--c-primary-soft);
  outline: none;
}
.lang-item:focus-visible {
  box-shadow: inset 0 0 0 2px var(--c-primary);
}
.lang-item.active {
  color: var(--c-primary-dark);
  font-weight: 900;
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
.item-name {
  flex: 1;
}
.check {
  color: var(--c-primary-dark);
}
</style>
