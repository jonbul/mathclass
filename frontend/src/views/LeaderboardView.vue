<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { api } from '@/api/client'
import {
  LEADERBOARD_PERIODS,
  LEADERBOARD_SCOPES,
  type Leaderboard,
  type LeaderboardPeriod,
  type LeaderboardScope,
} from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { countdownParts, needsPinnedRow, nextWeekReset } from '@/utils/leaderboard'
import ErrorAlert from '@/components/ErrorAlert.vue'
import Avatar from '@/components/Avatar.vue'

const { t } = useI18n()
const auth = useAuthStore()
const route = useRoute()
const router = useRouter()

const initial = route.query.period === 'all' ? 'all' : 'week'
const period = ref<LeaderboardPeriod>(initial)
/** Global (everyone) or friends + me (cycle 8). */
const scope = ref<LeaderboardScope>(route.query.scope === 'friends' ? 'friends' : 'global')
type BoardKey = `${LeaderboardScope}:${LeaderboardPeriod}`
const keyOf = (s: LeaderboardScope, p: LeaderboardPeriod): BoardKey => `${s}:${p}`
const data = ref<Partial<Record<BoardKey, Leaderboard>>>({})
const loading = ref(false)
const error = ref<unknown>(null)
let ctrl: AbortController | null = null

async function load(p: LeaderboardPeriod = period.value, s: LeaderboardScope = scope.value) {
  ctrl?.abort()
  const c = new AbortController()
  ctrl = c
  loading.value = true
  error.value = null
  try {
    const r = await api.leaderboard(p, { signal: c.signal, scope: s })
    data.value = { ...data.value, [keyOf(s, p)]: r }
  } catch (e) {
    if (e instanceof DOMException && e.name === 'AbortError') return
    error.value = e
  } finally {
    if (ctrl === c) loading.value = false
  }
}

watch([period, scope], ([p, s]) => {
  router
    .replace({
      query: { ...route.query, period: p === 'week' ? undefined : p, scope: s === 'friends' ? s : undefined },
    })
    .catch(() => undefined)
  load(p, s)
})

const board = computed(() => data.value[keyOf(scope.value, period.value)] ?? null)
/** Friends scope with nobody but me: invite to add friends. */
const lonely = computed(
  () =>
    scope.value === 'friends' &&
    !!board.value &&
    board.value.entries.every((e) => e.username === username.value),
)
const username = computed(() => auth.user?.username)
const pinned = computed(() => !!board.value && needsPinnedRow(board.value.entries, board.value.me, username.value))
/** The privacy flag only hides you from strangers, so the note is for the global scope only. */
const hidden = computed(() => scope.value === 'global' && auth.user?.show_on_leaderboard === false)

// ---- tabs (WAI-ARIA tabs pattern, automatic activation) ----
const tabRefs = ref<HTMLButtonElement[]>([])
function onTabKey(e: KeyboardEvent, i: number) {
  const n = LEADERBOARD_PERIODS.length
  let next = -1
  if (e.key === 'ArrowRight') next = (i + 1) % n
  else if (e.key === 'ArrowLeft') next = (i - 1 + n) % n
  else if (e.key === 'Home') next = 0
  else if (e.key === 'End') next = n - 1
  if (next < 0) return
  e.preventDefault()
  period.value = LEADERBOARD_PERIODS[next]
  nextTick(() => tabRefs.value[next]?.focus())
}

// ---- countdown to the weekly reset ----
const now = ref(new Date())
let timer: ReturnType<typeof setInterval> | undefined
/** The server's `week_end` when known (authoritative), else computed locally (Monday 00:00 Madrid). */
const resetAt = computed(() => {
  const wk = data.value['global:week'] ?? data.value['friends:week']
  const end = wk?.week_end ? new Date(wk.week_end) : null
  if (end && !Number.isNaN(end.getTime()) && end.getTime() > now.value.getTime()) return end
  return nextWeekReset(now.value)
})
const countdown = computed(() => {
  const { d, h, m } = countdownParts(now.value, resetAt.value)
  if (d > 0) return t('leaderboard.countdownDays', { d, h, m })
  if (h > 0) return t('leaderboard.countdownHours', { h, m })
  return t('leaderboard.countdownMinutes', { m })
})

onMounted(() => {
  load()
  timer = setInterval(() => {
    const before = resetAt.value.getTime()
    now.value = new Date()
    // A new week started while the page was open: the weekly board is stale.
    if (now.value.getTime() >= before) {
      delete data.value['global:week']
      delete data.value['friends:week']
      if (period.value === 'week') load('week')
    }
  }, 30_000)
})
onBeforeUnmount(() => {
  clearInterval(timer)
  ctrl?.abort()
})
</script>

