<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { api, ApiError } from '@/api/client'
import type { LivePreview } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useLiveStore } from '@/stores/live'
import { isOffline, onReconnect } from '@/offline/connectivity'
import { announce } from '@/composables/useAnnouncer'
import { useLeaveGuard } from '@/composables/useLeaveGuard'
import { useLiveTopics } from '@/composables/useLiveTopics'
import { useWakeLock } from '@/composables/useWakeLock'
import { leavesFreely } from '@/utils/leave'
import { CLOSE, PACE_SECONDS, REASON_CLOSE, closeKey, guestRefusal, isLiveCode, isMatchPhase, isWarmupPhase, liveCode, liveErrorKey, refusalKey } from '@/utils/live'
import Avatar from '@/components/Avatar.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import LiveAsk from '@/components/live/LiveAsk.vue'
import LiveControls from '@/components/live/LiveControls.vue'
import LiveLobby from '@/components/live/LiveLobby.vue'
import LiveResults from '@/components/live/LiveResults.vue'
import LiveReveal from '@/components/live/LiveReveal.vue'
import LiveWarmup from '@/components/live/LiveWarmup.vue'

/**
 * One Live Match room (cycle 51): the preview with "Join" (a link never joins by itself; a room I
 * am already in opens at once), then whatever phase the server says, and why it closed.
 *
 * Without an account (cycle 52) a room open to guests is seen and played here just the same; for
 * any other room the server says 401, whether it exists or not, and we ask to log in.
 */
const props = defineProps<{ code: string }>()
const { t } = useI18n()
const router = useRouter()
const auth = useAuthStore()
const live = useLiveStore()
const { topicName } = useLiveTopics()

const room = liveCode(props.code)
const preview = ref<LivePreview | null>(null)
const loading = ref(false)
const loadError = ref<unknown>(null)
/** A guest is getting a place: the server's answer decides. */
const entering = ref(false)
/** Why a guest did not get it, as a close code. */
const refused = ref<number | null>(null)
/** I have been in as a guest: if the room is gone say so, there is nothing to log in for. */
let wasGuest = false
let alive = true
const loginLink = { name: 'login', query: { redirect: `/live/${room}` } }
const isGuest = computed(() => state.value?.me.guest ?? !auth.isLoggedIn)

const state = computed(() => live.state)
const phase = computed(() => state.value?.phase ?? null)
const playing = computed(() => live.status !== 'closed' && isMatchPhase(phase.value))
/** The host's big screen uses the width of the projector. */
const wide = computed(() => !!state.value && !state.value.me.plays && live.status !== 'closed')

async function load() {
  if (loading.value) return
  live.disconnect()
  loading.value = true
  loadError.value = preview.value = refused.value = null
  const account = auth.isLoggedIn
  let inside = false
  try {
    const [p, mine] = await Promise.all([api.livePreview(room), account ? api.liveMine().catch(() => null) : null])
    if (!alive) return
    live.skills = p.skills ?? null
    preview.value = p
    // a guest who reloads, or who left a match and may still return (nobody new comes in after the start)
    inside = account ? mine === room : p.member || (p.can_join && p.phase !== 'lobby')
  } catch (e) {
    if (!alive) return
    if (account || !(e instanceof ApiError && e.code === 'unauthorized')) loadError.value = e
    else if (wasGuest) refused.value = CLOSE.notFound
    // the login says why: whoever has the link expected to play (cycle 54)
    else void router.replace({ ...loginLink, query: { ...loginLink.query, account: 'live' } })
  } finally {
    loading.value = false
  }
  if (inside) void join()
}
async function join() {
  if (auth.isLoggedIn) {
    live.connect(room)
    return
  }
  if (entering.value) return
  entering.value = true
  try {
    await api.liveGuest(room)
    if (!alive) return
    wasGuest = true
    live.connect(room, true)
  } catch (e) {
    if (!alive) return
    if (e instanceof ApiError && e.code === 'already_logged_in') {
      // logged in meanwhile in another tab: the account plays
      await auth.refresh()
      if (alive) void load()
      return
    }
    refused.value = guestRefusal(e)
    if (refused.value == null) loadError.value = e
  } finally {
    entering.value = false
  }
}

onMounted(() => {
  if (isLiveCode(room)) void load()
})
const stopReconnect = onReconnect(() => {
  if (loadError.value) void load()
})
onBeforeUnmount(() => {
  alive = false
  stopReconnect()
  live.disconnect()
})
useWakeLock(playing)

