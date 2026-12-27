<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { LiveSettings, LiveState } from '@/api/types'
import { announce } from '@/composables/useAnnouncer'
import { useLiveTopics } from '@/composables/useLiveTopics'
import { useScreenTitle } from '@/composables/useScreenTitle'
import { useAuthStore } from '@/stores/auth'
import { useLiveStore } from '@/stores/live'
import { LIVE_MIN_PLAYERS, PACE_SECONDS, readyPlayers } from '@/utils/live'
import LiveFace from './LiveFace.vue'
import LivePlayers from './LivePlayers.vue'
import LiveSettingsForm from './LiveSettingsForm.vue'
import LiveShare from './LiveShare.vue'

/** The waiting room: how to come in, who is here, what will be played and the host's controls. */
const props = defineProps<{ state: LiveState }>()
const emit = defineEmits<{ leave: [] }>()
const { t } = useI18n()
const live = useLiveStore()
const auth = useAuthStore()
const { topicName } = useLiveTopics()
useScreenTitle()

const me = computed(() => props.state.me)
const players = computed(() => props.state.players ?? [])
const myAvatar = computed(() => players.value.find((p) => p.id === me.value.id)?.avatar)
const hostName = computed(() => players.value.find((p) => p.host)?.name ?? '')
const enough = computed(() => readyPlayers(players.value) >= LIVE_MIN_PLAYERS)
const minutes = computed(() => (props.state.expires_in_ms == null ? null : Math.max(1, Math.ceil(props.state.expires_in_ms / 60_000))))

/** Whoever does not run the match waits for the host, or for one to come back (cycle 52). */
const lead = computed(() => {
  if (me.value.host) return t('live.lobbyHost')
  return props.state.host_away ? t('live.hostAway') : t('live.lobbyWait', { name: hostName.value })
})
onMounted(() => {
  if (live.seenAs) void announce(t('live.youAre', { name: live.seenAs }))
})

const editing = ref(false)
function save(s: LiveSettings) {
  if (live.configure(s)) editing.value = false
}
watch(
  () => me.value.host,
  (host) => {
    if (!host) editing.value = false
  },
)

// Who comes and goes is said once things calm down, and only as a number: a class is thirty names.
let calm: ReturnType<typeof setTimeout> | undefined
watch(
  () => props.state.player_count,
  () => {
    clearTimeout(calm)
    calm = setTimeout(() => void announce(t('live.inRoom', { n: props.state.player_count }, props.state.player_count)), 2500)
  },
)
onBeforeUnmount(() => clearTimeout(calm))
</script>