<template>
  <div class="lb-page">
    <header class="head">
      <h1>{{ t('leaderboard.title') }}</h1>
      <p class="muted">{{ t('leaderboard.subtitle') }}</p>
    </header>

    <div class="toggles">
      <div class="scope" role="group" :aria-label="t('leaderboard.scopeLabel')">
        <button
          v-for="sc in LEADERBOARD_SCOPES"
          :key="sc"
          type="button"
          class="scope-btn"
          :class="{ active: scope === sc }"
          :aria-pressed="scope === sc ? 'true' : 'false'"
          :data-scope="sc"
          @click="scope = sc"
        >
          {{ t(`leaderboard.${sc}`) }}
        </button>
      </div>

      <div class="tabs" role="tablist" :aria-label="t('leaderboard.periodLabel')">
        <button
          v-for="(p, i) in LEADERBOARD_PERIODS"
          :id="`lb-tab-${p}`"
          :key="p"
          ref="tabRefs"
          type="button"
          role="tab"
          class="tab"
          :class="{ active: period === p }"
          :aria-selected="period === p ? 'true' : 'false'"
          aria-controls="lb-panel"
          :tabindex="period === p ? 0 : -1"
          @click="period = p"
          @keydown="onTabKey($event, i)"
        >
          {{ t(`leaderboard.${p}`) }}
        </button>
      </div>
    </div>

    <section id="lb-panel" class="card panel" role="tabpanel" :aria-labelledby="`lb-tab-${period}`">
      <p v-if="period === 'week'" class="reset">
        <span aria-hidden="true">⏳</span>
        <time :datetime="resetAt.toISOString()">{{ t('leaderboard.resetsIn', { time: countdown }) }}</time>
      </p>

      <p v-if="hidden" class="notice hidden-note">
        {{ t('leaderboard.hiddenNote') }}
        <RouterLink to="/profile">{{ t('leaderboard.changeSetting') }}</RouterLink>
      </p>

      <div v-if="loading && !board" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
      <ErrorAlert v-else-if="error && !board" :error="error" retry @retry="load()" />

      <template v-else-if="board">
        <p v-if="lonely" class="empty friends-empty">
          {{ t('leaderboard.emptyFriends') }}
          <RouterLink to="/friends" class="add-friends">{{ t('leaderboard.addFriends') }}</RouterLink>
        </p>
        <p v-else-if="!board.entries.length" class="empty">
          {{ period === 'week' ? t('leaderboard.emptyWeek') : t('leaderboard.empty') }}
        </p>

        <table v-if="board.entries.length || pinned" class="table">
          <caption class="sr-only">
            {{
              t(scope === 'friends' ? 'leaderboard.captionFriends' : 'leaderboard.caption', {
                period: t(`leaderboard.${period}`),
              })
            }}
          </caption>
          <thead>
            <tr>
              <th scope="col" class="c-rank">{{ t('leaderboard.rank') }}</th>
              <th scope="col" class="c-name">{{ t('leaderboard.player') }}</th>
              <th scope="col" class="c-xp">{{ t('leaderboard.xp') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="e in board.entries"
              :key="e.username"
              :class="{ me: e.username === username, [`top${e.rank}`]: e.rank <= 3 }"
              :aria-current="e.username === username ? 'true' : undefined"
            >
              <td class="c-rank">
                <span class="rank" :class="{ medal: e.rank <= 3 }">{{ e.rank }}</span>
              </td>
              <th scope="row" class="c-name">
                <Avatar :avatar="e.avatar" :seed="e.username" size="sm" class="row-avatar" />
                <span class="name">{{ e.username }}</span>
                <span v-if="e.username === username" class="you">{{ t('leaderboard.you') }}</span>
                <span class="lvl">{{ t('nav.levelShort', { n: e.level }) }}</span>
              </th>
              <td class="c-xp">{{ e.xp }}</td>
            </tr>
          </tbody>
          <tbody v-if="pinned && board.me" class="pinned">
            <tr v-if="board.entries.length" class="gap" aria-hidden="true">
              <td colspan="3">⋯</td>
            </tr>
            <tr class="me" aria-current="true">
              <td class="c-rank"><span class="rank">{{ board.me.rank }}</span></td>
              <th scope="row" class="c-name">
                <Avatar v-if="auth.user" :avatar="auth.user.avatar" :seed="auth.user.id" size="sm" class="row-avatar" />
                <span class="name">{{ username }}</span>
                <span class="you">{{ t('leaderboard.you') }}</span>
                <span v-if="auth.user" class="lvl">{{ t('nav.levelShort', { n: auth.user.level }) }}</span>
              </th>
              <td class="c-xp">{{ board.me.xp }}</td>
            </tr>
          </tbody>
        </table>

        <p v-if="!board.me && !auth.isAdmin" class="not-ranked">
          {{ period === 'week' ? t('leaderboard.notRankedWeek') : t('leaderboard.notRanked') }}
        </p>
      </template>
    </section>
  </div>
</template>

<style scoped>
.toggles {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem;
  align-items: center;
  min-width: 0;
}
.scope {
  display: flex;
  gap: 0.35rem;
  border: 2px solid var(--c-line);
  background: var(--c-card);
  border-radius: 999px;
  padding: 0.25rem;
  max-width: 100%;
}
.scope-btn {
  font: inherit;
  font-weight: 800;
  border: 0;
  border-radius: 999px;
  background: transparent;
  color: var(--c-ink-soft);
  padding: 0.4rem 1rem;
  min-height: 44px;
  cursor: pointer;
}
.scope-btn.active {
  background: var(--c-ink);
  color: var(--c-card);
}
.scope-btn:focus-visible,
.tab:focus-visible {
  box-shadow: var(--focus);
}
.add-friends {
  display: inline-flex;
  align-items: center;
  min-height: 44px;
  margin-left: 0.25rem;
  font-weight: 800;
}
.lb-page {
  max-width: 720px;
  margin: 0 auto;
  display: grid;
  gap: 1rem;
}
.head h1 {
  margin-bottom: 0.25rem;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.tabs {
  display: flex;
  gap: 0.35rem;
  background: var(--c-primary-soft);
  border-radius: 999px;
  padding: 0.3rem;
  justify-self: start;
  max-width: 100%;
}
.tab {
  font: inherit;
  font-weight: 800;
  border: 0;
  border-radius: 999px;
  background: transparent;
  color: var(--c-primary-dark);
  padding: 0.45rem 1.1rem;
  min-height: 44px;
  cursor: pointer;
}
.tab.active {
  background: var(--c-primary);
  color: #fff;
  box-shadow: 0 3px 0 var(--c-primary-shadow);
}
.panel {
  padding: 1rem;
  min-width: 0;
}
.reset {
  margin: 0 0 0.75rem;
  font-weight: 800;
  color: var(--c-ink-soft);
}
.hidden-note {
  margin-bottom: 0.75rem;
}
.empty,
.not-ranked {
  text-align: center;
  color: var(--c-muted);
  font-weight: 700;
  margin: 0.75rem 0 0;
}
.table {
  width: 100%;
  border-collapse: separate;
  border-spacing: 0 0.3rem;
  table-layout: fixed;
}
thead th {
  font-size: 0.72rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-transform: uppercase;
  color: var(--c-muted);
  font-weight: 800;
  text-align: left;
  padding: 0 0.5rem;
}
td,
tbody th {
  padding: 0.5rem;
  background: var(--c-surface-2);
  text-align: left;
  font-weight: 700;
}
td:first-child {
  border-radius: 12px 0 0 12px;
}
td:last-child {
  border-radius: 0 12px 12px 0;
}
.c-rank {
  width: 4.4rem;
}
.c-xp {
  width: 5.5rem;
  text-align: right;
  font-family: var(--font-num);
  font-weight: 900;
}
thead .c-xp {
  text-align: right;
}
.c-name {
  overflow: hidden;
}
.row-avatar {
  display: inline-block;
  vertical-align: middle;
  margin-right: 0.45rem;
}
.name {
  font-weight: 800;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  display: inline-block;
  max-width: calc(100% - 2.6rem);
  vertical-align: middle;
}
.lvl,
.you {
  display: inline-block;
  font-size: 0.75rem;
  font-weight: 800;
  border-radius: 999px;
  padding: 0.05rem 0.5rem;
  margin-left: 0.3rem;
  vertical-align: middle;
  white-space: nowrap;
}
.lvl {
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
}
.you {
  background: var(--c-primary);
  color: #fff;
}
.rank {
  display: inline-grid;
  place-items: center;
  min-width: 2rem;
  height: 2rem;
  border-radius: 999px;
  font-family: var(--font-num);
  font-weight: 900;
  background: var(--c-card);
  border: 2px solid var(--c-line);
  padding: 0 0.3rem;
}
.top1 .rank,
.top2 .rank,
.top3 .rank {
  color: #1d1640;
}
.top1 .rank {
  background: #ffc61a;
  border-color: #e0a100;
}
.top2 .rank {
  background: #dfe3ea;
  border-color: #aab2c0;
}
.top3 .rank {
  background: #f2c19b;
  border-color: #c98a5a;
}
tr.me td,
tr.me th {
  background: var(--c-primary-soft);
}
tr.me td:first-child {
  box-shadow: inset 4px 0 0 var(--c-primary);
}
.gap td {
  background: transparent;
  text-align: center;
  color: var(--c-muted);
  padding: 0;
  line-height: 1;
}
@media (max-width: 420px) {
  .c-rank {
    width: 4rem;
  }
  .c-xp {
    width: 4.5rem;
  }
}
</style>