/** Why there is no way in: the server closed it, or the preview says so. */
const closed = computed<number | null>(() => {
  if (!isLiveCode(room)) return CLOSE.notFound
  if (live.status === 'closed') return live.closeCode
  if (refused.value != null) return refused.value
  if (live.status !== 'idle' || !preview.value || preview.value.can_join) return null
  return REASON_CLOSE[preview.value.reason ?? ''] ?? CLOSE.locked
})
const closedAction = computed(() => {
  if (closed.value === CLOSE.replaced) return 'live.playHere'
  if (closed.value === CLOSE.full || closed.value === CLOSE.locked || closed.value === CLOSE.tooMany) return 'common.retry'
  return null
})
function logInAgain() {
  auth.setUser(null)
  void router.push(loginLink)
}

// ---------------------------------------------------------------- news
const notice = ref('')
let noticeTimer: ReturnType<typeof setTimeout> | undefined
watch(
  () => state.value?.me.host,
  (host, before) => {
    if (!host || before !== false) return
    notice.value = t('live.nowHost')
    void announce(notice.value)
    clearTimeout(noticeTimer)
    noticeTimer = setTimeout(() => (notice.value = ''), 8000)
  },
)
onBeforeUnmount(() => clearTimeout(noticeTimer))
watch(
  () => live.status,
  (now, before) => {
    if (now === 'open' && before === 'reconnecting') void announce(t('live.backAgain'))
  },
)

// Logged in from another tab while playing as a guest: the server already counts the account.
watch(
  () => state.value?.me.guest === false && !auth.isLoggedIn,
  (on) => {
    if (on) void auth.refresh()
  },
)

// ---------------------------------------------------------------- leaving
const { quitOpen, confirmQuit, cancelQuit } = useLeaveGuard({
  ask: (to) =>
    playing.value &&
    // a guest has no session that could end: always asked
    (isGuest.value || !leavesFreely(auth.isLoggedIn, to.name)) &&
    !(to.name === 'live-room' && liveCode(String(to.params.code)) === room),
  home: () => exit.value.to,
  // a link to another room (the Android app opens them here)
  sameScreen: true,
})
/** Where one goes from here; the Live Match page needs an account. */
const exit = computed(() =>
  auth.isLoggedIn ? { to: { name: 'live' }, text: t('live.toLive') } : { to: { name: 'home' }, text: t('common.goHome') },
)
const quit = () => router.push(exit.value.to)

const askLeave = ref(false)
/** The host goes and nobody else here has an account: the server closes the room. */
const closesOnLeave = computed(
  () => !!state.value?.settings.guests && !state.value.players?.some((p) => !p.host && p.connected && !p.guest),
)
function leave() {
  if (state.value?.me.host && phase.value === 'lobby' && !askLeave.value) {
    askLeave.value = true
    return
  }
  askLeave.value = false
  live.leave()
  void quit()
}
</script>