<template>
  <div class="lobby" data-testid="live-lobby">
    <header class="head">
      <h1 ref="titleEl" tabindex="-1">{{ t('live.lobby') }}</h1>
      <p class="lead" :data-testid="state.host_away ? 'live-host-away' : undefined">{{ lead }}</p>
    </header>

    <section v-if="live.seenAs" class="card who" data-testid="live-who">
      <LiveFace :id="me.id" :name="live.seenAs" :avatar="myAvatar" size="md" />
      <div class="who-text">
        <p class="who-name" data-testid="live-you-are">{{ t('live.youAre', { name: live.seenAs }) }}</p>
        <p class="note">{{ t('live.namesHidden') }}</p>
        <template v-if="!me.guest">
          <label class="switch-row">
            <input
              type="checkbox"
              class="switch"
              role="switch"
              :checked="me.shows_name"
              :disabled="!live.connected"
              aria-describedby="live-show-name"
              data-testid="live-show-name"
              @change="live.showName(!me.shows_name)"
            />
            <span>{{ t('live.showName') }}</span>
          </label>
          <p id="live-show-name" class="note">{{ t('live.showNameHint', { name: auth.user?.username ?? '' }) }}</p>
        </template>
      </div>
    </section>

    <LiveShare :code="state.code" :big="!me.plays" :guests="!!state.settings.guests" :locked="state.locked" :listed="!!state.settings.open" />

    <div v-if="me.host && !editing" class="start card">
      <button type="button" class="btn btn-lg btn-green btn-block" :disabled="!enough || !live.connected" aria-describedby="live-need" data-testid="live-start" @click="live.start()">
        {{ t('live.start') }}
      </button>
      <p id="live-need" class="note">
        <template v-if="!enough">{{ t('live.needPlayers', { n: LIVE_MIN_PLAYERS }) }}</template>
        <template v-else-if="minutes">{{ t('live.expires', { n: minutes }, minutes) }}</template>
      </p>
      <label class="switch-row">
        <input
          type="checkbox"
          class="switch"
          role="switch"
          :checked="state.locked"
          :disabled="!live.connected"
          data-testid="live-lock"
          @change="live.lock(!state.locked)"
        />
        <span>{{ t('live.lock') }}</span>
      </label>
      <label v-if="live.hidden" class="switch-row">
        <input
          type="checkbox"
          class="switch"
          role="switch"
          :checked="state.settings.open"
          :disabled="!live.connected"
          data-testid="live-open"
          @change="live.openToAll(!state.settings.open)"
        />
        <span>{{ t('live.openSwitch') }}</span>
      </label>
    </div>
    <p v-else-if="state.locked" class="note locked">🔒 {{ t('live.locked') }}</p>

    <section class="card" :aria-label="t('live.players')">
      <h2>{{ t('live.players') }} <span class="count" data-testid="live-count">{{ state.player_count }}/{{ state.max_players }}</span></h2>
      <p v-if="live.hidden && me.host && !state.locked" class="note remind" data-testid="live-lock-reminder">
        {{ t('live.lockReminder', { lock: t('live.lock') }) }}
      </p>
      <LivePlayers :players="players" :me-id="me.id" :host="me.host" :disabled="!live.connected" @remove="live.remove" />
    </section>

    <section class="card">
      <h2>{{ t('live.match') }}</h2>
      <LiveSettingsForm
        v-if="editing"
        :initial="state.settings"
        :submit-label="t('live.save')"
        :disabled="!live.connected"
        cancellable
        @submit="save"
        @cancel="editing = false"
      />
      <template v-else>
        <p class="facts">
          {{ t('live.questions', { n: state.settings.questions }) }} ·
          {{ t(`live.paces.${state.settings.pace}`) }} ({{ t('live.perQuestion', { n: PACE_SECONDS[state.settings.pace].question }) }})
        </p>
        <ul class="topics" data-testid="live-topics">
          <li v-for="x in state.topics ?? []" :key="x.skill_id">
            <span class="topic">{{ topicName(x.skill_id) }}</span>
            <span v-if="me.plays && x.new_to_me" class="tag">{{ t('live.newToYou') }}</span>
            <span v-if="me.host && x.new_to" class="tag">{{ t('live.newTo', { n: x.new_to }, x.new_to) }}</span>
          </li>
        </ul>
        <button v-if="me.host" type="button" class="btn btn-ghost" data-testid="live-change" @click="editing = true">{{ t('live.change') }}</button>
      </template>
    </section>

    <button type="button" class="btn-link leave" data-testid="live-leave" @click="emit('leave')">{{ t('live.leave') }}</button>
  </div>
</template>

<style scoped src="@/styles/switch.css"></style>
<style scoped>
.lobby {
  display: grid;
  gap: 1rem;
  min-width: 0;
}
.head {
  text-align: center;
}
.head h1:focus {
  outline: none;
}
.lead {
  margin: 0;
  font-weight: 700;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
.start {
  display: grid;
  gap: 0.35rem;
}
.note {
  margin: 0;
  text-align: center;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.note:empty {
  display: none;
}
.who {
  display: flex;
  align-items: flex-start;
  gap: 0.75rem;
}
.who-text {
  min-width: 0;
}
.who .note,
.remind {
  text-align: left;
}
.who-name {
  margin: 0;
  font-size: 1.4rem;
  font-weight: 900;
  line-height: 1.2;
}
.remind {
  margin-bottom: 0.6rem;
}
.start .switch-row {
  justify-content: center;
}
h2 {
  margin: 0 0 0.6rem;
  font-size: 1.15rem;
}
.count {
  font-family: var(--font-num);
  color: var(--c-ink-soft);
}
.facts {
  margin: 0 0 0.5rem;
  font-weight: 700;
}
.topics {
  list-style: none;
  margin: 0 0 0.75rem;
  padding: 0;
  display: grid;
  gap: 0.4rem;
}
.topics li {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem 0.5rem;
  padding: 0.45rem 0.75rem;
  border-radius: 12px;
  background: var(--c-surface-2);
  min-width: 0;
}
.topic {
  font-weight: 800;
  overflow-wrap: anywhere;
}
.tag {
  padding: 0.1rem 0.55rem;
  border-radius: 999px;
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
  font-size: 0.85rem;
  font-weight: 700;
}
.leave {
  justify-self: center;
}
</style>
