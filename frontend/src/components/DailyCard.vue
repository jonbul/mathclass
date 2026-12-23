<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api, ApiError } from '@/api/client'
import type { DailyStatus } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { onReconnect } from '@/offline/connectivity'
import { countdownParts, formatCountdown, msUntil } from '@/utils/exam'
import { DAILY_BONUS_AT, DAILY_BONUS_XP, DAILY_MINUTES, DAILY_TOTAL, DAILY_XP, dailyCardState, nextChallengeAt, nextMilestone, streakAtRisk } from '@/utils/daily'
import StreakFlame from '@/components/StreakFlame.vue'

/**
 * "Daily challenge" card at the top of the Learn page (cycle 14): today's state (new / in progress
 * with the time left / done with the score), the daily streak flame and the countdown to the next
 * challenge (Madrid midnight). Loads its own status; hidden when the API has no daily challenge.
 */
const { t } = useI18n()
const auth = useAuthStore()

const status = ref<DailyStatus | null>(null)
const failed = ref(false)
const hidden = ref(false)
const now = ref(Date.now())
let timer: ReturnType<typeof setInterval> | undefined
let reloading = false

const state = computed(() => dailyCardState(status.value, now.value))
const total = computed(() => status.value?.total || DAILY_TOTAL)
const minutes = computed(() => status.value?.time_limit_minutes || DAILY_MINUTES)
const xp = computed(() => status.value?.xp_complete ?? DAILY_XP)
const bonus = computed(() => status.value?.xp_bonus ?? DAILY_BONUS_XP)
const bonusAt = computed(() => status.value?.bonus_threshold ?? DAILY_BONUS_AT)
const streak = computed(() => status.value?.streak?.current ?? 0)
const best = computed(() => status.value?.streak?.best ?? 0)
const atRisk = computed(() => streakAtRisk(status.value))
const milestone = computed(() => nextMilestone(streak.value))
const timeLeft = computed(() => msUntil(status.value?.expires_at, now.value))
const nextIn = computed(() => nextChallengeAt(status.value, new Date(now.value)).getTime() - now.value)

function spoken(ms: number) {
  const p = countdownParts(ms)
  return t('exam.spokenCountdown', { h: p.h, m: p.m })
}

async function load() {
  if (reloading) return
  reloading = true
  failed.value = false
  try {
    const s = await api.dailyStatus()
    status.value = s
    now.value = Date.now()
    // keep the nav dot in step with what the card says
    if (auth.user && typeof s.state === 'string') auth.user.daily_challenge_pending = s.state !== 'done'
  } catch (e) {
    // an API without the daily challenge (404 / 405): no card at all
    if (e instanceof ApiError && (e.code === 'not_found' || e.code === 'method_not_allowed')) hidden.value = true
    else failed.value = true
  } finally {
    reloading = false
  }
}

function tick() {
  now.value = Date.now()
  if (!status.value || reloading) return
  // the running challenge ran out, or a new day began: ask the server again
  if (state.value === 'expired' || (state.value !== 'in_progress' && nextIn.value <= 0)) load()
}

onMounted(() => {
  load()
  timer = setInterval(tick, 1000)
})
onBeforeUnmount(() => clearInterval(timer))
// loaded with no connection: try again when it is back
onBeforeUnmount(
  onReconnect(() => {
    if (failed.value) load()
  }),
)
defineExpose({ load })
</script>

