<script setup lang="ts">
import { ref, watch, nextTick } from 'vue'
import { useI18n } from 'vue-i18n'

const props = defineProps<{ open: boolean; title: string; message: string; confirmLabel?: string; danger?: boolean }>()
const emit = defineEmits<{ confirm: []; cancel: [] }>()
const { t } = useI18n()
const dlg = ref<HTMLDialogElement | null>(null)
const cancelBtn = ref<HTMLButtonElement | null>(null)

watch(
  () => props.open,
  async (open) => {
    await nextTick()
    const d = dlg.value
    if (!d) return
    if (open && !d.open) {
      if (typeof d.showModal === 'function') d.showModal()
      else d.setAttribute('open', '')
      cancelBtn.value?.focus()
    } else if (!open && d.open) {
      if (typeof d.close === 'function') d.close()
      else d.removeAttribute('open')
    }
  },
  { immediate: true },
)

function onCancel(e: Event) {
  e.preventDefault()
  emit('cancel')
}
function onBackdrop(e: MouseEvent) {
  if (e.target === dlg.value) emit('cancel')
}
</script>

<template>
  <dialog ref="dlg" class="dialog" aria-labelledby="dlg-title" @cancel="onCancel" @click="onBackdrop">
    <div class="body">
      <h2 id="dlg-title">{{ title }}</h2>
      <p>{{ message }}</p>
      <div class="actions">
        <button ref="cancelBtn" type="button" class="btn btn-ghost" @click="emit('cancel')">
          {{ t('common.cancel') }}
        </button>
        <button type="button" class="btn" :class="danger ? 'btn-red' : ''" @click="emit('confirm')">
          {{ confirmLabel || t('common.confirm') }}
        </button>
      </div>
    </div>
  </dialog>
</template>

<style scoped>
.dialog {
  border: 0;
  padding: 0;
  border-radius: var(--radius);
  max-width: min(440px, calc(100vw - 2rem));
  width: 100%;
  box-shadow: 0 20px 60px rgba(var(--shadow-rgb), 0.35);
  color: var(--c-ink);
  background: var(--c-card);
}
.dialog[open] {
  animation: bounce-in 0.2s ease both;
}
.dialog::backdrop {
  /* literal: ::backdrop does not inherit custom properties in older engines */
  background: rgba(20, 14, 52, 0.55);
}
.body {
  padding: 1.5rem;
}
.actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 0.75rem;
  margin-top: 1rem;
}
</style>
