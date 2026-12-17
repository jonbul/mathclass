<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { WeeklyHistoryWeek } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useL10n } from '@/composables/useL10n'
import { hasIntlLocale, intlLocale } from '@/utils/format'
import GoalCelebrationCard from '@/components/GoalCelebration.vue'
import ShieldCount from '@/components/ShieldCount.vue'
import WeeklyGoalSheet from '@/components/WeeklyGoalSheet.vue'
import { goalState, historyRatio, historyRow, shieldCount, weekStartOf, type GoalCelebration } from '@/utils/weeklyGoal'

/**
 * Profile: the weekly goal (cycle 36) — this week's progress, the shields held, a way to change the
 * goal, and the last 8 weeks as a tiny row of bars (filled = reached). Each bar has a text
 * equivalent for screen readers. Hidden when the API has no weekly goals.
 */
const { t } = useI18n()
const { locale } = useL10n()
const auth = useAuthStore()

const weeks = ref<WeeklyHistoryWeek[]>([])
const sheetOpen = ref(false)
const cele = ref<GoalCelebration | null>(null)
function onSaved(_goal: unknown, c: GoalCelebration | null) {
  if (c) cele.value = c
}
function closeCele() {
  cele.value = null
  document.querySelector<HTMLElement>('[data-testid="goal-change"]')?.focus()
}

const supported = computed(() => !!auth.user && auth.user.weekly_goal !== undefined)
const state = computed(() => goalState(auth.user))
const shields = computed(() => shieldCount(auth.user))
const thisWeek = weekStartOf(new Date())
/** This week's bar follows the live progress (after a goal change or a session). */
const row = computed(() =>
  historyRow(weeks.value).map((w) =>
    w.week_start === thisWeek && state.value
      ? { ...w, goal: state.value.goal, value: state.value.value, reached: state.value.reached }
      : w,
  ),
)

async function load() {
  try {
    weeks.value = await api.weeklyHistory()
  } catch {
    // failed or an older API: this week only, from the session user
    weeks.value = []
  }
}
onMounted(() => {
  if (supported.value) load()
})

/**
 * "26 Oct" in the page's language. Intl where the browser has data for it; otherwise (and always
 * for Basque, whose CLDR data is incomplete in some browsers) our own month names, so a week label
 * never falls back to English month names.
 */
function dateOf(ymd: string): string {
  const d = new Date(`${ymd}T00:00:00Z`)
  if (Number.isNaN(d.getTime())) return ymd
  const loc = locale.value
  if (loc !== 'eu' && hasIntlLocale(loc)) {
    try {
      return new Intl.DateTimeFormat(intlLocale(loc), { day: 'numeric', month: 'short', timeZone: 'UTC' }).format(d)
    } catch {
      /* our own names below */
    }
  }
  const m = t('goals.monthsShort').split(',')[d.getUTCMonth()] ?? String(d.getUTCMonth() + 1)
  return t('goals.dayMonth', { d: d.getUTCDate(), m })
}
function weekName(w: WeeklyHistoryWeek): string {
  return w.week_start === thisWeek ? t('goals.weekNow') : t('goals.weekOf', { date: dateOf(w.week_start) })
}
function weekText(w: WeeklyHistoryWeek): string {
  const week = weekName(w)
  if (!w.goal) return t('goals.weekNoGoal', { week })
  const p = { n: Math.min(w.value, w.goal.target), target: w.goal.target }
  const progress = w.goal.kind === 'sessions' ? t('goals.progSessions', p) : t('goals.progStars', p)
  return t(w.reached ? 'goals.weekReached' : 'goals.weekMissed', { week, progress })
}
function progressText(): string {
  const s = state.value
  if (!s) return ''
  const p = { n: s.shown, target: s.target }
  return s.goal.kind === 'sessions' ? t('goals.progressSessions', p) : t('goals.progressStars', p)
}
</script>

