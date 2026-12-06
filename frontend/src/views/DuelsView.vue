<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { api } from '@/api/client'
import type { Duel, DuelStats } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useL10n } from '@/composables/useL10n'
import { formatDuration } from '@/utils/format'
import { countdownParts, msUntil } from '@/utils/exam'
import { DUEL_GROUPS, duelErrorKey, groupDuels, reactionEmoji, resultKind, waitingCount, type DuelGroup } from '@/utils/duels'
import ErrorAlert from '@/components/ErrorAlert.vue'

/**
 * Duels between friends (cycle 12): challenges to answer, duels to play, waiting for a friend,
 * results and closed ones, plus the win/loss/draw record. Only usernames, numbers and the fixed
 * reactions are shown — there is no text between users.
 */
const { t } = useI18n()
const { l } = useL10n()
const auth = useAuthStore()
const router = useRouter()

const duels = ref<Duel[]>([])
const stats = ref<DuelStats | null>(null)
const loading = ref(true)
const loadError = ref<unknown>(null)
const busy = ref<string | null>(null)
const actionErrorKey = ref<string | null>(null)
const flash = ref('')
const now = Date.now()

const groups = computed(() => groupDuels(duels.value))
const shown = computed(() => DUEL_GROUPS.filter((g) => groups.value[g].length))

async function load() {
  loading.value = true
  loadError.value = null
  try {
    const r = await api.duels()
    duels.value = r.duels
    stats.value = r.stats
    auth.setDuelsWaiting(r.waiting ?? waitingCount(r.duels))
  } catch (e) {
    loadError.value = e
  } finally {
    loading.value = false
  }
}
onMounted(load)

function replace(d: Duel) {
  duels.value = duels.value.map((x) => (x.id === d.id ? d : x))
  auth.setDuelsWaiting(waitingCount(duels.value))
}

async function act(d: Duel, what: 'accept' | 'decline' | 'cancel') {
  if (busy.value) return
  busy.value = `${what}-${d.id}`
  actionErrorKey.value = null
  flash.value = ''
  try {
    const fn = what === 'accept' ? api.acceptDuel : what === 'decline' ? api.declineDuel : api.cancelDuel
    const nd = await fn(d.id)
    replace(nd)
    if (what === 'accept') {
      router.push({ name: 'duel', params: { id: d.id } })
      return
    }
    flash.value = t(what === 'decline' ? 'duels.declinedFlash' : 'duels.cancelledFlash', { name: d.friend.username })
  } catch (e) {
    actionErrorKey.value = duelErrorKey(e)
    await load()
  } finally {
    busy.value = null
  }
}

function hoursLeft(d: Duel): number {
  const ms = msUntil(d.expires_at, now)
  const p = countdownParts(ms)
  return Math.max(1, p.h + (p.m > 0 || p.s > 0 ? 1 : 0))
}

function statusLine(d: Duel, g: DuelGroup): string {
  const name = d.friend.username
  switch (g) {
    case 'incoming':
      return t('duels.challengesYou', { name })
    case 'toPlay':
      return d.action === 'resume'
        ? t('duels.resumeLine')
        : d.friend_side.state === 'finished'
          ? t('duels.friendPlayedLine', { name })
          : t('duels.yourTurnLine')
    case 'waiting':
      return d.status === 'pending' ? t('duels.waitingAccept', { name }) : t('duels.waitingFor', { name })
    default:
      return t(`duels.kind.${resultKind(d)}`, { name })
  }
}

const GROUP_ICON: Record<DuelGroup, string> = { incoming: '📨', toPlay: '🎮', waiting: '⏳', results: '🏁', closed: '🗂' }
</script>

