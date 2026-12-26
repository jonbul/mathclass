<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { LiveState } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { useScreenTitle } from '@/composables/useScreenTitle'
import { useLiveStore } from '@/stores/live'
import { nameList, winnersOf } from '@/utils/live'
import ConfettiBurst from '@/components/ConfettiBurst.vue'
import LivePlayers from './LivePlayers.vue'
import LiveReactions from './LiveReactions.vue'
import LiveTop from './LiveTop.vue'

/** The end: the first three for everybody, my own place only for me, and playing again. */
const props = defineProps<{ state: LiveState }>()
const emit = defineEmits<{ leave: [] }>()
const { t } = useI18n()
const { locale } = useL10n()
const live = useLiveStore()
useScreenTitle()

const me = computed(() => props.state.me)
const big = computed(() => !me.value.plays)
const winners = computed(() => props.state.winners ?? [])
const iWon = computed(() => winners.value.includes(me.value.id))
const hostName = computed(() => props.state.players?.find((p) => p.host)?.name ?? '')
const title = computed(() => {
  const n = winners.value.length
  if (!n) return t('live.nobodyTitle')
  if (iWon.value) return n > 1 ? t('live.sharedMe') : t('live.wonMe')
  const names = winnersOf(props.state).map((x) => x.name)
  const more = n - names.length
  if (more > 0) names.push(t('live.moreNames', { n: more }, more))
  return n > 1 ? t('live.shared', { names: nameList(names, locale.value) }) : t('live.won', { name: names[0] })
})
</script>

<template>
  <div class="results" data-testid="live-results">
    <ConfettiBurst v-if="iWon" />
    <section class="card head" :class="{ big }">
      <p class="cup" aria-hidden="true">{{ winners.length ? '🏆' : '🌱' }}</p>
      <h1 ref="titleEl" tabindex="-1" class="title" data-testid="live-winner">{{ title }}</h1>
      <p v-if="!winners.length" class="text">{{ t('live.nobodyText') }}</p>
      <div v-if="me.plays && winners.length" class="mine" data-testid="live-mine">
        <h2 class="mine-title">
          {{ t('live.yourResult') }}<span v-if="live.myNumber" data-testid="live-you-are"> · {{ t('live.youAre', { name: live.myNumber }) }}</span>
        </h2>
        <p v-if="me.score > 0" class="mine-n">
          {{ t('live.points', { n: me.score }, me.score) }}<template v-if="me.position"> · {{ t('live.place', { n: me.position }) }}</template>
        </p>
        <p v-else class="text">{{ t('live.noPoints') }}</p>
        <p class="only">🔒 {{ t('live.onlyYou') }}</p>
      </div>
    </section>

    <LiveTop v-if="state.top?.length" :top="state.top" :more="state.top_more" :me-id="me.id" :big="big" />
    <LiveReactions />

    <div class="actions">
      <button v-if="me.host" type="button" class="btn btn-lg btn-green" :disabled="!live.connected" data-testid="live-again" @click="live.again()">
        {{ t('live.again') }}
      </button>
      <p v-else-if="state.host_away" class="text" data-testid="live-host-away">{{ t('live.hostAway') }}</p>
      <p v-else-if="hostName" class="text">{{ t('live.waitAgain', { name: hostName }) }}</p>
      <button type="button" class="btn btn-ghost" data-testid="live-leave" @click="emit('leave')">{{ t('live.leave') }}</button>
    </div>
    <aside v-if="me.guest" class="card invite" aria-labelledby="live-account" data-testid="live-account">
      <h2 id="live-account" class="mine-title">{{ t('live.accountTitle') }}</h2>
      <p class="text">{{ t('live.accountText') }}</p>
      <RouterLink to="/register" class="btn btn-ghost">{{ t('live.accountButton') }}</RouterLink>
    </aside>
    <details v-if="me.host && state.players" class="card">
      <summary>{{ t('live.players') }}</summary>
      <LivePlayers :players="state.players" :me-id="me.id" host :disabled="!live.connected" @remove="live.remove" />
    </details>
  </div>
</template>

<style scoped>
.results {
  display: grid;
  gap: 1rem;
  min-width: 0;
}
.head {
  text-align: center;
}
.cup {
  margin: 0;
  font-size: 3.2rem;
  line-height: 1.2;
}
.title {
  font-size: clamp(1.5rem, 6vw, 2.2rem);
  overflow-wrap: anywhere;
}
.title:focus {
  outline: none;
}
.text {
  margin: 0;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.mine {
  margin-top: 1rem;
  padding: 0.75rem;
  border-radius: 14px;
  background: var(--c-surface-2);
}
.mine-title {
  margin: 0;
  font-size: 1rem;
}
.mine-n {
  margin: 0;
  font-size: 1.4rem;
  font-weight: 900;
}
.only {
  margin: 0.2rem 0 0;
  font-size: 0.88rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.invite {
  display: grid;
  justify-items: center;
  gap: 0.5rem;
  text-align: center;
}
.actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 0.75rem;
  text-align: center;
}
summary {
  min-height: 44px;
  font-weight: 800;
  cursor: pointer;
}
@media (min-width: 760px) {
  .big .title {
    font-size: clamp(2.4rem, 4.5vw, 5rem);
  }
}
</style>