<template>
  <section
    v-if="!hidden"
    class="daily card"
    :class="state ? `daily-${state}` : 'daily-loading'"
    aria-labelledby="daily-title"
    data-testid="daily-card"
    :data-state="state ?? (failed ? 'error' : 'loading')"
  >
    <div class="daily-main">
      <div class="daily-flame">
        <StreakFlame :streak="streak" :lit="state === 'done' && !!status?.completed" :size="64" />
        <span class="flame-cap" aria-hidden="true">{{ t('daily.streakShort', { n: streak }, streak) }}</span>
      </div>
      <div class="daily-body">
        <p class="daily-kicker">
          <span aria-hidden="true">📅</span> {{ t('daily.kicker') }}
          <span v-if="state === 'done'" class="pill done-pill">✓ {{ t('daily.donePill') }}</span>
        </p>

        <template v-if="!status">
          <h2 id="daily-title" class="daily-title">{{ t('daily.title') }}</h2>
          <p v-if="failed" class="daily-text" role="alert">
            {{ t('daily.loadError') }}
            <button type="button" class="btn-link" @click="load">{{ t('common.retry') }}</button>
          </p>
          <p v-else class="daily-text muted">{{ t('common.loading') }}</p>
        </template>

        <template v-else-if="state === 'new'">
          <h2 id="daily-title" class="daily-title">{{ t('daily.titleNew') }}</h2>
          <p class="daily-text">{{ t('daily.textNew', { total }) }}</p>
          <ul class="chips" :aria-label="t('daily.rulesTitle')">
            <li>🧩 {{ t('daily.chipQuestions', { total }) }}</li>
            <li>⏱ {{ t('exam.chipTime', { min: minutes }) }}</li>
            <li class="chip-xp">⭐ {{ t('daily.chipXp', { xp, bonus, n: bonusAt, total }) }}</li>
          </ul>
          <p v-if="atRisk" class="risk" data-testid="daily-risk">🔥 {{ t('daily.keepStreak', { n: streak }, streak) }}</p>
          <RouterLink :to="{ name: 'daily' }" class="btn btn-yellow daily-btn" data-testid="daily-play">
            {{ t('daily.play') }}
          </RouterLink>
        </template>

        <template v-else-if="state === 'in_progress' || state === 'expired'">
          <h2 id="daily-title" class="daily-title">{{ t('daily.titleRunning') }}</h2>
          <p class="daily-text">
            {{ t('daily.answeredSoFar', { n: status.answered, total }) }} ·
            {{ t('exam.timeLeftLead') }}
            <span class="countdown" aria-hidden="true" data-testid="daily-time-left">{{ formatCountdown(timeLeft) }}</span>
            <span class="sr-only">{{ spoken(timeLeft) }}</span>
          </p>
          <RouterLink :to="{ name: 'daily' }" class="btn btn-green daily-btn" data-testid="daily-resume">
            {{ t('daily.resume') }}
          </RouterLink>
        </template>

        <template v-else>
          <h2 id="daily-title" class="daily-title">{{ status.completed ? t('daily.titleDone') : t('daily.titleMissed') }}</h2>
          <p class="daily-text">
            <template v-if="status.completed">
              <strong data-testid="daily-score">{{ t('results.score', { correct: status.correct_count, total }) }}</strong>
              <span v-if="status.xp_gained" class="xp-chip">+{{ status.xp_gained }} XP</span>
            </template>
            <template v-else>{{ t('daily.textMissed') }}</template>
          </p>
          <p v-if="milestone && status.completed" class="daily-sub muted">
            {{ t('daily.toMilestone', { n: milestone - streak, goal: milestone }, milestone - streak) }}
          </p>
          <p v-else-if="best > streak" class="daily-sub muted">{{ t('daily.best', { n: best }, best) }}</p>
          <RouterLink :to="{ name: 'daily' }" class="btn-link see-review">{{ t('daily.seeReview') }}</RouterLink>
        </template>
      </div>
    </div>
    <p v-if="status && state !== 'in_progress' && state !== 'expired'" class="next" data-testid="daily-next">
      <span aria-hidden="true">⏳</span> {{ t('daily.nextIn') }}
      <span class="countdown" aria-hidden="true" data-testid="daily-countdown">{{ formatCountdown(nextIn) }}</span>
      <span class="sr-only">{{ spoken(nextIn) }}</span>
    </p>
  </section>
</template>

<style scoped>
.daily {
  position: relative;
  margin: 0 auto 1.5rem;
  max-width: 640px;
  padding: 1rem 1.1rem 0.9rem;
  border: 3px solid var(--c-yellow-line);
  background:
    radial-gradient(120% 90% at 0% 0%, var(--c-yellow-soft) 0%, transparent 60%),
    var(--c-card);
  animation: bounce-in 0.3s ease both;
  overflow: hidden;
}
.daily-new {
  border-color: var(--c-yellow);
  box-shadow:
    0 6px 0 var(--c-yellow-shadow),
    var(--shadow);
}
.daily-in_progress,
.daily-expired {
  border-color: var(--c-green-line);
}
.daily-done {
  border-color: var(--c-line);
}
.daily-main {
  display: flex;
  gap: 0.9rem;
  align-items: flex-start;
}
.daily-flame {
  flex: none;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.1rem;
  width: 4.5rem;
}
.flame-cap {
  font-size: 0.75rem;
  font-weight: 800;
  color: var(--c-orange-ink);
  text-align: center;
  line-height: 1.15;
}
.daily-body {
  flex: 1;
  min-width: 0;
}
.daily-kicker {
  margin: 0;
  font-weight: 900;
  font-size: 0.8rem;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--c-yellow-ink);
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.35rem;
}
.done-pill {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
  letter-spacing: 0;
  text-transform: none;
}
.daily-title {
  margin: 0.15rem 0 0.25rem;
  font-size: clamp(1.2rem, 5vw, 1.45rem);
  overflow-wrap: anywhere;
}
.daily-text {
  margin: 0 0 0.5rem;
  font-weight: 700;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
.daily-sub {
  margin: 0 0 0.25rem;
  font-size: 0.9rem;
}
.muted {
  color: var(--c-muted);
  font-weight: 600;
}
.chips {
  list-style: none;
  margin: 0 0 0.6rem;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.35rem;
}
.chips li {
  font-size: 0.85rem;
  font-weight: 800;
  padding: 0.2rem 0.6rem;
  border-radius: 999px;
  background: var(--c-surface-2, var(--c-primary-soft));
  color: var(--c-ink);
}
.chips .chip-xp {
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
  border: 1px solid var(--c-yellow-line);
}
.risk {
  margin: 0 0 0.6rem;
  font-weight: 800;
  color: var(--c-orange-ink);
}
.daily-btn {
  max-width: 100%;
}
.xp-chip {
  display: inline-block;
  margin-left: 0.5rem;
  padding: 0.05rem 0.55rem;
  border-radius: 999px;
  background: var(--c-yellow);
  color: var(--c-on-yellow);
  font-weight: 900;
  font-family: var(--font-num);
}
.see-review {
  padding-left: 0;
}
.countdown {
  font-family: var(--font-num);
  font-weight: 900;
  white-space: nowrap;
  color: var(--c-primary-dark);
}
.next {
  margin: 0.5rem 0 0;
  padding-top: 0.5rem;
  border-top: 2px dashed var(--c-line);
  font-weight: 700;
  color: var(--c-ink-soft);
  text-align: center;
  font-size: 0.92rem;
}
</style>
