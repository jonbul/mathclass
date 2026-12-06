<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api, ApiError } from '@/api/client'
import type { Duel, DuelStats, Friend, IncomingRequest, OutgoingRequest } from '@/api/types'
import { useRouter } from 'vue-router'
import { headToHead, waitingCount } from '@/utils/duels'
import ChallengeDialog from '@/components/ChallengeDialog.vue'
import { useAuthStore } from '@/stores/auth'
import { useL10n } from '@/composables/useL10n'
import { formatDate } from '@/utils/format'
import { activeDateIso, addFriendErrorKey, normalizeUsername, REQUEST_ACTION_OVERRIDES } from '@/utils/friends'
import type { ErrorOverrides } from '@/utils/errors'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'

/**
 * Friends: add by exact username, answer requests, see friends' numbers.
 * Only usernames and numbers are ever shown; there is no chat or free text between users.
 */
const { t } = useI18n()
const { locale } = useL10n()
const auth = useAuthStore()
const router = useRouter()

const friends = ref<Friend[]>([])
const incoming = ref<IncomingRequest[]>([])
const outgoing = ref<OutgoingRequest[]>([])
const loading = ref(true)
const loadError = ref<unknown>(null)
/** Last success message (announced politely). */
const flash = ref('')
/** Error of an accept/decline/cancel/remove action. */
const actionError = ref<unknown>(null)
/** Wording of `actionError` for the action that failed (stale request vs. removed friend). */
const actionOverrides = ref<ErrorOverrides | undefined>(undefined)
/** Key of the row whose action is running (`in-12`, `out-13`, `fr-ana`). */
const busy = ref<string | null>(null)

const sortFriends = (list: Friend[]) =>
  [...list].sort(
    (a, b) => b.weekly_xp - a.weekly_xp || a.username.toLowerCase().localeCompare(b.username.toLowerCase()),
  )

// ---- duels (cycle 12): the record per friend, what waits for you, "Challenge" ----
const duels = ref<Duel[]>([])
const duelStats = ref<DuelStats | null>(null)
const duelsWaiting = computed(() => waitingCount(duels.value))
/** The friend's open duel with you, if any (one per pair). */
const openDuelWith = (f: Friend) =>
  duels.value.find((d) => (d.status === 'pending' || d.status === 'active') && d.friend.username.toLowerCase() === f.username.toLowerCase()) ?? null
async function loadDuels() {
  try {
    const r = await api.duels()
    duels.value = r.duels
    duelStats.value = r.stats
    auth.setDuelsWaiting(r.waiting ?? waitingCount(r.duels))
  } catch {
    /* the friends list works without duels */
  }
}
const challengeFor = ref<string | null>(null)
function onDuelCreated(d: Duel) {
  challengeFor.value = null
  router.push({ name: 'duel', params: { id: d.id } })
}

async function load() {
  loading.value = true
  loadError.value = null
  loadDuels()
  try {
    const [f, r] = await Promise.all([api.friends(), api.friendRequests()])
    friends.value = sortFriends(f)
    incoming.value = r.incoming
    outgoing.value = r.outgoing
    auth.setIncomingFriendRequests(r.incoming.length)
  } catch (e) {
    loadError.value = e
  } finally {
    loading.value = false
  }
}
onMounted(load)

// ---- add by username ----
const username = ref('')
const touched = ref(false)
const sending = ref(false)
const addErrorKey = ref<string | null>(null)
const normalized = computed(() => normalizeUsername(username.value))
const showInvalid = computed(() => touched.value && username.value.trim() !== '' && !normalized.value)

function onUsernameInput(e: Event) {
  username.value = (e.target as HTMLInputElement).value
  addErrorKey.value = null
}

async function add() {
  touched.value = true
  flash.value = ''
  addErrorKey.value = null
  const name = normalized.value
  if (!name) {
    addErrorKey.value = 'friends.invalidUsername'
    return
  }
  if (sending.value) return
  sending.value = true
  try {
    const r = await api.sendFriendRequest(name)
    if (r && r.status === 'accepted' && r.friend) {
      friends.value = sortFriends([r.friend, ...friends.value.filter((f) => f.username !== r.friend.username)])
      const gone = incoming.value.filter((x) => x.username.toLowerCase() !== r.friend.username.toLowerCase())
      incoming.value = gone
      auth.setIncomingFriendRequests(gone.length)
      flash.value = t('friends.nowFriends', { name: r.friend.username })
    } else if (r && r.status === 'pending' && r.request) {
      outgoing.value = [r.request, ...outgoing.value.filter((x) => x.id !== r.request.id)]
      flash.value = t('friends.sent', { name: r.request.username })
    } else {
      await load()
      flash.value = t('friends.sent', { name })
    }
    username.value = ''
    touched.value = false
  } catch (e) {
    addErrorKey.value = addFriendErrorKey(e)
  } finally {
    sending.value = false
  }
}

