<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, useTemplateRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { AnswerResult, LiveState } from '@/api/types'
import { announce, sentences } from '@/composables/useAnnouncer'
import { useL10n } from '@/composables/useL10n'
import { useLiveTopics } from '@/composables/useLiveTopics'
import { useFitScreen } from '@/composables/useFitScreen'
import { scrollToTop } from '@/composables/useTimedPlay'
import { useLiveStore } from '@/stores/live'
import { PACE_SECONDS, answersNow } from '@/utils/live'
import { speakMath } from '@/utils/speech'
import KeyboardHint from '@/components/play/KeyboardHint.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import LiveBar from './LiveBar.vue'
import LiveQuestionText from './LiveQuestionText.vue'
import LiveTimer from './LiveTimer.vue'
import LiveTop from './LiveTop.vue'

/**
 * One question, for who answers it and for who watches (the host's big screen, the players out of
 * a tie-break). Mount it with a `:key` per question. New states only change the numbers around the
 * card: what the child is typing lives in QuestionCard.
 */
const props = defineProps<{ state: LiveState; paused: boolean }>()
const emit = defineEmits<{ quit: [] }>()
const { t } = useI18n()
const { l, locale } = useL10n()
const live = useLiveStore()
const { negatives, onlySkillKey } = useLiveTopics()

const question = computed(() => props.state.question!)
const me = computed(() => props.state.me)
const plays = computed(() => answersNow(props.state))
const big = computed(() => !me.value.plays)
const title = computed(() =>
  props.state.sudden_death
    ? t('live.tieQuestion', { n: props.state.sudden_round ?? 1 })
    : t('live.question', { n: props.state.round, total: props.state.settings.questions }),
)
const answered = computed(() => t('live.answered', { n: props.state.answered ?? 0, total: props.state.answering ?? 0 }))
/** Locks the card when I have finished: right or wrong only, the answer comes at the reveal. */
const feedback = computed<AnswerResult | null>(() =>
  me.value.done ? { correct: !!me.value.correct, correct_answer: null, explanation: null, answered: 0, correct_count: 0 } : null,
)

const message = computed<{ kind: 'ok' | 'bad' | 'info'; text: string }>(() => {
  const n = me.value.tries_left ?? 0
  if (live.sending && !live.connected) return { kind: 'info', text: t('live.waitingConnection') }
  if (me.value.done) return me.value.correct ? { kind: 'ok', text: t('live.right') } : { kind: 'bad', text: t('live.noTries') }
  if (live.verdict === 'invalid') return { kind: 'info', text: t('live.invalid') }
  if (live.verdict === 'wrong') return { kind: 'bad', text: t('live.wrong', { n }, n) }
  if (live.hurry) return { kind: 'info', text: t('live.hurry') }
  return { kind: 'info', text: t('live.tries', { n }, n) }
})
const ICON = { ok: '✓', bad: '✗', info: '' }

const card = useTemplateRef<{ focus: () => void; select: () => void }>('card')
const titleEl = useTemplateRef<HTMLElement>('titleEl')
useFitScreen(useTemplateRef<HTMLElement>('watchCard'), useTemplateRef<HTMLElement>('watchInner'), () => big.value)
let frame = 0
let late: ReturnType<typeof setTimeout> | undefined

onMounted(async () => {
  await nextTick()
  scrollToTop()
  // The answer time starts when the question is drawn. A hidden page draws nothing: it starts anyway.
  frame = requestAnimationFrame(live.drawn)
  late = setTimeout(live.drawn, 250)
  if (!plays.value) {
    titleEl.value?.focus({ preventScroll: true })
    return
  }
  card.value?.focus()
  // Focus reads the question of a choice; a typed one puts it in the box, so the question is said.
  const q = question.value
  const spoken = q.kind === 'choice' ? null : `${l(q.prompt)} ${q.expression ? speakMath(q.expression, locale.value) : ''}`
  void announce(sentences([title.value, spoken]))
})
onBeforeUnmount(() => {
  cancelAnimationFrame(frame)
  clearTimeout(late)
})

