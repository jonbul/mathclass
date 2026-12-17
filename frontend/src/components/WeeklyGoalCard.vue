<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAuthStore } from '@/stores/auth'
import type { WeeklyGoal } from '@/api/types'
import ErrorAlert from '@/components/ErrorAlert.vue'
import GoalCelebrationCard from '@/components/GoalCelebration.vue'
import ShieldCount from '@/components/ShieldCount.vue'
import WeeklyGoalSheet from '@/components/WeeklyGoalSheet.vue'
import { dismissPrompt, goalState, promptDismissed, shieldCount, SUGGESTED_GOAL, type GoalCelebration, type GoalState } from '@/utils/weeklyGoal'

/**
 * The Learn page's weekly goal (cycle 36): a compact ring with "3/5 sessions this week" (the text
 * is the ring's equivalent) and the shields held; tapping it opens the goal sheet. Without a goal,
 * a dismissible "Set a weekly goal" prompt suggests 3 sessions. Everything comes from the session
 * user (no request of its own), so it renders with the page and never pushes the planets down late.
 */
const { t } = useI18n()
const auth = useAuthStore()

const sheetOpen = ref(false)
const dismissed = ref(promptDismissed(auth.user?.id))
const quickError = ref<unknown>(null)
const busy = ref(false)
/** A new goal already met by this week's progress (PATCH /me says so): celebrate here, once. */
const cele = ref<GoalCelebration | null>(null)

/** Older APIs have no weekly goals at all: show nothing. */
const supported = computed(() => !!auth.user && auth.user.weekly_goal !== undefined)
const state = computed(() => goalState(auth.user))
const shields = computed(() => shieldCount(auth.user))
const showPrompt = computed(() => supported.value && !state.value && !dismissed.value)

const R = 18
const CIRC = 2 * Math.PI * R

function progressText(s: GoalState): string {
  const p = { n: s.shown, target: s.target }
  return s.goal.kind === 'sessions' ? t('goals.progressSessions', p) : t('goals.progressStars', p)
}

function closePrompt() {
  dismissPrompt(auth.user?.id)
  dismissed.value = true
}

function closeCele() {
  cele.value = null
  document.querySelector<HTMLElement>('[data-testid="goal-widget"]')?.focus()
}

async function quickSet() {
  if (busy.value) return
  busy.value = true
  quickError.value = null
  try {
    cele.value = await auth.setWeeklyGoal(SUGGESTED_GOAL)
  } catch (e) {
    quickError.value = e
  } finally {
    busy.value = false
  }
}

function onSaved(goal: WeeklyGoal | null, c: GoalCelebration | null) {
  if (c) cele.value = c
  // "No goal" picked on purpose: don't suggest one again on this device
  if (!goal) closePrompt()
}
</script>

<template>
  <div v-if="supported && (state || showPrompt || cele || shields > 0)" class="goal-wrap">
    <div v-if="state" class="goal-row" data-testid="goal-row">
      <button
        type="button"
        class="goal"
        :class="{ reached: state.reached }"
        :aria-label="t(state.reached ? 'goals.widgetLabelReached' : 'goals.widgetLabel', { progress: progressText(state) })"
        aria-haspopup="dialog"
        data-testid="goal-widget"
        :data-value="state.value"
        :data-target="state.target"
        :data-reached="state.reached"
        @click="sheetOpen = true"
      >
        <svg class="ring" viewBox="0 0 44 44" width="44" height="44" aria-hidden="true" focusable="false">
          <circle class="ring-bg" cx="22" cy="22" :r="R" />
          <circle
            class="ring-fg"
            cx="22"
            cy="22"
            :r="R"
            :stroke-dasharray="CIRC"
            :stroke-dashoffset="CIRC * (1 - state.ratio)"
            transform="rotate(-90 22 22)"
          />
          <text v-if="state.reached" x="22" y="23" class="ring-text ring-check">✓</text>
          <text v-else x="22" y="23" class="ring-text">{{ state.shown }}</text>
        </svg>
        <span class="goal-text">
          <span class="goal-kicker">{{ state.reached ? t('goals.reached') : t('goals.title') }}</span>
          <span class="goal-progress" data-testid="goal-progress">{{ progressText(state) }}</span>
        </span>
        <span class="goal-edit" aria-hidden="true">✎</span>
      </button>
      <ShieldCount :n="shields" class="goal-shields" />
    </div>

    <section v-else-if="showPrompt" class="goal-prompt" aria-labelledby="goal-prompt-title" data-testid="goal-prompt">
      <span class="gp-icon" aria-hidden="true">🎯</span>
      <div class="gp-body">
        <h2 id="goal-prompt-title" class="gp-title">{{ t('goals.promptTitle') }}</h2>
        <p class="gp-text">{{ t('goals.promptText', { n: SUGGESTED_GOAL.target }) }}</p>
        <div class="gp-actions">
          <button type="button" class="btn btn-yellow gp-btn" :disabled="busy" data-testid="goal-prompt-set" @click="quickSet">
            {{ t('goals.promptSet', { n: SUGGESTED_GOAL.target }) }}
          </button>
          <button type="button" class="btn-link" aria-haspopup="dialog" data-testid="goal-prompt-more" @click="sheetOpen = true">
            {{ t('goals.promptMore') }}
          </button>
        </div>
        <ErrorAlert v-if="quickError" :error="quickError" />
      </div>
      <button type="button" class="gp-close" :aria-label="t('goals.promptDismiss')" :title="t('goals.promptDismiss')" data-testid="goal-prompt-close" @click="closePrompt">
        <span aria-hidden="true">✕</span>
      </button>
    </section>

    <!-- shields held without a goal: still shown (hidden at 0) -->
    <p v-if="!state && shields > 0" class="goal-shields-only" data-testid="goal-shields-only"><ShieldCount :n="shields" /></p>
    <GoalCelebrationCard v-if="cele" :celebration="cele" announce class="goal-cele-here" @close="closeCele" />
    <WeeklyGoalSheet :open="sheetOpen" @close="sheetOpen = false" @saved="onSaved" />
  </div>