// ---- answer / cancel / remove ----
async function run(key: string, fn: () => Promise<void>, overrides?: ErrorOverrides) {
  if (busy.value) return
  busy.value = key
  actionError.value = null
  actionOverrides.value = overrides
  flash.value = ''
  try {
    await fn()
  } catch (e) {
    actionError.value = e
    // The request/friendship changed elsewhere (answered, cancelled, removed): show the truth.
    if (e instanceof ApiError && (e.code === 'not_found' || e.code === 'forbidden')) await load()
  } finally {
    busy.value = null
  }
}

function dropIncoming(id: number) {
  incoming.value = incoming.value.filter((x) => x.id !== id)
  auth.setIncomingFriendRequests(incoming.value.length)
}

const accept = (r: IncomingRequest) =>
  run(`in-${r.id}`, async () => {
    const f = await api.acceptFriendRequest(r.id)
    dropIncoming(r.id)
    if (f && typeof f === 'object' && 'username' in f) {
      friends.value = sortFriends([f, ...friends.value.filter((x) => x.username !== f.username)])
    } else friends.value = sortFriends(await api.friends())
    flash.value = t('friends.accepted', { name: r.username })
  }, REQUEST_ACTION_OVERRIDES)

const decline = (r: IncomingRequest) =>
  run(`in-${r.id}`, async () => {
    await api.declineFriendRequest(r.id)
    dropIncoming(r.id)
    flash.value = t('friends.declined', { name: r.username })
  }, REQUEST_ACTION_OVERRIDES)

const cancel = (r: OutgoingRequest) =>
  run(`out-${r.id}`, async () => {
    await api.cancelFriendRequest(r.id)
    outgoing.value = outgoing.value.filter((x) => x.id !== r.id)
    flash.value = t('friends.cancelled', { name: r.username })
  }, REQUEST_ACTION_OVERRIDES)

const toRemove = ref<Friend | null>(null)
function confirmRemove() {
  const f = toRemove.value
  toRemove.value = null
  if (!f) return
  run(`fr-${f.username}`, async () => {
    await api.removeFriend(f.username)
    friends.value = friends.value.filter((x) => x.username !== f.username)
    // unfriending cancels the open duels between the two (docs/API.md)
    const gone = f.username.toLowerCase()
    duels.value = duels.value.map((d) =>
      d.friend.username.toLowerCase() === gone && (d.status === 'pending' || d.status === 'active')
        ? { ...d, status: 'cancelled', action: 'none', end_reason: 'unfriended' }
        : d,
    )
    auth.setDuelsWaiting(waitingCount(duels.value))
    flash.value = t('friends.removed', { name: f.username })
  })
}

const lastActive = (f: Friend) => {
  const iso = activeDateIso(f.last_active_date)
  return iso ? t('friends.lastActive', { date: formatDate(iso, locale.value) }) : t('friends.neverActive')
}
</script>