<template>
  <section v-if="supported" class="card wh" aria-labelledby="wh-title" data-testid="weekly-history">
    <div class="wh-head">
      <h2 id="wh-title">🎯 {{ t('goals.title') }}</h2>
      <ShieldCount :n="shields" show-zero />
    </div>
    <p class="wh-now">
      <template v-if="state">
        <strong data-testid="wh-progress">{{ progressText() }}</strong>
        <span v-if="state.reached" class="pill wh-done">✓ {{ t('goals.reached') }}</span>
      </template>
      <span v-else class="muted">{{ t('goals.historyNone') }}</span>
    </p>

    <h3 class="wh-sub">{{ t('goals.historyTitle') }}</h3>
    <ol class="wh-row" data-testid="wh-row">
      <li
        v-for="w in row"
        :key="w.week_start"
        class="wh-week"
        :class="{ reached: w.reached, none: !w.goal, now: w.week_start === thisWeek }"
        :data-reached="w.reached"
      >
        <span class="wh-bar" aria-hidden="true">
          <span class="wh-fill" :style="{ height: `${Math.max(w.goal ? 12 : 0, historyRatio(w) * 100)}%` }" />
          <span v-if="w.reached" class="wh-check">✓</span>
        </span>
        <span class="sr-only">{{ weekText(w) }}</span>
      </li>
    </ol>
    <p class="wh-legend" aria-hidden="true">
      <span class="lg-item"><span class="lg lg-reached" />{{ t('goals.legendReached') }}</span>
      <span class="lg-item"><span class="lg lg-missed" />{{ t('goals.legendMissed') }}</span>
      <span class="lg-item"><span class="lg lg-none" />{{ t('goals.legendNone') }}</span>
    </p>
    <p class="muted small">{{ t('goals.shieldHelp') }}</p>
    <button type="button" class="btn btn-ghost wh-change" aria-haspopup="dialog" data-testid="goal-change" @click="sheetOpen = true">
      {{ state ? t('goals.change') : t('goals.setGoal') }}
    </button>
    <GoalCelebrationCard v-if="cele" :celebration="cele" announce @close="closeCele" />
    <WeeklyGoalSheet :open="sheetOpen" @close="sheetOpen = false" @saved="onSaved" />
  </section>
</template>

<style scoped>
.wh {
  display: grid;
  gap: 0.6rem;
}
.wh-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  flex-wrap: wrap;
}
.wh h2 {
  margin: 0;
}
.wh-now {
  margin: 0;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
.wh-done {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.wh-sub {
  margin: 0.25rem 0 0;
  font-size: 0.95rem;
  color: var(--c-ink-soft);
}
.wh-row {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(8, minmax(0, 1fr));
  gap: 0.35rem;
  max-width: 22rem;
}
.wh-week {
  display: flex;
  justify-content: center;
}
.wh-bar {
  position: relative;
  display: flex;
  align-items: flex-end;
  width: 100%;
  max-width: 28px;
  height: 40px;
  border-radius: 8px;
  background: var(--c-primary-soft);
  border: 2px solid var(--c-line-strong);
  overflow: hidden;
}
.wh-fill {
  display: block;
  width: 100%;
  background: var(--c-primary);
}
.reached .wh-bar {
  border-color: var(--c-green-strong);
}
.reached .wh-fill {
  background: var(--c-green-strong);
}
.none .wh-bar {
  background: var(--c-locked-soft);
  border-style: dashed;
  border-color: var(--c-locked);
}
.now .wh-bar {
  outline: 2px solid var(--c-ink-soft);
  outline-offset: 2px;
}
.wh-check {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
  color: #fff;
  font-weight: 900;
  font-size: 0.9rem;
}
.wh-legend {
  margin: 0;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem 0.9rem;
  font-size: 0.85rem;
  color: var(--c-ink-soft);
  font-weight: 700;
}
.lg-item {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  white-space: nowrap;
}
.lg {
  display: inline-block;
  width: 12px;
  height: 12px;
  border-radius: 4px;
}
.lg-reached {
  background: var(--c-green-strong);
}
.lg-missed {
  background: var(--c-primary);
}
.lg-none {
  background: var(--c-locked-soft);
  border: 2px dashed var(--c-locked);
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.small {
  font-size: 0.9rem;
}
.wh-change {
  justify-self: start;
}
</style>