<template>
  <div class="room" :class="{ wide }" :data-phase="phase ?? undefined" :data-status="live.status">
    <!-- Over, or no way in -->
    <section v-if="closed" class="card center" data-testid="live-closed" :data-close="closed">
      <p class="big-emoji" aria-hidden="true">🚪</p>
      <h1 class="title" role="alert">{{ t(closeKey(closed)) }}</h1>
      <div class="row">
        <button v-if="closed === CLOSE.session" type="button" class="btn" @click="logInAgain">{{ t('nav.login') }}</button>
        <button v-else-if="closedAction" type="button" class="btn" data-testid="live-retry" @click="closed === CLOSE.replaced ? join() : load()">
          {{ t(closedAction) }}
        </button>
        <RouterLink :to="exit.to" class="btn btn-ghost" data-testid="live-exit">{{ exit.text }}</RouterLink>
      </div>
    </section>

    <section v-else-if="loadError" class="card center" data-testid="live-load-error">
      <p class="big-emoji" aria-hidden="true">{{ isOffline ? '📡' : '🔍' }}</p>
      <h1 class="title" role="alert">{{ isOffline ? t('live.offlineTitle') : t(liveErrorKey(loadError)) }}</h1>
      <p v-if="isOffline" class="lead">{{ t('live.offlineText') }}</p>
      <div class="row">
        <button type="button" class="btn" @click="load">{{ t('common.retry') }}</button>
        <RouterLink :to="exit.to" class="btn btn-ghost">{{ exit.text }}</RouterLink>
      </div>
    </section>

    <!-- In the room -->
    <template v-else-if="state">
      <p v-if="!live.connected && (!playing || isWarmupPhase(state.phase))" class="notice" role="status" data-testid="live-reconnecting">
        {{ t('live.reconnecting') }} {{ t('live.safe') }}
      </p>
      <p v-if="notice" class="notice" data-testid="live-notice">⭐ {{ notice }}</p>
      <p v-if="live.refusal" class="refusal" role="alert" data-testid="live-refusal">{{ t(refusalKey(live.refusal)) }}</p>

      <LiveLobby v-if="state.phase === 'lobby'" :state="state" @leave="leave" />
      <LiveWarmup v-else-if="isWarmupPhase(state.phase)" :key="state.phase" :state="state" :ends-at="live.endsAt" />
      <LiveAsk
        v-else-if="state.phase === 'question' && state.question"
        :key="`${state.round}-${state.question.id}`"
        :state="state"
        :paused="quitOpen"
        @quit="quit"
      />
      <LiveReveal v-else-if="state.phase === 'reveal'" :key="`r${state.round}`" :state="state" @quit="quit" />
      <LiveResults v-else-if="state.phase === 'results'" :state="state" @leave="leave" />

      <LiveControls v-if="state.me.host && playing" :state="state" />
    </template>

    <!-- Before joining -->
    <section v-else-if="preview && live.status === 'idle' && !entering" class="card center" data-testid="live-preview">
      <template v-if="preview.names_hidden ?? preview.guests">
        <p class="big-emoji" aria-hidden="true">🎯</p>
        <h1 class="title">{{ t('live.invited') }}</h1>
      </template>
      <template v-else>
        <Avatar class="host-avatar" :avatar="preview.host.avatar" :seed="preview.host.name" size="lg" />
        <h1 class="title">{{ t('live.invites', { name: preview.host.name }) }}</h1>
      </template>
      <p v-if="preview.players" class="lead">{{ t('live.inRoom', { n: preview.players }, preview.players) }}</p>
      <ul class="topics">
        <li v-for="id in preview.skill_ids" :key="id">{{ topicName(id) }}</li>
      </ul>
      <p class="lead">
        {{ t('live.questions', { n: preview.questions }) }} · {{ t('live.perQuestion', { n: PACE_SECONDS[preview.pace].question }) }}
      </p>
      <p v-if="preview.names_hidden ?? preview.guests" class="lead hidden-names" data-testid="live-names-hidden">{{ t('live.namesHidden') }}</p>
      <button v-if="auth.isLoggedIn" type="button" class="btn btn-lg btn-green" data-testid="live-join" @click="join">{{ t('live.join') }}</button>
      <div v-else class="row">
        <button type="button" class="btn btn-lg btn-green" data-testid="live-play-guest" @click="join">{{ t('live.playAsGuest') }}</button>
        <RouterLink :to="loginLink" class="btn btn-lg btn-ghost" data-testid="live-login">{{ t('live.logIn') }}</RouterLink>
      </div>
    </section>

    <div v-else class="loading" role="status">
      <span class="spinner" />{{ live.status === 'reconnecting' ? t('live.reconnecting') : live.status === 'connecting' || entering ? t('live.entering') : t('common.loading') }}
    </div>

    <ConfirmDialog
      :open="quitOpen"
      :title="t('live.quitTitle')"
      :message="isGuest ? t('live.quitTextGuest') : t('live.quitText')"
      :confirm-label="t('live.quit')"
      @confirm="confirmQuit"
      @cancel="cancelQuit"
    />
    <ConfirmDialog
      :open="askLeave"
      :title="t('live.leaveTitle')"
      :message="t(closesOnLeave ? 'live.leaveTextClose' : 'live.leaveText')"
      :confirm-label="t('live.leave')"
      @confirm="leave"
      @cancel="askLeave = false"
    />
  </div>
</template>

<style scoped src="@/styles/play.css"></style>
<style scoped>
.room {
  max-width: 760px;
  margin: 0 auto;
  display: grid;
  gap: 1rem;
  min-width: 0;
}
@media (min-width: 760px) {
  /* wider than the app's column: a projector in a classroom */
  .wide {
    max-width: none;
    margin-inline: calc(50% - min(47vw, 900px));
  }
}
.title {
  font-size: clamp(1.4rem, 5vw, 2rem);
  overflow-wrap: anywhere;
}
.lead {
  margin: 0;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.host-avatar {
  margin: 0 auto 0.5rem;
}
.topics {
  list-style: none;
  margin: 0.75rem 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.4rem;
}
.topics li {
  padding: 0.25rem 0.8rem;
  border-radius: 999px;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  font-weight: 800;
  overflow-wrap: anywhere;
  min-width: 0;
}
.topics + .lead,
.hidden-names {
  margin-bottom: 1rem;
}
.notice {
  margin: 0;
  text-align: center;
}
.refusal {
  margin: 0;
  padding: 0.7rem 1rem;
  border-radius: 14px;
  background: var(--c-red-soft);
  color: var(--c-red-ink);
  font-weight: 800;
}
</style>
