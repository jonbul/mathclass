<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Question } from '@/api/types'
import { isCoarsePointer } from '@/utils/device'
import { interactiveKind } from '@/utils/interactive'

/** "Type your answer and press Enter" / "Press 1–4": not on touch screens nor for interactive questions. */
const props = defineProps<{ question: Question; /** A choice is sent at once: there is no "continue". */ instant?: boolean }>()
const { t } = useI18n()
const coarse = isCoarsePointer()
const choices = computed(() => (props.question.kind === 'choice' ? (props.question.choices?.length ?? 0) : 0))
</script>

<template>
  <p v-if="!coarse && !interactiveKind(question)" class="kbd-hint">
    {{ choices ? t(instant ? 'live.keyboardChoice' : 'practice.keyboardHintChoice', { n: choices }) : t('practice.keyboardHint') }}
  </p>
</template>

<style scoped>
.kbd-hint {
  text-align: center;
  color: var(--c-muted);
  font-size: 0.85rem;
  margin-top: 1.25rem;
}
@media (pointer: coarse) {
  .kbd-hint {
    display: none;
  }
}
</style>
