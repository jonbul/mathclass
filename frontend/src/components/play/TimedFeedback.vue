<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { AnswerResult } from '@/api/types'

/**
 * Right / wrong and Next in an exam, a daily challenge or a duel. On purpose there is no correct
 * answer, explanation, "Why?" or XP here: those come at the end (practice has its own panel).
 */
defineOptions({ inheritAttrs: false })
defineProps<{
  feedback: AnswerResult | null
  /** A line under "Not quite". */
  hint?: string | null
  finishing: boolean
  /** Next ends the play: the button says so. */
  last: boolean
  finishLabel: string
}>()
const emit = defineEmits<{ next: [] }>()
const { t } = useI18n()
const nextBtn = ref<HTMLButtonElement | null>(null)
defineExpose({ focus: (opts?: FocusOptions) => nextBtn.value?.focus(opts) })
</script>

<template>
  <div class="feedback-slot">
    <div v-if="feedback" class="feedback timed" :class="feedback.correct ? 'fb-ok' : 'fb-bad'" v-bind="$attrs">
      <div class="fb-text">
        <p class="fb-title">
          <span class="fb-icon" aria-hidden="true">{{ feedback.correct ? '✓' : '✗' }}</span>
          {{ feedback.correct ? t('exam.right') : t('exam.wrong') }}
        </p>
        <p v-if="!feedback.correct && hint" class="fb-detail">{{ hint }}</p>
      </div>
      <button
        ref="nextBtn"
        type="button"
        class="btn btn-lg"
        :class="feedback.correct ? 'btn-green' : 'btn-red'"
        :disabled="finishing"
        @click="emit('next')"
      >
        {{ finishing ? t('common.loading') : last ? finishLabel : t('practice.next') }}
      </button>
    </div>
  </div>
</template>

<style scoped src="@/styles/play-feedback.css"></style>
<style scoped>
.timed {
  animation: bounce-in 0.25s ease both;
}
/* Duel: the title and the button share the line, whatever the width; the screen's grid spaces the panel. */
.timed.inline {
  margin-top: 0;
}
.inline .fb-text {
  display: contents;
}
</style>