<template>
  <div class="friends-page">
    <header class="head">
      <h1>{{ t('friends.title') }}</h1>
      <p class="muted">{{ t('friends.subtitle') }}</p>
    </header>

    <p class="sr-only" role="status" aria-live="polite">{{ flash }}</p>
    <p v-if="flash" class="flash" aria-hidden="true">✓ {{ flash }}</p>
    <ErrorAlert :error="actionError" :overrides="actionOverrides" />

    <RouterLink to="/duels" class="card duels-card" :class="{ hot: duelsWaiting > 0 }" data-testid="duels-card">
      <span class="duels-icon" aria-hidden="true">⚔️</span>
      <span class="duels-text">
        <strong>{{ t('duels.title') }}</strong>
        <span class="small">
          {{ duelsWaiting > 0 ? t('duels.waitingForYou', { n: duelsWaiting }, duelsWaiting) : t('duels.cardHint') }}
        </span>
      </span>
      <span v-if="duelsWaiting > 0" class="count" data-testid="duels-waiting">{{ duelsWaiting }}</span>
      <span class="chev" aria-hidden="true">›</span>
    </RouterLink>

    <section v-if="incoming.length" class="card incoming" aria-labelledby="fr-in-title" data-testid="incoming">
      <h2 id="fr-in-title">
        {{ t('friends.incomingTitle') }} <span class="count">{{ incoming.length }}</span>
      </h2>
      <ul class="rows">
        <li v-for="r in incoming" :key="r.id" class="row">
          <span class="who">
            <span class="avatar" aria-hidden="true">{{ r.username.slice(0, 1).toUpperCase() }}</span>
            <span class="who-text">
              <strong class="name">{{ r.username }}</strong>
              <span class="muted small">
                <span class="lvl">{{ t('nav.levelShort', { n: r.level }) }}</span> {{ t('friends.wantsToBeFriends') }}
              </span>
            </span>
          </span>
          <span class="row-actions">
            <button
              type="button"
              class="btn btn-green btn-sm"
              :disabled="busy !== null"
              :aria-label="t('friends.acceptFor', { name: r.username })"
              data-action="accept"
              @click="accept(r)"
            >
              {{ t('friends.accept') }}
            </button>
            <button
              type="button"
              class="btn btn-ghost btn-sm"
              :disabled="busy !== null"
              :aria-label="t('friends.declineFor', { name: r.username })"
              data-action="decline"
              @click="decline(r)"
            >
              {{ t('friends.decline') }}
            </button>
          </span>
        </li>
      </ul>
    </section>

    <section class="card add" aria-labelledby="fr-add-title">
      <h2 id="fr-add-title">{{ t('friends.addTitle') }}</h2>
      <form class="add-form" novalidate @submit.prevent="add">
        <div class="field">
          <label for="fr-username">{{ t('friends.addLabel') }}</label>
          <div class="add-row">
            <input
              id="fr-username"
              class="input"
              type="text"
              name="username"
              :value="username"
              autocomplete="off"
              autocapitalize="none"
              spellcheck="false"
              maxlength="24"
              enterkeyhint="send"
              :aria-invalid="showInvalid || addErrorKey ? 'true' : 'false'"
              aria-describedby="fr-hint fr-add-error"
              @input="onUsernameInput"
              @blur="touched = username.trim() !== ''"
            />
            <button type="submit" class="btn" :disabled="sending">
              {{ sending ? t('friends.sending') : t('friends.addSubmit') }}
            </button>
          </div>
          <p id="fr-hint" class="hint">{{ t('friends.addHint') }}</p>
          <p id="fr-add-error" class="field-error" role="alert">
            <template v-if="addErrorKey">{{ t(addErrorKey) }}</template>
            <template v-else-if="showInvalid">{{ t('friends.invalidUsername') }}</template>
          </p>
        </div>
      </form>
      <p class="muted small privacy">🔒 {{ t('friends.privacy') }}</p>
    </section>

    <section aria-labelledby="fr-list-title" class="list-section">
      <div class="list-head">
        <h2 id="fr-list-title">{{ t('friends.listTitle') }}</h2>
        <RouterLink :to="{ path: '/leaderboard', query: { scope: 'friends' } }" class="lb-link">
          {{ t('friends.seeLeaderboard') }}
        </RouterLink>
      </div>
      <div v-if="loading && !friends.length" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
      <ErrorAlert v-else-if="loadError" :error="loadError" retry @retry="load" />
      <p v-else-if="!friends.length" class="card muted empty">{{ t('friends.empty') }}</p>
      <ul v-if="friends.length" class="friends" data-testid="friends">
        <li v-for="f in friends" :key="f.username" class="card friend">
          <div class="friend-head">
            <span class="avatar" aria-hidden="true">{{ f.username.slice(0, 1).toUpperCase() }}</span>
            <div class="who-text">
              <h3 class="name">{{ f.username }}</h3>
              <span class="muted small">{{ lastActive(f) }}</span>
            </div>
            <span class="level-box" :title="`${f.xp} XP`">{{ t('nav.levelShort', { n: f.level }) }}</span>
          </div>
          <dl class="stats">
            <div class="stat s-week">
              <dt>{{ t('friends.weeklyXp') }}</dt>
              <dd>{{ f.weekly_xp }}</dd>
            </div>
            <div class="stat s-xp">
              <dt>{{ t('friends.xp') }}</dt>
              <dd>{{ f.xp }}</dd>
            </div>
            <div class="stat s-streak">
              <dt>{{ t('friends.streak') }}</dt>
              <dd><span aria-hidden="true">🔥</span> {{ t('common.days', { n: f.streak_days }, f.streak_days) }}</dd>
            </div>
            <div class="stat s-stars">
              <dt>{{ t('friends.stars') }}</dt>
              <dd><span aria-hidden="true">★</span> {{ f.stars_total }}</dd>
            </div>
            <div class="stat s-badges">
              <dt>{{ t('friends.badges') }}</dt>
              <dd>{{ f.badges_count }}</dd>
            </div>
          </dl>
          <div class="duel-line">
            <span v-if="duelStats" class="h2h" data-testid="h2h">
              ⚔️ {{ t('duels.h2h', { ...headToHead(duelStats, f.username) }) }}
            </span>
            <RouterLink
              v-if="openDuelWith(f)"
              :to="{ name: 'duel', params: { id: openDuelWith(f)!.id } }"
              class="btn btn-sm btn-yellow"
              data-action="open-duel"
            >
              {{ t('duels.openDuel') }}
            </RouterLink>
            <button
              v-else
              type="button"
              class="btn btn-sm"
              :aria-label="t('duels.challengeFor', { name: f.username })"
              data-action="challenge"
              @click="challengeFor = f.username"
            >
              ⚔️ {{ t('duels.challenge') }}
            </button>
          </div>
          <div class="friend-foot">
            <span class="muted small">{{ t('friends.since', { date: formatDate(f.since, locale) }) }}</span>
            <button
              type="button"
              class="btn-link remove"
              :disabled="busy !== null"
              :aria-label="t('friends.removeFor', { name: f.username })"
              data-action="remove"
              @click="toRemove = f"
            >
              {{ t('friends.remove') }}
            </button>
          </div>
        </li>
      </ul>
    </section>

    <section v-if="outgoing.length" class="card outgoing" aria-labelledby="fr-out-title" data-testid="outgoing">
      <h2 id="fr-out-title">{{ t('friends.outgoingTitle') }}</h2>
      <ul class="rows">
        <li v-for="r in outgoing" :key="r.id" class="row">
          <span class="who">
            <span class="avatar small-avatar" aria-hidden="true">{{ r.username.slice(0, 1).toUpperCase() }}</span>
            <span class="who-text">
              <strong class="name">{{ r.username }}</strong>
              <span class="muted small">{{ t('friends.waiting') }}</span>
            </span>
          </span>
          <button
            type="button"
            class="btn btn-ghost btn-sm"
            :disabled="busy !== null"
            :aria-label="t('friends.cancelFor', { name: r.username })"
            data-action="cancel"
            @click="cancel(r)"
          >
            {{ t('friends.cancel') }}
          </button>
        </li>
      </ul>
    </section>

    <ConfirmDialog
      :open="toRemove !== null"
      :title="toRemove ? t('friends.removeTitle', { name: toRemove.username }) : ''"
      :message="toRemove ? t('friends.removeConfirm', { name: toRemove.username }) : ''"
      :confirm-label="t('friends.remove')"
      danger
      @confirm="confirmRemove"
      @cancel="toRemove = null"
    />

    <ChallengeDialog :friend="challengeFor" @close="challengeFor = null" @created="onDuelCreated" />
  </div>
