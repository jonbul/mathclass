<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Badge } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import BadgeIcon from './BadgeIcon.vue'

/**
 * Celebrates badges awarded by a session: a modal <dialog> (focus moves to it, Esc / button close
 * it, focus returns to the opener — or to `fallbackFocus` when the opener left the page, e.g. the
 * "Next" button replaced by the results screen). It always opens scrolled to the top, with the
 * actions sticky at the bottom. Animations are disabled under prefers-reduced-motion.
 */
const props = defineProps<{ badges: Badge[]; open: boolean; fallbackFocus?: HTMLElement | null }>()
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()
const { l } = useL10n()
const dlg = ref<HTMLDialogElement | null>(null)
const closeBtn = ref<HTMLButtonElement | null>(null)
let opener: HTMLElement | null = null

watch(
  () => props.open && props.badges.length > 0,
  async (show) => {
    await nextTick()
    const d = dlg.value
    if (!d) return
    if (show && !d.open) {
      opener = document.activeElement instanceof HTMLElement ? document.activeElement : null
      if (typeof d.showModal === 'function') d.showModal()
      else d.setAttribute('open', '')
      // Focusing the button at the bottom would scroll a long list down: keep the top in view.
      closeBtn.value?.focus({ preventScroll: true })
      d.scrollTop = 0
    } else if (!show && d.open) {
      if (typeof d.close === 'function') d.close()
      else d.removeAttribute('open')
      const target = opener && opener.isConnected && opener !== document.body ? opener : props.fallbackFocus
      target?.focus?.({ preventScroll: true })
      opener = null
    }
  },
  { immediate: true },
)

function onCancel(e: Event) {
  e.preventDefault()
  emit('close')
}
function onBackdrop(e: MouseEvent) {
  if (e.target === dlg.value) emit('close')
}
</script>

<template>
  <dialog ref="dlg" class="nb-dialog" aria-labelledby="nb-title" aria-describedby="nb-desc" @cancel="onCancel" @click="onBackdrop">
    <div class="nb-body">
      <div class="burst" aria-hidden="true">
        <span v-for="i in 8" :key="i" class="ray" :class="`r${i}`" />
      </div>
      <h2 id="nb-title">{{ t('newBadges.title', badges.length) }}</h2>
      <p id="nb-desc" class="sub">{{ t('newBadges.subtitle', badges.length) }}</p>
      <ul class="nb-list">
        <li v-for="(b, i) in badges" :key="b.key" class="nb-item" :class="`d${Math.min(i, 5)}`">
          <BadgeIcon :icon="b.icon" :badge-key="b.key" :category="b.category" :size="72" class="nb-icon" />
          <div>
            <p class="nb-name">{{ l(b.title) }}</p>
            <p class="nb-desc">{{ l(b.description) }}</p>
          </div>
        </li>
      </ul>
      <div class="actions">
        <RouterLink to="/badges" class="btn btn-ghost" @click="emit('close')">{{ t('newBadges.seeAll') }}</RouterLink>
        <button ref="closeBtn" type="button" class="btn btn-yellow" @click="emit('close')">{{ t('newBadges.ok') }}</button>
      </div>
    </div>
  </dialog>
</template>

<style scoped>
.nb-dialog {
  border: 0;
  padding: 0;
  border-radius: var(--radius);
  max-width: min(460px, calc(100vw - 2rem));
  width: 100%;
  max-height: calc(100dvh - 2rem);
  box-shadow: 0 20px 60px rgba(var(--shadow-rgb), 0.35);
  color: var(--c-ink);
  background: var(--c-card);
  overflow: auto;
}
.nb-dialog[open] {
  animation: bounce-in 0.3s ease both;
}
.nb-dialog::backdrop {
  /* literal: ::backdrop does not inherit custom properties in older engines */
  background: rgba(20, 14, 52, 0.55);
}
.nb-body {
  position: relative;
  padding: 1.5rem 1.25rem 0;
  text-align: center;
  /* clip (not hidden): no scroll container, so the sticky actions stick to the dialog. */
  overflow: clip;
}
.burst {
  position: absolute;
  left: 50%;
  top: 2.2rem;
  width: 0;
  height: 0;
  pointer-events: none;
}
.ray {
  position: absolute;
  left: -3px;
  top: -60px;
  width: 6px;
  height: 26px;
  border-radius: 3px;
  background: var(--c-yellow);
  transform-origin: 3px 60px;
  opacity: 0;
  animation: ray 1.1s ease-out 0.15s both;
}
.r1 { transform: rotate(0deg); }
.r2 { transform: rotate(45deg); background: var(--c-pink); }
.r3 { transform: rotate(90deg); }
.r4 { transform: rotate(135deg); background: var(--c-teal); }
.r5 { transform: rotate(180deg); }
.r6 { transform: rotate(225deg); background: var(--c-pink); }
.r7 { transform: rotate(270deg); }
.r8 { transform: rotate(315deg); background: var(--c-teal); }
@keyframes ray {
  0% { opacity: 0; }
  30% { opacity: 1; }
  100% { opacity: 0; }
}
h2 {
  position: relative;
  margin: 0 0 0.25rem;
  font-size: 1.6rem;
}
.sub {
  color: var(--c-muted);
  font-weight: 700;
}
.nb-list {
  list-style: none;
  margin: 0.5rem 0 0;
  padding: 0;
  display: grid;
  gap: 0.6rem;
  text-align: left;
}
.nb-item {
  display: flex;
  gap: 0.75rem;
  align-items: center;
  background: var(--c-yellow-soft);
  border-radius: var(--radius-sm);
  padding: 0.6rem 0.75rem;
  animation: pop-in 0.45s cubic-bezier(0.3, 1.5, 0.5, 1) both;
}
.d1 { animation-delay: 0.1s; }
.d2 { animation-delay: 0.2s; }
.d3 { animation-delay: 0.3s; }
.d4 { animation-delay: 0.4s; }
.d5 { animation-delay: 0.5s; }
@keyframes pop-in {
  0% { transform: scale(0.6); opacity: 0; }
  100% { transform: scale(1); opacity: 1; }
}
.nb-name {
  margin: 0;
  font-weight: 900;
}
.nb-desc {
  margin: 0;
  font-size: 0.92rem;
  color: var(--c-ink-soft);
}
.actions {
  position: sticky;
  bottom: 0;
  z-index: 1;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.75rem;
  margin: 1rem -1.25rem 0;
  padding: 0.75rem 1.25rem 1.25rem;
  background: var(--c-card);
  box-shadow: 0 -8px 12px -10px rgba(var(--shadow-rgb), 0.35);
}
@media (prefers-reduced-motion: reduce) {
  .nb-dialog[open],
  .nb-item,
  .ray {
    animation: none;
  }
  .ray {
    display: none;
  }
}
</style>
