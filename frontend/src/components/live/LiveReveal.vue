<script setup lang="ts">
import { computed, onMounted, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import type { LiveState } from '@/api/types'
import { announce, sentences } from '@/composables/useAnnouncer'
import { useFitScreen } from '@/composables/useFitScreen'
import { useL10n } from '@/composables/useL10n'
import { useScreenTitle } from '@/composables/useScreenTitle'
import { answersNow } from '@/utils/live'
import AnswerView from '@/components/AnswerView.vue'
import MathText from '@/components/MathText.vue'
import LiveBar from './LiveBar.vue'
import LiveQuestionText from './LiveQuestionText.vue'
import LiveReactions from './LiveReactions.vue'
import LiveTop from './LiveTop.vue'

/** The round is over: the answer, what I got and who was first. */
const props = defineProps<{ state: LiveState }>()
const emit = defineEmits<{ quit: [] }>()
const { t } = useI18n()
const { l, locale } = useL10n()
useScreenTitle()

const me = computed(() => props.state.me)
const big = computed(() => !me.value.plays)
useFitScreen(useTemplateRef<HTMLElement>('bodyCard'), useTemplateRef<HTMLElement>('bodyInner'), () => big.value)
const title = computed(() =>
  props.state.sudden_death
    ? t('live.tieQuestion', { n: props.state.sudden_round ?? 1 })
    : t('live.question', { n: props.state.round, total: props.state.settings.questions }),
)
const mine = computed(() => {
  if (!answersNow(props.state)) return ''
  const n = me.value.points ?? 0
  if (n > 0) return t('live.gained', { n }, n)
  return me.value.correct ? t('live.gotIt') : t('live.missed')
})
const first = computed(() => {
  const f = props.state.round_first
  if (!f) return t('live.nobodyRight')
  return f.id === me.value.id ? t('live.firstMe') : t('live.first', { name: f.name })
})
onMounted(() => void announce(sentences([mine.value, first.value])))
</script>

<template>
  <div class="reveal" :class="{ big }" data-testid="live-reveal" :data-round="state.round">
    <LiveBar :big="big" @quit="emit('quit')"><p>{{ title }}</p></LiveBar>
    <section ref="bodyCard" class="card body" :class="{ big }">
      <div ref="bodyInner">
      <h1 ref="titleEl" tabindex="-1" class="title">
        {{ t('live.answerIs') }}
        <span class="answer" data-testid="live-answer"><AnswerView :answer="state.answer ?? ''" :question="state.question" :locale="locale" /></span>
      </h1>
      <p v-if="mine" class="mine" :class="{ ok: me.correct }" data-testid="live-gained" :data-points="me.points ?? 0">
        <span v-if="me.correct" aria-hidden="true">✓</span> {{ mine }}
      </p>
      <p class="first">{{ first }}</p>
      <LiveQuestionText v-if="state.question" class="q" :question="state.question" :answer="state.answer" :big="big" />
      <p v-if="l(state.explanation)" class="why"><MathText :text="l(state.explanation)" :locale="locale" /></p>
      </div>
    </section>
    <LiveTop v-if="state.top" :top="state.top" :more="state.top_more" :me-id="me.id" :big="big" />
    <LiveReactions />
  </div>
</template>

<style scoped>
.reveal {
  display: grid;
  gap: 0.75rem;
  min-width: 0;
}
.body {
  text-align: center;
  min-width: 0;
}
.title {
  font-size: clamp(1.2rem, 4vw, 1.6rem);
}
.title:focus {
  outline: none;
}
.answer {
  display: block;
  font-family: var(--font-num);
  font-size: 1.7em;
  color: var(--c-success);
}
.mine {
  width: fit-content;
  max-width: 100%;
  margin: 0.25rem auto 0.5rem;
  padding: 0.3rem 1.1rem;
  border-radius: 999px;
  background: var(--c-surface-2);
  font-size: 1.15rem;
  font-weight: 900;
}
.mine.ok {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.first {
  margin: 0 0 0.75rem;
  font-weight: 700;
}
.q {
  padding-top: 0.75rem;
  border-top: 2px solid var(--c-line);
}
.why {
  margin: 0.75rem 0 0;
  font-weight: 700;
  color: var(--c-ink-soft);
}
@media (min-width: 760px) {
  .big .title {
    font-size: clamp(1.8rem, 3vw, 3.4rem);
  }
  .big .first,
  .big .why {
    font-size: clamp(1.3rem, 2vw, 2.2rem);
  }
}
@media (min-width: 1000px) {
  /* the big screen: question and top 3 side by side, all in view at 1280×720 */
  .reveal.big {
    grid-template-columns: minmax(0, 1fr) minmax(17rem, 28%);
    align-items: start;
  }
  .reveal.big > * {
    grid-column: 1 / -1;
  }
  .reveal.big > .body {
    grid-column: 1;
  }
  .reveal.big > .top3 {
    grid-column: 2;
  }
  .reveal.big :deep(.entry) {
    font-size: clamp(1.15rem, 1.5vw, 1.9rem);
  }
}
</style>