<template>
  <div class="duels-page">
    <header class="head">
      <RouterLink to="/friends" class="back">← {{ t('nav.friends') }}</RouterLink>
      <h1><span aria-hidden="true">⚔️</span> {{ t('duels.title') }}</h1>
      <p class="muted">{{ t('duels.subtitle') }}</p>
    </header>

    <dl v-if="stats" class="record" data-testid="duel-record">
      <div class="rec rec-w"><dt>{{ t('duels.wins') }}</dt><dd>{{ stats.wins }}</dd></div>
      <div class="rec rec-l"><dt>{{ t('duels.losses') }}</dt><dd>{{ stats.losses }}</dd></div>
      <div class="rec rec-d"><dt>{{ t('duels.draws') }}</dt><dd>{{ stats.draws }}</dd></div>
    </dl>

    <p class="sr-only" role="status" aria-live="polite">{{ flash }}</p>
    <p v-if="flash" class="flash" aria-hidden="true">✓ {{ flash }}</p>
    <p v-if="actionErrorKey" class="err" role="alert">{{ t(actionErrorKey) }}</p>

    <div v-if="loading && !duels.length" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <ErrorAlert v-else-if="loadError" :error="loadError" retry @retry="load" />
    <div v-else-if="!duels.length" class="card empty" data-testid="duels-empty">
      <p class="big" aria-hidden="true">🤝</p>
      <p>{{ t('duels.empty') }}</p>
      <RouterLink to="/friends" class="btn btn-green">{{ t('duels.pickFriend') }}</RouterLink>
    </div>

    <section
      v-for="g in shown"
      :key="g"
      class="group"
      :class="`g-${g}`"
      :aria-labelledby="`dg-${g}`"
      :data-group="g"
    >
      <h2 :id="`dg-${g}`">
        <span aria-hidden="true">{{ GROUP_ICON[g] }}</span> {{ t(`duels.group.${g}`) }}
        <span v-if="g === 'incoming' || g === 'toPlay'" class="count">{{ groups[g].length }}</span>
      </h2>
      <ul class="rows">
        <li v-for="d in groups[g]" :key="d.id" class="row card" :data-duel="d.id" :data-kind="g === 'results' || g === 'closed' ? resultKind(d) : g">
          <RouterLink :to="{ name: 'duel', params: { id: d.id } }" class="row-main">
            <span class="avatar" aria-hidden="true">{{ d.friend.username.slice(0, 1).toUpperCase() }}</span>
            <span class="row-text">
              <strong class="name">{{ t('duels.vsName', { name: d.friend.username }) }}</strong>
              <span class="skill">{{ l(d.skill.title) }}</span>
              <span class="line">{{ statusLine(d, g) }}</span>
            </span>
            <span v-if="g === 'results'" class="score" :class="`o-${d.outcome}`">
              <span class="score-n">{{ d.me.correct_count ?? 0 }}–{{ d.friend_side.correct_count ?? 0 }}</span>
              <span v-if="d.reactions.friend" class="react" :title="t(`duels.reaction.${d.reactions.friend}`)">{{ reactionEmoji(d.reactions.friend) }}</span>
            </span>
            <span v-else-if="g === 'waiting' && d.me.state === 'finished'" class="score mine">
              {{ d.me.correct_count ?? 0 }}/{{ d.total }}
              <span class="small-time">{{ formatDuration(d.me.duration_ms) }}</span>
            </span>
          </RouterLink>
          <div v-if="g === 'incoming'" class="row-actions">
            <button type="button" class="btn btn-green btn-sm" :disabled="busy !== null" data-action="accept" @click="act(d, 'accept')">
              {{ t('duels.accept') }}
            </button>
            <button type="button" class="btn btn-ghost btn-sm" :disabled="busy !== null" data-action="decline" @click="act(d, 'decline')">
              {{ t('duels.decline') }}
            </button>
            <span class="muted small">{{ t('duels.hoursLeft', { n: hoursLeft(d) }, hoursLeft(d)) }}</span>
          </div>
          <div v-else-if="g === 'toPlay'" class="row-actions">
            <RouterLink :to="{ name: 'duel', params: { id: d.id } }" class="btn btn-green btn-sm" data-action="play">
              {{ d.action === 'resume' ? t('duels.resume') : t('duels.play') }}
            </RouterLink>
            <span class="muted small">{{ t('duels.hoursLeft', { n: hoursLeft(d) }, hoursLeft(d)) }}</span>
          </div>
          <div v-else-if="g === 'waiting' && d.status === 'pending' && d.role === 'challenger'" class="row-actions">
            <button type="button" class="btn btn-ghost btn-sm" :disabled="busy !== null" data-action="cancel" @click="act(d, 'cancel')">
              {{ t('duels.cancel') }}
            </button>
          </div>
        </li>
      </ul>
    </section>
  </div>
