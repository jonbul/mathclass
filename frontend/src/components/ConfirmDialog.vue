<script setup lang="ts">
import { ref, watch, nextTick, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { useModalDialog } from '@/composables/useModalDialog'

const props = defineProps<{
  open: boolean
  title: string
  message: string
  confirmLabel?: string
  cancelLabel?: string
  danger?: boolean
  /** The confirm button shows a busy state and is disabled (cycle 33). */
  busy?: boolean
}>()
const emit = defineEmits<{ confirm: []; cancel: [] }>()
const { t } = useI18n()
/** Two dialogs can be on one page (the header's and the view's): each names itself. */
const titleId = `dlg-title-${useId()}`
const dlg = ref<HTMLDialogElement | null>(null)
const cancelBtn = ref<HTMLButtonElement | null>(null)
// Focus stays inside while open and returns to the button that opened it (cycle 20).
const modal = useModalDialog(dlg, { onEscape: () => emit('cancel') })

watch(
  () => props.open,
  async (open) => {
    await nextTick()
    if (open) {
      if (modal.open()) cancelBtn.value?.focus()
    } else modal.close()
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
  <dialog ref="dlg" class="dialog" :aria-labelledby="titleId" @cancel="onCancel" @click="onBackdrop">
    <div class="body">
      <h2 :id="titleId">{{ title }}</h2>
      <p v-if="message">{{ message }}</p>
      <!-- extra fixed content (cycle 33: what the teacher will see) -->
      <slot />
      <div class="actions">
        <button ref="cancelBtn" type="button" class="btn btn-ghost" @click="emit('cancel')">
          {{ cancelLabel || t('common.cancel') }}
        </button>
        <button type="button" class="btn" :class="danger ? 'btn-red' : ''" :disabled="busy" data-testid="dialog-confirm" @click="emit('confirm')">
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
  overflow-wrap: anywhere;
}
.actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 0.75rem;
  margin-top: 1rem;
}
</style>