</template>

<style scoped>
.friends-page {
  max-width: 760px;
  margin: 0 auto;
  display: grid;
  gap: 1rem;
  min-width: 0;
}
.head h1 {
  margin-bottom: 0.25rem;
}
h2 {
  margin: 0 0 0.6rem;
  font-size: 1.2rem;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.small {
  font-size: 0.88rem;
  font-weight: 700;
}
.flash {
  margin: 0;
  padding: 0.7rem 1rem;
  border-radius: 14px;
  background: var(--c-green-soft);
  color: var(--c-green-ink);
  font-weight: 800;
  overflow-wrap: anywhere;
}
.count {
  display: inline-grid;
  place-items: center;
  min-width: 1.6rem;
  height: 1.6rem;
  padding: 0 0.4rem;
  border-radius: 999px;
  background: #d81b60;
  color: #fff;
  font-size: 0.9rem;
  font-family: var(--font-num);
  vertical-align: middle;
}
.incoming {
  border-color: var(--c-pink-soft);
}
.rows {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.6rem;
}
.row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 0.5rem 0.75rem;
  padding: 0.5rem;
  border-radius: 14px;
  background: var(--c-surface-2);
}
.who {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  min-width: 0;
  flex: 1 1 10rem;
}
.who-text {
  display: grid;
  min-width: 0;
}
.name {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 900;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.row-actions {
  display: flex;
  gap: 0.5rem;
  flex-wrap: wrap;
}
.btn-sm {
  min-height: 44px;
  padding: 0.45rem 1rem;
  font-size: 0.95rem;
}
.avatar {
  flex: none;
  width: 44px;
  height: 44px;
  border-radius: 14px;
  display: grid;
  place-items: center;
  font-weight: 900;
  font-size: 1.3rem;
  color: #fff;
  background: linear-gradient(135deg, var(--c-primary), var(--c-pink));
}
.small-avatar {
  width: 36px;
  height: 36px;
  font-size: 1.05rem;
  border-radius: 12px;
}
.lvl {
  display: inline-block;
  font-size: 0.75rem;
  font-weight: 800;
  border-radius: 999px;
  padding: 0.05rem 0.5rem;
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
}
.add h2 {
  margin-bottom: 0.4rem;
}
.add-form {
  display: grid;
}
.add-row {
  display: flex;
  gap: 0.5rem;
  flex-wrap: wrap;
}
.add-row .input {
  flex: 1 1 12rem;
  min-width: 0;
}
.add-row .btn {
  flex: none;
}
.field-error:empty {
  display: none;
}
.privacy {
  margin-top: 0.75rem;
}
.list-section {
  display: grid;
  gap: 0.6rem;
  min-width: 0;
}
.list-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 0.25rem 0.75rem;
}
.list-head h2 {
  margin: 0;
}
.lb-link {
  min-height: 44px;
  display: inline-flex;
  align-items: center;
  font-weight: 800;
  color: var(--c-primary-dark);
}
.empty {
  font-weight: 700;
}
.friends {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.75rem;
}
.friend {
  display: grid;
  gap: 0.75rem;
  padding: 1rem;
  min-width: 0;
}
.friend-head {
  display: grid;
  grid-template-columns: auto 1fr auto;
  align-items: center;
  gap: 0.6rem;
}
.level-box {
  font-weight: 900;
  background: var(--c-yellow);
  color: var(--c-on-yellow);
  border-radius: 999px;
  padding: 0.25rem 0.7rem;
  font-size: 0.9rem;
  white-space: nowrap;
}
.stats {
  margin: 0;
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(6.2rem, 1fr));
  gap: 0.5rem;
}
.stat {
  border-radius: 14px;
  padding: 0.5rem 0.6rem;
  min-width: 0;
}
.stat dt {
  font-size: 0.75rem;
  font-weight: 800;
  text-transform: uppercase;
  overflow-wrap: anywhere;
}
.stat dd {
  margin: 0;
  font-size: 1.15rem;
  font-weight: 900;
  font-family: var(--font-num);
  line-height: 1.25;
  overflow-wrap: anywhere;
}
.s-week {
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
}
.s-xp {
  background: var(--c-surface-2);
  color: var(--c-primary-dark);
}
.s-streak {
  background: var(--c-orange-soft);
  color: var(--c-orange-ink);
}
.s-stars {
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
}
.s-badges {
  background: var(--c-teal-soft);
  color: var(--c-teal-ink);
}
.friend-foot {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.25rem 0.75rem;
}
.remove {
  color: var(--c-danger);
}
.duels-card {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.9rem 1rem;
  text-decoration: none;
  color: var(--c-ink);
  min-width: 0;
}
.duels-card.hot {
  border-color: #d81b60;
  border-width: 3px;
}
.duels-card:hover {
  border-color: var(--c-primary);
}
.duels-icon {
  font-size: 1.8rem;
  flex: none;
}
.duels-text {
  display: grid;
  flex: 1;
  min-width: 0;
}
.duels-text strong {
  font-size: 1.1rem;
  font-weight: 900;
}
.duels-text .small {
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
.chev {
  font-size: 1.6rem;
  font-weight: 900;
  color: var(--c-primary-dark);
}
.duel-line {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 0.5rem 0.75rem;
}
.h2h {
  font-weight: 800;
  color: var(--c-ink-soft);
  font-size: 0.92rem;
}
.duel-line .btn {
  margin-left: auto;
}
.remove:disabled {
  opacity: 0.55;
  cursor: not-allowed;
}
</style>