</template>

<style scoped>
.duels-page {
  max-width: 760px;
  margin: 0 auto;
  display: grid;
  gap: 1rem;
  min-width: 0;
}
.head h1 {
  margin: 0.25rem 0;
}
.back {
  display: inline-flex;
  align-items: center;
  min-height: 44px;
  font-weight: 800;
  color: var(--c-primary-dark);
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.small {
  font-size: 0.85rem;
  font-weight: 700;
}
.record {
  margin: 0;
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 0.5rem;
}
.rec {
  border-radius: 16px;
  padding: 0.6rem;
  text-align: center;
  min-width: 0;
}
.rec dt {
  font-size: 0.78rem;
  font-weight: 900;
  text-transform: uppercase;
  overflow-wrap: anywhere;
}
.rec dd {
  margin: 0;
  font-family: var(--font-num);
  font-weight: 900;
  font-size: 1.6rem;
}
.rec-w {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.rec-l {
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
.rec-d {
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
}
.flash {
  margin: 0;
  padding: 0.7rem 1rem;
  border-radius: 14px;
  background: var(--c-green-soft);
  color: var(--c-green-ink);
  font-weight: 800;
}
.err {
  margin: 0;
  padding: 0.7rem 1rem;
  border-radius: 14px;
  background: var(--c-red-soft);
  color: var(--c-red-ink);
  font-weight: 800;
}
.empty {
  text-align: center;
  font-weight: 700;
}
.big {
  font-size: 2.6rem;
  margin: 0;
}
.group h2 {
  margin: 0 0 0.5rem;
  font-size: 1.15rem;
  display: flex;
  align-items: center;
  gap: 0.4rem;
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
}
.rows {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.6rem;
}
.row {
  padding: 0.75rem;
  display: grid;
  gap: 0.5rem;
  min-width: 0;
}
.g-incoming .row,
.g-toPlay .row {
  border-color: var(--c-pink);
  border-width: 3px;
}
.g-closed .row {
  opacity: 0.85;
}
.row-main {
  display: flex;
  align-items: center;
  gap: 0.7rem;
  text-decoration: none;
  color: inherit;
  min-width: 0;
  min-height: 44px;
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
.row-text {
  display: grid;
  min-width: 0;
  flex: 1;
}
.name {
  font-size: 1.05rem;
  font-weight: 900;
  overflow-wrap: anywhere;
}
.skill {
  font-weight: 700;
  color: var(--c-ink-soft);
  font-size: 0.92rem;
  overflow-wrap: anywhere;
}
.line {
  font-weight: 800;
  color: var(--c-primary-dark);
  font-size: 0.9rem;
  overflow-wrap: anywhere;
}
.score {
  flex: none;
  display: grid;
  justify-items: end;
  font-family: var(--font-num);
  font-weight: 900;
  font-size: 1.3rem;
  border-radius: 12px;
  padding: 0.2rem 0.6rem;
  text-align: right;
}
.o-win {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.o-loss {
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
.o-draw {
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
}
.mine {
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  font-size: 1.05rem;
}
.small-time {
  font-size: 0.78rem;
}
.react {
  font-size: 1.1rem;
}
.row-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 0.75rem;
}
.btn-sm {
  min-height: 44px;
  padding: 0.45rem 1rem;
  font-size: 0.95rem;
}
</style>
