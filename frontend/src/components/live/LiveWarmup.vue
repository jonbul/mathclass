<script setup lang="ts">
import { computed, toRef } from 'vue'
import { useI18n } from 'vue-i18n'
import type { LiveState } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { useLiveClock } from '@/composables/useLiveClock'
import { useScreenTitle } from '@/composables/useScreenTitle'
import { useLiveStore } from '@/stores/live'
import { answersNow, leadersOf, nameList } from '@/utils/live'

/** 3, 2, 1… before each question, and the tie for first place before the tie-break. */
const props = defineProps<{ state: LiveState; endsAt: number | null }>()
const { t } = useI18n()
const { locale } = useL10n()
const { seconds } = useLiveClock(toRef(props, 'endsAt'))
const live = useLiveStore()
useScreenTitle()

const tie = computed(() => props.state.phase === 'sudden_intro')
const text = computed(() => {
  const s = props.state
  if (!tie.value) {
    return s.sudden_death
      ? t('live.tieQuestion', { n: s.sudden_round ?? 1 })
      : t('live.question', { n: s.round ?? 1, total: s.settings.questions })
  }
  return props.state.me.in_sudden_death
    ? t('live.tieIn')
    : t('live.tieOut', { names: nameList(leadersOf(props.state).map((x) => x.name), locale.value) })
})
</script>

<template>
  <section class="warmup card" :data-warmup="state.phase">
    <h1 ref="titleEl" tabindex="-1" class="title">{{ tie ? t('live.tieTitle') : t('live.getReady') }}</h1>
    <p v-if="tie" class="icon" aria-hidden="true">🤝</p>
    <p v-if="live.myNumber && state.me.plays" class="text"><strong data-testid="live-you-are">{{ t('live.youAre', { name: live.myNumber }) }}</strong></p>
    <p v-if="text" class="text" :class="{ mine: tie && answersNow(state) }">{{ text }}</p>
    <p :key="seconds" class="n" aria-hidden="true">{{ Math.max(1, seconds) }}</p>
  </section>
</template>

<style scoped>
.warmup {
  text-align: center;
  padding: 2rem 1rem;
}
.title {
  font-size: clamp(1.7rem, 6vw, 3.5rem);
}
.title:focus {
  outline: none;
}
.icon {
  margin: 0;
  font-size: 3rem;
}
.text {
  margin: 0 auto;
  max-width: 34rem;
  font-size: clamp(1.1rem, 2vw, 1.8rem);
  font-weight: 700;
}
.n {
  margin: 0;
  font-family: var(--font-num);
  font-size: clamp(6rem, 24vw, 13rem);
  font-weight: 900;
  line-height: 1.2;
  color: var(--c-primary-dark);
  animation: pop 0.35s ease both;
}
</style>