watch(
  () => [live.verdict, me.value.tries_left, me.value.done] as const,
  ([verdict, , done]) => {
    if (!plays.value || (!verdict && !done)) return
    void announce(message.value.text)
    if (!done) nextTick(() => card.value?.select())
  },
)
watch(
  () => live.hurry,
  (on) => {
    if (!on || !plays.value || me.value.done) return
    const n = Math.ceil(((live.endsAt ?? 0) - performance.now()) / 1000)
    void announce(sentences([t('live.hurry'), t('live.timeLeft', { n }, n)]))
  },
)
</script>

<template>
  <div class="ask" :class="{ big }" data-testid="live-question" :data-round="state.round">
    <LiveBar :sticky="plays" :big="big" :sub="answered" @quit="emit('quit')">
      <p v-if="plays">{{ title }}</p>
      <h1 v-else ref="titleEl" tabindex="-1">{{ title }}</h1>
      <template #end>
        <LiveTimer :ends-at="live.endsAt" :total="PACE_SECONDS[state.settings.pace].question" :quiet="!plays || me.done || live.hurry" />
      </template>
    </LiveBar>

    <template v-if="plays">
      <p class="message" :class="message.kind" data-testid="live-message" :data-kind="message.kind">
        <span v-if="ICON[message.kind]" class="icon" aria-hidden="true">{{ ICON[message.kind] }}</span> {{ message.text }}
      </p>
      <QuestionCard
        ref="card"
        :question="question"
        :feedback="feedback"
        :submitting="live.sending"
        :negatives="negatives(state.settings.skill_ids, question.expression)"
        :skill-key="onlySkillKey(state.settings.skill_ids)"
        :active="!paused"
        input-id="live-answer"
        @submit="live.answer"
      />
      <KeyboardHint v-if="!me.done" :question="question" instant />
    </template>
    <section v-else ref="watchCard" class="card" data-testid="live-watch">
      <p v-if="me.plays" class="watching">👀 {{ t('live.watching') }}</p>
      <div ref="watchInner"><LiveQuestionText :question="question" :big="big" /></div>
    </section>

    <div class="side">
      <p v-if="me.plays && me.position" class="mine" data-testid="live-mine">
        {{ t('live.mine') }}: <strong>{{ t('live.points', { n: me.score }, me.score) }} · {{ t('live.place', { n: me.position }) }}</strong>
      </p>
      <LiveTop v-if="state.top?.length" :top="state.top" :more="state.top_more" :me-id="me.id" :big="big" />
    </div>
  </div>
</template>

<style scoped>
.ask {
  display: grid;
  gap: 0.75rem;
  min-width: 0;
}
.message {
  margin: 0;
  min-height: 2.6rem;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.4rem;
  padding: 0.3rem 0.8rem;
  border-radius: 12px;
  text-align: center;
  font-weight: 800;
  line-height: 1.25;
}
.message.info {
  color: var(--c-ink-soft);
}
.message.ok {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.message.bad {
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
.icon {
  font-weight: 900;
}
.ask :deep(.kbd-hint) {
  margin: 0;
}
.watching {
  margin: 0 0 0.5rem;
  text-align: center;
  font-weight: 800;
}
.side {
  display: grid;
  gap: 0.6rem;
  min-width: 0;
}
.mine {
  margin: 0;
  text-align: center;
  font-weight: 700;
}
@media (min-width: 1000px) {
  /* the big screen: question and top 3 side by side, all in view at 1280×720 */
  .ask.big {
    grid-template-columns: minmax(0, 1fr) minmax(17rem, 28%);
    align-items: start;
  }
  .ask.big > * {
    grid-column: 1 / -1;
  }
  .ask.big > .card {
    grid-column: 1;
  }
  .ask.big > .side {
    grid-column: 2;
  }
  .ask.big :deep(.entry) {
    font-size: clamp(1.15rem, 1.5vw, 1.9rem);
  }
}
</style>
