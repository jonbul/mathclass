<script setup lang="ts">
import { computed, ref } from 'vue'
import type { InteractiveLike } from '@/utils/interactive'
import { interactiveKind } from '@/utils/interactive'
import MatchInput from '@/components/MatchInput.vue'
import OrderInput from '@/components/OrderInput.vue'
import NumberLineInput from '@/components/NumberLineInput.vue'

/**
 * The answer area of an interactive question (cycle 21): MatchInput, OrderInput or
 * NumberLineInput by `question.kind`. Each has its own Check button and emits `submit` with the
 * encoded answer. Practice and QuestionCard (exam, daily, duel) render this instead of the
 * answer box. Mount it with a `:key` per question so its state starts fresh.
 */
const props = withDefaults(defineProps<{
  question: InteractiveLike
  feedback: { correct: boolean; correct_answer: string | null } | null
  submitting: boolean
  given?: string | null
  idBase?: string
  /**
   * Mark the correct arrangement in the input after answering (✓ / ✗ per row, ✓ pin on the
   * line). False on screens that only say right / wrong until the end (exam, daily, duel).
   */
  reveal?: boolean
}>(), { given: null, idBase: undefined, reveal: true })
const emit = defineEmits<{ submit: [answer: string] }>()

const kind = computed(() => interactiveKind(props.question))
const shown = computed(() =>
  props.feedback && props.reveal === false ? { correct: props.feedback.correct, correct_answer: '' } : props.feedback,
)
const inner = ref<{ focus: () => void } | null>(null)
defineExpose({ focus: () => inner.value?.focus() })
</script>

<template>
  <MatchInput
    v-if="kind === 'match'"
    ref="inner"
    :data="question.match!"
    :feedback="shown"
    :submitting="submitting"
    :given="given"
    :id-base="idBase"
    @submit="emit('submit', $event)"
  />
  <OrderInput
    v-else-if="kind === 'order'"
    ref="inner"
    :data="question.order!"
    :feedback="shown"
    :submitting="submitting"
    :given="given"
    :id-base="idBase"
    @submit="emit('submit', $event)"
  />
  <NumberLineInput
    v-else-if="kind === 'number_line'"
    ref="inner"
    :data="question.number_line!"
    :feedback="shown"
    :submitting="submitting"
    :given="given"
    :id-base="idBase"
    @submit="emit('submit', $event)"
  />
</template>
