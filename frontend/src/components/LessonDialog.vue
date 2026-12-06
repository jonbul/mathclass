<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Lesson } from '@/api/types'
import { useLessonsStore } from '@/stores/lessons'
import { errorKey } from '@/utils/errors'
import LessonContent from './LessonContent.vue'

/**
 * The lesson as a modal over the practice screen: the session stays mounted underneath, so the
 * learner comes back to the same question. Focus moves into the dialog (its title), Esc / close
 * buttons close it, and focus returns to the opener (or `fallbackFocus`).
 */
const props = defineProps<{ skillId: number; open: boolean; fallbackFocus?: HTMLElement | null }>()
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()
const lessons = useLessonsStore()

const dlg = ref<HTMLDialogElement | null>(null)
const lesson = ref<Lesson | null>(null)
const loading = ref(false)
const error = ref<unknown>(null)
let opener: HTMLElement | null = null

async function load() {
  if (lesson.value?.skill_id === props.skillId) return
  loading.value = true
  error.value = null
  try {
    lesson.value = await lessons.load(props.skillId)
    lessons.markSeen(props.skillId)
  } catch (e) {
    error.value = e
  } finally {
    loading.value = false
  }
}

function focusTitle() {
  nextTick(() => {
    const el = document.getElementById('lesson-dlg-title') ?? dlg.value?.querySelector<HTMLElement>('.ld-close')
    el?.focus({ preventScroll: true })
    if (dlg.value) dlg.value.scrollTop = 0
  })
}

watch(
  () => props.open,
  async (open) => {
    await nextTick()
    const d = dlg.value
    if (!d) return
    if (open && !d.open) {
      opener = document.activeElement instanceof HTMLElement ? document.activeElement : null
      if (typeof d.showModal === 'function') d.showModal()
      else d.setAttribute('open', '')
      focusTitle()
      await load()
      focusTitle()
    } else if (!open && d.open) {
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
  <dialog ref="dlg" class="lesson-dialog" aria-labelledby="lesson-dlg-title" @cancel="onCancel" @click="onBackdrop">
    <div class="ld-body">
      <div class="ld-bar">
        <button type="button" class="ld-close" :aria-label="t('common.close')" @click="emit('close')">
          <svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true">
            <path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
          </svg>
        </button>
      </div>
      <div v-if="loading" class="loading"><span class="spinner" />{{ t('lesson.loading') }}</div>
      <div v-else-if="error || !lesson" class="ld-error">
        <h2 id="lesson-dlg-title" tabindex="-1">{{ t('lesson.kicker') }}</h2>
        <p role="alert">{{ t(errorKey(error)) }}</p>
        <button type="button" class="btn btn-ghost" @click="load">{{ t('common.retry') }}</button>
      </div>
      <LessonContent v-else :lesson="lesson" :level="2" id-prefix="lesson-dlg" />
      <div class="ld-actions">
        <button type="button" class="btn btn-lg btn-green ld-back" @click="emit('close')">
          {{ t('lesson.backToPractice') }}
        </button>
      </div>
    </div>
  </dialog>
</template>

<style scoped>
.lesson-dialog {
  border: 0;
  padding: 0;
  border-radius: var(--radius);
  width: min(680px, calc(100vw - 2rem));
  max-width: none;
  max-height: calc(100dvh - 2rem);
  background: var(--c-bg);
  color: var(--c-ink);
  box-shadow: 0 20px 60px rgba(var(--shadow-rgb), 0.35);
  overflow: auto;
  overscroll-behavior: contain;
}
.lesson-dialog[open] {
  animation: bounce-in 0.25s ease both;
}
.lesson-dialog::backdrop {
  /* literal: ::backdrop does not inherit custom properties in older engines */
  background: rgba(20, 14, 52, 0.55);
}
.ld-body {
  padding: 0 1rem;
  /* clip (not hidden): no scroll container, so the sticky bars stick to the dialog. */
  overflow: clip;
}
.ld-bar {
  position: sticky;
  top: 0;
  z-index: 2;
  display: flex;
  justify-content: flex-end;
  margin: 0 -1rem;
  padding: 0.5rem 0.5rem 0;
  pointer-events: none;
}
.ld-close {
  pointer-events: auto;
  width: 44px;
  height: 44px;
  border-radius: 50%;
  border: 2px solid var(--c-line);
  background: var(--c-card);
  color: var(--c-ink);
  display: grid;
  place-items: center;
  cursor: pointer;
  box-shadow: var(--shadow-pop);
}
.ld-close:hover {
  background: var(--c-primary-soft);
}
.ld-error {
  text-align: center;
  padding: 1rem 0;
}
.ld-actions {
  position: sticky;
  bottom: 0;
  z-index: 2;
  display: flex;
  justify-content: center;
  margin: 1rem -1rem 0;
  padding: 0.75rem 1rem calc(0.9rem + env(safe-area-inset-bottom));
  background: var(--c-bg);
  box-shadow: 0 -8px 12px -10px rgba(var(--shadow-rgb), 0.35);
}
.ld-back {
  width: min(100%, 360px);
}
@media (max-width: 520px) {
  .lesson-dialog {
    width: 100vw;
    max-height: 100dvh;
    height: 100dvh;
    border-radius: 0;
    margin: 0;
  }
  .ld-body {
    padding: 0 0.75rem;
  }
  .ld-bar,
  .ld-actions {
    margin-left: -0.75rem;
    margin-right: -0.75rem;
  }
}
@media (prefers-reduced-motion: reduce) {
  .lesson-dialog[open] {
    animation: none;
  }
}
</style>