</template>

<style scoped>
.goal-wrap {
  max-width: 34rem;
  margin: 0 auto 1rem;
}
.goal-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
.goal {
  flex: 1 1 auto;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 0.65rem;
  min-height: 56px;
  padding: 0.3rem 0.8rem 0.3rem 0.4rem;
  border: 2px solid var(--c-line);
  border-radius: 999px;
  background: var(--c-card);
  color: var(--c-ink);
  font: inherit;
  text-align: left;
  cursor: pointer;
  box-shadow: var(--shadow);
}
.goal:hover {
  border-color: var(--c-line-strong);
}
.goal.reached {
  border-color: var(--c-green-line);
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.ring {
  flex: none;
}
.ring-bg {
  fill: none;
  stroke: var(--c-primary-soft);
  stroke-width: 5;
}
.ring-fg {
  fill: none;
  stroke: var(--c-primary);
  stroke-width: 5;
  stroke-linecap: round;
  transition: stroke-dashoffset 0.6s ease;
}
.reached .ring-bg {
  stroke: var(--c-green-line);
}
.reached .ring-fg {
  stroke: var(--c-green-strong);
}
.ring-text {
  fill: currentColor;
  font-weight: 900;
  font-size: 15px;
  text-anchor: middle;
  dominant-baseline: middle;
  font-family: var(--font-num);
}
.goal-text {
  display: grid;
  min-width: 0;
  line-height: 1.2;
}
.goal-kicker {
  font-size: 0.8rem;
  font-weight: 800;
  color: var(--c-ink-soft);
  text-transform: uppercase;
  letter-spacing: 0.02em;
}
.reached .goal-kicker {
  color: inherit;
}
.goal-progress {
  font-weight: 800;
  overflow-wrap: anywhere;
}
.goal-edit {
  margin-left: auto;
  flex: none;
  font-size: 1.1rem;
  opacity: 0.7;
}
.goal-cele-here {
  margin-top: 0.6rem;
}
.goal-shields-only {
  display: flex;
  justify-content: center;
  margin: 0.5rem 0 0;
}
.goal-shields-only:first-child {
  margin-top: 0;
}
.goal-shields {
  flex: none;
  min-height: 32px;
}

.goal-prompt {
  position: relative;
  display: flex;
  gap: 0.75rem;
  align-items: flex-start;
  padding: 0.9rem 3rem 0.9rem 1rem;
  border-radius: var(--radius);
  border: 2px solid var(--c-yellow-line);
  background: var(--c-yellow-soft);
  color: var(--c-ink);
}
.gp-icon {
  font-size: 1.8rem;
  line-height: 1;
}
.gp-body {
  min-width: 0;
  display: grid;
  gap: 0.35rem;
}
.gp-title {
  margin: 0;
  font-size: 1.1rem;
}
.gp-text {
  margin: 0;
  color: var(--c-ink-soft);
}
.gp-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem 0.75rem;
  margin-top: 0.25rem;
}
.gp-btn {
  min-height: 44px;
  padding: 0.5rem 1rem;
  font-size: 1rem;
}
.gp-close {
  position: absolute;
  top: 0.25rem;
  right: 0.25rem;
  width: 44px;
  height: 44px;
  border: 0;
  border-radius: 12px;
  background: transparent;
  color: var(--c-ink-soft);
  font: inherit;
  font-size: 1.1rem;
  font-weight: 800;
  cursor: pointer;
}
.gp-close:hover {
  background: color-mix(in srgb, var(--c-ink) 8%, transparent);
}
</style>
