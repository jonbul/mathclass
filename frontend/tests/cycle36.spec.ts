/// <reference types="node" />
/**
 * Cycle 36: weekly goals & streak shields. The Learn widget and its sheet, the "Set a weekly goal"
 * prompt, the goal-reached celebration after a session (once), the shields next to the streak, the
 * "your shield saved your streak" notice (once, acknowledged) and the Profile's last 8 weeks.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, h } from 'vue'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { reducedMotion } from '@/utils/motion'
import { announcement } from '@/composables/useAnnouncer'
import { dismissedUpdates } from '@/utils/contentUpdates'
import { dismissedNotices } from '@/utils/suggestions'
import {
  celebrationFor,
  celebrationText,
  dismissPrompt,
  goalState,
  historyRatio,
  historyRow,
  promptDismissed,
  sameGoal,
  shieldCount,
  shieldNotice,
  resetWeeklyMemory,
  validGoal,
  weekStartOf,
  weeklyPatch,
  GOAL_CHOICES,
  HISTORY_WEEKS,
  MAX_SHIELDS,
  WEEKLY_BONUS_XP,
} from '@/utils/weeklyGoal'
import WeeklyGoalCard from '@/components/WeeklyGoalCard.vue'
import WeeklyGoalSheet from '@/components/WeeklyGoalSheet.vue'
import GoalCelebration from '@/components/GoalCelebration.vue'
import ShieldCount from '@/components/ShieldCount.vue'
import ShieldNotice from '@/components/ShieldNotice.vue'
import WeeklyHistoryCard from '@/components/WeeklyHistoryCard.vue'
import PracticeView from '@/views/PracticeView.vue'
import LearnView from '@/views/LearnView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'

const THIS_WEEK = weekStartOf(new Date())
const progress = (value: number, reached = false) => ({ week_start: THIS_WEEK, value, reached })
/** A cycle-36 user: no goal, no shields, no notice (a new player). */
const player = (over: Record<string, unknown> = {}) =>
  user({ weekly_goal: null, weekly_progress: progress(0), streak_shields: 0, shield_used_notice: null, ...over })

beforeEach(() => {
  localStorage.clear()
  resetWeeklyMemory()
  dismissedUpdates.clear()
  dismissedNotices.clear()
  applyLocale('en')
  mockMatchMedia(false)
  reducedMotion.value = false
  Element.prototype.scrollIntoView = vi.fn()
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

/** Mount `comp` with a logged-in `u` and the given API routes. */
async function mountWith(comp: object, u: Record<string, unknown>, routes: Route[] = [], props: Record<string, unknown> = {}) {
  const calls = routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/', component: { template: '<div />' } }] })
  router.push('/')
  await router.isReady()
  const auth = useAuthStore()
  auth.setUser(u as never)
  const Host = defineComponent({ render: () => h(comp as never, props) })
  const wrapper = mount(Host, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, calls, auth }
}

// ---------------------------------------------------------------- pure rules
describe('weekly goal rules', () => {
  it('the week starts on Monday (UTC days, like the streak)', () => {
    expect(weekStartOf(new Date('2026-12-14T00:00:00Z'))).toBe('2026-12-14') // Monday
    expect(weekStartOf(new Date('2026-12-16T12:00:00Z'))).toBe('2026-12-14') // Wednesday
    expect(weekStartOf(new Date('2026-12-20T23:59:59Z'))).toBe('2026-12-14') // Sunday night
    expect(weekStartOf(new Date('2026-12-21T00:00:00Z'))).toBe('2026-12-21') // next Monday
    expect(weekStartOf(new Date('2027-01-01T08:00:00Z'))).toBe('2026-12-28') // across the year
  })
  it('choices: sessions 3/5/7, stars 5/10/20; only allowed shapes are goals', () => {
    expect(GOAL_CHOICES).toEqual({ sessions: [3, 5, 7], stars: [5, 10, 20] })
    expect(validGoal({ kind: 'sessions', target: 5 })).toEqual({ kind: 'sessions', target: 5 })
    expect(validGoal(null)).toBeNull()
    expect(validGoal({ kind: 'xp', target: 5 })).toBeNull()
    expect(validGoal({ kind: 'stars', target: 0 })).toBeNull()
    expect(validGoal({ kind: 'stars', target: 2.5 })).toBeNull()
    expect(sameGoal(null, undefined)).toBe(true)
    expect(sameGoal({ kind: 'stars', target: 5 }, { kind: 'stars', target: 5 })).toBe(true)
    expect(sameGoal({ kind: 'stars', target: 5 }, { kind: 'sessions', target: 5 })).toBe(false)
  })
  it('progress: value / target, reached, and a stale week counts as 0', () => {
    const now = new Date('2026-12-16T10:00:00Z')
    const goal = { kind: 'sessions' as const, target: 5 }
    expect(goalState({ weekly_goal: null, weekly_progress: progress(2) }, now)).toBeNull()
    expect(goalState({ weekly_goal: goal, weekly_progress: { week_start: '2026-12-14', value: 3, reached: false } }, now)).toMatchObject({ value: 3, target: 5, ratio: 0.6, reached: false })
    expect(goalState({ weekly_goal: goal, weekly_progress: { week_start: '2026-12-14', value: 6, reached: true } }, now)).toMatchObject({ value: 6, shown: 5, ratio: 1, reached: true })
    // the page stayed open over Sunday night: last week's numbers are not this week's
    expect(goalState({ weekly_goal: goal, weekly_progress: { week_start: '2026-12-07', value: 5, reached: true } }, now)).toMatchObject({ value: 0, reached: false })
    expect(goalState({ weekly_goal: goal, weekly_progress: null }, now)).toMatchObject({ value: 0, reached: false })
  })
  it('shields are clamped to 0…2; the notice needs a positive count', () => {
    expect(MAX_SHIELDS).toBe(2)
    expect(shieldCount({ streak_shields: 1 })).toBe(1)
    expect(shieldCount({ streak_shields: 9 })).toBe(2)
    expect(shieldCount({ streak_shields: -1 })).toBe(0)
    expect(shieldCount({})).toBe(0)
    expect(shieldNotice({ shield_used_notice: 12 })).toBe(12)
    expect(shieldNotice({ shield_used_notice: null })).toBe(0)
    expect(shieldNotice({ shield_used_notice: 0 })).toBe(0)
  })
  it('a finish response patches progress, goal and shields (only what it carries)', () => {
    expect(weeklyPatch({})).toEqual({})
    expect(weeklyPatch({ weekly_progress: progress(2), streak_shields: 1 })).toEqual({ weekly_progress: progress(2), streak_shields: 1 })
  })
  it('the celebration is shown once per user and week, with the bonus and the shield', () => {
    const r = { weekly_goal_reached_now: true, weekly_bonus_xp: 30, shield_earned: true, weekly_progress: progress(3, true) }
    expect(celebrationFor(1, { ...r, weekly_goal_reached_now: false })).toBeNull()
    expect(celebrationFor(1, r)).toEqual({ week: THIS_WEEK, bonusXp: 30, shieldEarned: true })
    expect(celebrationFor(1, r)).toBeNull() // the same week again: never twice
    expect(celebrationFor(2, r)).not.toBeNull() // another account on this device
    expect(celebrationFor(1, { ...r, weekly_progress: { week_start: '2099-01-05', value: 3, reached: true } })).not.toBeNull() // next week
    expect(celebrationFor(3, { weekly_goal_reached_now: true })).toMatchObject({ bonusXp: WEEKLY_BONUS_XP, shieldEarned: false })
  })
  it('the celebration has a sentence for screen readers', () => {
    const tt = (k: string, p?: Record<string, unknown>) => i18n.global.t(k, p ?? {})
    expect(celebrationText(tt, { week: THIS_WEEK, bonusXp: 30, shieldEarned: true })).toBe('Weekly goal reached! +30 XP bonus. Shield earned.')
    expect(celebrationText(tt, { week: THIS_WEEK, bonusXp: 30, shieldEarned: false })).toBe('Weekly goal reached! +30 XP bonus. Shields full (2).')
  })
  it('the prompt is dismissed per user', () => {
    expect(promptDismissed(1)).toBe(false)
    dismissPrompt(1)
    expect(promptDismissed(1)).toBe(true)
    expect(promptDismissed(2)).toBe(false)
  })
  it('history: always 8 weeks, oldest first, ending this week; gaps are "no goal"', () => {
    const now = new Date('2026-12-16T10:00:00Z')
    const row = historyRow(
      [
        { week_start: '2026-12-14', goal: { kind: 'sessions', target: 3 }, value: 1, reached: false },
        { week_start: '2026-12-07', goal: { kind: 'stars', target: 5 }, value: 7, reached: true },
        { week_start: '2026-11-30', goal: null, value: 4, reached: true }, // reached without a goal is impossible
      ],
      now,
    )
    expect(row).toHaveLength(HISTORY_WEEKS)
    expect(row[0].week_start).toBe('2026-10-26')
    expect(row[7]).toMatchObject({ week_start: '2026-12-14', value: 1, reached: false })
    expect(row[6]).toMatchObject({ week_start: '2026-12-07', reached: true })
    expect(row[5]).toMatchObject({ week_start: '2026-11-30', goal: null, reached: false })
    expect(row[0]).toMatchObject({ goal: null, value: 0, reached: false })
    expect(historyRatio(row[6])).toBe(1)
    expect(historyRatio(row[7])).toBeCloseTo(1 / 3)
    expect(historyRatio(row[0])).toBe(0)
  })
})

// ---------------------------------------------------------------- shields
describe('ShieldCount', () => {
  it('"🛡 x N" with a spoken label; hidden at 0 unless asked', async () => {
    const a = await mountWith(ShieldCount, player(), [], { n: 2 })
    expect(a.wrapper.get('[data-testid="shield-count"]').text()).toContain('🛡 x 2')
    expect(a.wrapper.get('.sr-only').text()).toBe('2 streak shields')
    expect(a.wrapper.get('[aria-hidden="true"]').text()).toBe('🛡 x 2')
    a.wrapper.unmount()
    const b = await mountWith(ShieldCount, player(), [], { n: 0 })
    expect(b.wrapper.find('[data-testid="shield-count"]').exists()).toBe(false)
    b.wrapper.unmount()
    const c = await mountWith(ShieldCount, player(), [], { n: 1, showZero: true })
    expect(c.wrapper.get('.sr-only').text()).toBe('1 streak shield')
    c.wrapper.unmount()
  })
})

// ---------------------------------------------------------------- Learn widget
describe('WeeklyGoalCard (Learn)', () => {
  it('a new player gets the dismissible "Set a weekly goal" prompt suggesting 3 sessions', async () => {
    const { wrapper } = await mountWith(WeeklyGoalCard, player())
    const p = wrapper.get('[data-testid="goal-prompt"]')
    expect(p.find('h2').text()).toBe('Set a weekly goal')
    expect(p.text()).toContain('How about 3 sessions a week?')
    expect(wrapper.get('[data-testid="goal-prompt-set"]').text()).toBe('Yes, 3 sessions')
    expect(wrapper.get('[data-testid="goal-prompt-close"]').attributes('aria-label')).toBe('Not now')
    expect(wrapper.find('[data-testid="goal-widget"]').exists()).toBe(false)
    wrapper.unmount()
  })
  it('"Not now" hides the prompt for good on this device', async () => {
    const { wrapper } = await mountWith(WeeklyGoalCard, player())
    await wrapper.get('[data-testid="goal-prompt-close"]').trigger('click')
    expect(wrapper.find('[data-testid="goal-prompt"]').exists()).toBe(false)
    wrapper.unmount()
    const again = await mountWith(WeeklyGoalCard, player())
    expect(again.wrapper.find('[data-testid="goal-prompt"]').exists()).toBe(false)
    again.wrapper.unmount()
  })
  it('"Yes, 3 sessions" saves the goal and shows the widget', async () => {
    const after = player({ weekly_goal: { kind: 'sessions', target: 3 }, weekly_progress: progress(1) })
    const { wrapper, calls } = await mountWith(WeeklyGoalCard, player({ weekly_progress: progress(1) }), [
      { method: 'PATCH', path: '/me', body: { user: after, weekly_goal_reached_now: false, shield_earned: false, weekly_bonus_xp: 0 } },
    ])
    await wrapper.get('[data-testid="goal-prompt-set"]').trigger('click')
    await flushPromises()
    expect(calls.filter((c) => c.method === 'PATCH')).toEqual([{ method: 'PATCH', path: '/me', body: { weekly_goal: { kind: 'sessions', target: 3 } } }])
    expect(wrapper.get('[data-testid="goal-progress"]').text()).toBe('1/3 sessions this week')
    expect(wrapper.find('[data-testid="goal-celebration"]').exists()).toBe(false)
    // no shields yet: no "🛡 x 0" chip on Learn (kept uncluttered; Profile shows 0)
    expect(wrapper.find('[data-testid="shield-count"]').exists()).toBe(false)
    wrapper.unmount()
  })
  it('a goal already met when set is celebrated at once (PATCH says so)', async () => {
    const after = player({ weekly_goal: { kind: 'sessions', target: 3 }, weekly_progress: progress(4, true), streak_shields: 1 })
    const { wrapper } = await mountWith(WeeklyGoalCard, player({ weekly_progress: progress(4) }), [
      { method: 'PATCH', path: '/me', body: { user: after, weekly_goal_reached_now: true, shield_earned: true, weekly_bonus_xp: 30 } },
    ])
    await wrapper.get('[data-testid="goal-prompt-set"]').trigger('click')
    await flushPromises()
    expect(wrapper.get('[data-testid="goal-celebration"]').text()).toContain('+30 XP bonus')
    expect(wrapper.get('[data-testid="goal-widget"]').attributes('data-reached')).toBe('true')
    expect(announcement.value).toContain('Weekly goal reached!')
    await wrapper.get('[data-testid="goal-celebration-close"]').trigger('click')
    expect(wrapper.find('[data-testid="goal-celebration"]').exists()).toBe(false)
    expect(document.activeElement?.getAttribute('data-testid')).toBe('goal-widget')
    wrapper.unmount()
  })
  it('with a goal: a ring plus its text, the shields, and a labelled button', async () => {
    const { wrapper } = await mountWith(WeeklyGoalCard, player({ weekly_goal: { kind: 'sessions', target: 5 }, weekly_progress: progress(3), streak_shields: 1 }))
    const w = wrapper.get('[data-testid="goal-widget"]')
    expect(w.element.tagName).toBe('BUTTON')
    expect(w.attributes('aria-label')).toBe('Weekly goal: 3/5 sessions this week. Change goal')
    expect(w.attributes('aria-haspopup')).toBe('dialog')
    expect(w.get('svg').attributes('aria-hidden')).toBe('true')
    expect(wrapper.get('[data-testid="goal-progress"]').text()).toBe('3/5 sessions this week')
    // 3/5 of the ring is drawn
    const fg = w.get('.ring-fg')
    const circ = Number(fg.attributes('stroke-dasharray'))
    expect(Number(fg.attributes('stroke-dashoffset'))).toBeCloseTo(circ * 0.4)
    expect(wrapper.get('[data-testid="shield-count"]').attributes('data-n')).toBe('1')
    expect(wrapper.find('[data-testid="goal-prompt"]').exists()).toBe(false)
    wrapper.unmount()
  })
  it('a stars goal and the reached state', async () => {
    const { wrapper } = await mountWith(WeeklyGoalCard, player({ weekly_goal: { kind: 'stars', target: 10 }, weekly_progress: progress(11, true) }))
    const w = wrapper.get('[data-testid="goal-widget"]')
    expect(w.classes()).toContain('reached')
    expect(w.text()).toContain('Goal reached!')
    expect(w.text()).toContain('10/10 stars this week') // capped: never "11/10"
    expect(w.attributes('aria-label')).toBe('Weekly goal reached: 10/10 stars this week. Change goal')
    expect(w.attributes('data-value')).toBe('11')
    wrapper.unmount()
  })
  it('tapping the widget opens the sheet', async () => {
    const { wrapper } = await mountWith(WeeklyGoalCard, player({ weekly_goal: { kind: 'sessions', target: 5 }, weekly_progress: progress(3) }))
    const sheet = () => wrapper.get('[data-testid="goal-sheet"]').element as HTMLDialogElement
    expect(sheet().open).toBe(false)
    await wrapper.get('[data-testid="goal-widget"]').trigger('click')
    await flushPromises()
    expect(sheet().open).toBe(true)
    wrapper.unmount()
  })
  it('an older API without weekly goals: nothing at all', async () => {
    const { wrapper } = await mountWith(WeeklyGoalCard, user())
    expect(wrapper.find('.goal-wrap').exists()).toBe(false)
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- the sheet
describe('WeeklyGoalSheet', () => {
  const okPatch = (u: Record<string, unknown>): Route => ({ method: 'PATCH', path: '/me', body: { user: u, weekly_goal_reached_now: false, shield_earned: false, weekly_bonus_xp: 0 } })
  it('radios in two labelled groups plus "No goal"; the current goal is picked and focused', async () => {
    const { wrapper } = await mountWith(WeeklyGoalSheet, player({ weekly_goal: { kind: 'stars', target: 10 } }), [], { open: true })
    await flushPromises()
    const d = wrapper.get('[data-testid="goal-sheet"]')
    expect(d.attributes('aria-labelledby')).toBe('goal-sheet-title')
    expect(d.get('#goal-sheet-title').text()).toContain('Your weekly goal')
    expect(d.findAll('legend').map((l) => l.text())).toEqual(['Practice sessions', 'New stars'])
    expect(d.findAll('input[type="radio"]').map((i) => (i.element as HTMLInputElement).value)).toEqual([
      'sessions:3', 'sessions:5', 'sessions:7', 'stars:5', 'stars:10', 'stars:20', 'none',
    ])
    const checked = d.get('input:checked').element as HTMLInputElement
    expect(checked.value).toBe('stars:10')
    expect(document.activeElement).toBe(checked)
    expect(d.text()).toContain('A change counts from now on. What you did this week stays.')
    wrapper.unmount()
  })
  it('Save sends the new goal; "No goal" sends null', async () => {
    const { wrapper, calls, auth } = await mountWith(WeeklyGoalSheet, player({ weekly_goal: { kind: 'sessions', target: 3 } }), [okPatch(player({ weekly_goal: { kind: 'stars', target: 20 } }))], { open: true })
    await wrapper.get('[data-testid="goal-opt-stars-20"]').setValue(true)
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(calls.filter((c) => c.method === 'PATCH').map((c) => c.body)).toEqual([{ weekly_goal: { kind: 'stars', target: 20 } }])
    expect(auth.user?.weekly_goal).toEqual({ kind: 'stars', target: 20 })
    wrapper.unmount()
    const b = await mountWith(WeeklyGoalSheet, player({ weekly_goal: { kind: 'sessions', target: 3 } }), [okPatch(player())], { open: true })
    await b.wrapper.get('[data-testid="goal-opt-none"]').setValue(true)
    await b.wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(b.calls.filter((c) => c.method === 'PATCH').map((c) => c.body)).toEqual([{ weekly_goal: null }])
    expect(b.auth.user?.weekly_goal).toBeNull()
    b.wrapper.unmount()
  })
  it('the same goal again: no request', async () => {
    const { wrapper, calls } = await mountWith(WeeklyGoalSheet, player({ weekly_goal: { kind: 'sessions', target: 5 } }), [], { open: true })
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(calls.filter((c) => c.method === 'PATCH')).toHaveLength(0)
    wrapper.unmount()
  })
  it('a refused save shows the error and keeps the old goal', async () => {
    const { wrapper, auth } = await mountWith(WeeklyGoalSheet, player({ weekly_goal: { kind: 'sessions', target: 5 } }), [
      { method: 'PATCH', path: '/me', status: 400, body: { error: 'validation_error', message: 'bad goal' } },
    ], { open: true })
    await wrapper.get('[data-testid="goal-opt-sessions-7"]').setValue(true)
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(auth.user?.weekly_goal).toEqual({ kind: 'sessions', target: 5 })
    wrapper.unmount()
  })
  it('options are big tap targets (≥44px in CSS)', async () => {
    const src = readFileSync(resolve(process.cwd(), 'src/components/WeeklyGoalSheet.vue'), 'utf8')
    expect(src).toMatch(/\.opt \{[^}]*min-height: 48px/)
    const card = readFileSync(resolve(process.cwd(), 'src/components/WeeklyGoalCard.vue'), 'utf8')
    expect(card).toMatch(/\.goal \{[^}]*min-height: 56px/)
    expect(card).toMatch(/\.gp-close \{[^}]*width: 44px;[^}]*height: 44px/)
  })
})

// ---------------------------------------------------------------- celebration
describe('GoalCelebration', () => {
  it('bonus XP and "Shield earned", with confetti', async () => {
    const { wrapper } = await mountWith(GoalCelebration, player(), [], { celebration: { week: THIS_WEEK, bonusXp: 30, shieldEarned: true } })
    expect(wrapper.get('h2').text()).toBe('Weekly goal reached!')
    expect(wrapper.get('[data-testid="goal-bonus"]').text()).toBe('+30 XP bonus')
    expect(wrapper.get('[data-testid="goal-shield-earned"]').text()).toContain('Shield earned')
    expect(wrapper.find('[data-testid="confetti"]').exists()).toBe(true)
    wrapper.unmount()
  })
  it('shields already full: says so; reduced motion: no confetti', async () => {
    reducedMotion.value = true
    const { wrapper } = await mountWith(GoalCelebration, player(), [], { celebration: { week: THIS_WEEK, bonusXp: 30, shieldEarned: false } })
    expect(wrapper.find('[data-testid="goal-shield-earned"]').exists()).toBe(false)
    expect(wrapper.text()).toContain('Shields full (2)')
    expect(wrapper.find('[data-testid="confetti"]').exists()).toBe(false)
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- shield notice
describe('ShieldNotice', () => {
  it('"Your shield saved your N-day streak", acknowledged once, closed by "Great!"', async () => {
    const { wrapper, calls, auth } = await mountWith(ShieldNotice, player({ shield_used_notice: 12, streak_shields: 1, streak_days: 12 }), [
      { method: 'POST', path: '/me/shield-notice/seen', body: { user: player({ streak_shields: 1 }) } },
    ])
    const n = wrapper.get('[data-testid="shield-notice"]')
    expect(n.get('h2').text()).toBe('Your shield saved your 12-day streak')
    expect(n.attributes('role')).toBe('status')
    expect(calls.filter((c) => c.method === 'POST' && c.path === '/me/shield-notice/seen')).toHaveLength(1)
    expect(auth.user?.shield_used_notice).toBeNull()
    // the remaining shield is shown
    expect(n.get('[data-testid="shield-count"]').attributes('data-n')).toBe('1')
    await wrapper.get('[data-testid="shield-notice-ok"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="shield-notice"]').exists()).toBe(false)
    expect(calls.filter((c) => c.path === '/me/shield-notice/seen')).toHaveLength(1)
    wrapper.unmount()
  })
  it('nothing without a notice; plural in Spanish, apostrophe in Catalan', async () => {
    const { wrapper, calls } = await mountWith(ShieldNotice, player())
    expect(wrapper.find('[data-testid="shield-notice"]').exists()).toBe(false)
    expect(calls).toHaveLength(0)
    wrapper.unmount()
    applyLocale('es')
    expect(i18n.global.t('goals.shieldSaved', { n: 1 }, 1)).toBe('Tu escudo ha salvado tu racha de 1 día')
    expect(i18n.global.t('goals.shieldSaved', { n: 5 }, 5)).toBe('Tu escudo ha salvado tu racha de 5 días')
    applyLocale('ca')
    expect(i18n.global.t('goals.shieldSaved', { n: 1 }, 1)).toBe('El teu escut ha salvat la teva ratxa d’1 dia')
    applyLocale('en')
  })
})

// ---------------------------------------------------------------- Profile history
describe('WeeklyHistoryCard (Profile)', () => {
  function weeks() {
    return Array.from({ length: 8 }, (_, i) => {
      const d = new Date(`${THIS_WEEK}T00:00:00Z`)
      d.setUTCDate(d.getUTCDate() - 7 * (7 - i))
      const ws = d.toISOString().slice(0, 10)
      if (i < 4) return { week_start: ws, goal: null, value: 0, reached: false }
      return { week_start: ws, goal: { kind: 'sessions', target: 3 }, value: i === 7 ? 1 : 3, reached: i !== 7 }
    })
  }
  it('this week, the shields and 8 tiny bars with a text equivalent each', async () => {
    const { wrapper, calls } = await mountWith(WeeklyHistoryCard, player({ weekly_goal: { kind: 'sessions', target: 3 }, weekly_progress: progress(1), streak_shields: 2 }), [
      { path: '/me/weekly-history', body: { weeks: weeks() } },
    ])
    expect(calls.map((c) => c.path)).toContain('/me/weekly-history')
    expect(wrapper.get('[data-testid="wh-progress"]').text()).toBe('1/3 sessions this week')
    expect(wrapper.get('[data-testid="shield-count"]').attributes('data-n')).toBe('2')
    const items = wrapper.get('[data-testid="wh-row"]').findAll('li')
    expect(items).toHaveLength(8)
    expect(items.map((i) => i.attributes('data-reached'))).toEqual(['false', 'false', 'false', 'false', 'true', 'true', 'true', 'false'])
    expect(items[0].get('.sr-only').text()).toMatch(/^Week of .+: no goal$/)
    expect(items[4].get('.sr-only').text()).toMatch(/^Week of .+: 3 of 3 sessions, goal reached$/)
    expect(items[7].get('.sr-only').text()).toBe('this week: 1 of 3 sessions')
    for (const i of items) expect(i.get('.wh-bar').attributes('aria-hidden')).toBe('true')
    expect(wrapper.get('[data-testid="goal-change"]').text()).toBe('Change goal')
    wrapper.unmount()
  })
  it('no goal yet: says so and offers "Set a goal"; a failed history still shows 8 weeks', async () => {
    const { wrapper } = await mountWith(WeeklyHistoryCard, player(), [{ path: '/me/weekly-history', status: 500, body: { error: 'internal' } }])
    expect(wrapper.text()).toContain('No weekly goal yet.')
    expect(wrapper.get('[data-testid="goal-change"]').text()).toBe('Set a goal')
    expect(wrapper.get('[data-testid="wh-row"]').findAll('li')).toHaveLength(8)
    wrapper.unmount()
  })
  it('older API: no card', async () => {
    const { wrapper, calls } = await mountWith(WeeklyHistoryCard, user())
    expect(wrapper.find('[data-testid="weekly-history"]').exists()).toBe(false)
    expect(calls).toHaveLength(0)
    wrapper.unmount()
  })
})

describe('cycle 36 QA fixes', () => {
  it('the dimmed "🛡 x 0" is readable: ink-soft on locked-soft (≥4.5:1, was 4.36)', () => {
    const src = readFileSync(resolve(process.cwd(), 'src/components/ShieldCount.vue'), 'utf8')
    expect(src).toMatch(/\.shields\.none \{[^}]*color: var\(--c-ink-soft\)/)
    expect(src).not.toContain('--c-locked-ink')
  })
  it('the sheet’s hidden radio never catches the tap on its label', () => {
    const src = readFileSync(resolve(process.cwd(), 'src/components/WeeklyGoalSheet.vue'), 'utf8')
    expect(src).toMatch(/\.opt input \{[^}]*pointer-events: none/)
  })
  it('shields without a goal still show on Learn (with the prompt, and after closing it); never at 0', async () => {
    const a = await mountWith(WeeklyGoalCard, player({ streak_shields: 1 }))
    expect(a.wrapper.find('[data-testid="goal-prompt"]').exists()).toBe(true)
    expect(a.wrapper.get('[data-testid="goal-shields-only"] [data-testid="shield-count"]').attributes('data-n')).toBe('1')
    await a.wrapper.get('[data-testid="goal-prompt-close"]').trigger('click')
    expect(a.wrapper.find('[data-testid="goal-prompt"]').exists()).toBe(false)
    expect(a.wrapper.find('[data-testid="shield-count"]').exists()).toBe(true)
    a.wrapper.unmount()
    const b = await mountWith(WeeklyGoalCard, player({ streak_shields: 0 }))
    expect(b.wrapper.find('[data-testid="shield-count"]').exists()).toBe(false)
    b.wrapper.unmount()
  })

  /** The first week of the row (8 weeks back) and its own label for screen readers. */
  async function firstWeekLabel(loc: 'es' | 'eu' | 'ca' | 'gl') {
    applyLocale(loc)
    const { wrapper } = await mountWith(WeeklyHistoryCard, player(), [{ path: '/me/weekly-history', body: { weeks: [] } }])
    const label = wrapper.get('[data-testid="wh-row"]').findAll('li')[0].get('.sr-only').text()
    wrapper.unmount()
    applyLocale('en')
    const d = new Date(`${historyRow([])[0].week_start}T00:00:00Z`)
    return { label, day: d.getUTCDate(), month: d.getUTCMonth() }
  }
  const EN_MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']
  const OWN = { es: es.goals, eu: eu.goals, ca: ca.goals, gl: gl.goals }
  for (const loc of ['es', 'eu', 'ca', 'gl'] as const) {
    it(`week labels in ${loc} use ${loc} month names (Intl), never English`, async () => {
      const { label, day, month } = await firstWeekLabel(loc)
      const want = loc === 'eu'
        ? `Astea: ${OWN.eu.monthsShort.split(',')[month]} ${day}` // Basque: always our own names
        : new Intl.DateTimeFormat(`${loc}-ES`, { day: 'numeric', month: 'short', timeZone: 'UTC' }).format(new Date(Date.UTC(2000, month, day)))
      expect(label).toContain(want)
      expect(label).not.toContain(EN_MONTHS[month])
    })
    it(`week labels in ${loc} without browser date data: our own ${loc} month names`, async () => {
      vi.spyOn(Intl.DateTimeFormat, 'supportedLocalesOf').mockReturnValue([])
      const { label, day, month } = await firstWeekLabel(loc)
      const m = OWN[loc].monthsShort.split(',')[month]
      expect(label).toContain(loc === 'eu' ? `${m} ${day}` : `${day} ${m}`)
      expect(label).not.toContain(EN_MONTHS[month])
    })
  }
  it('every language has 12 short month names', () => {
    for (const loc of [en, es, eu, ca, gl]) expect(loc.goals.monthsShort.split(',')).toHaveLength(12)
  })
})

// ---------------------------------------------------------------- after a session
const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
function practiceCurriculum() {
  const sk = (id: number, order: number) => ({ id, key: `s${id}`, order, title: L(`S${id}`), description: L(''), unlocked: true, stars: 1, best_score: 0, best_time_ms: null, lesson_seen: true })
  return { worlds: [{ id: 1, key: 'numbers', order: 1, title: L('W1'), description: L(''), unlocked: true, skills: [sk(7, 1), sk(8, 2)] }] }
}
async function playOnce(u: Record<string, unknown>, finish: Record<string, unknown>, extra: Route[] = []) {
  const calls = routeFetch([
    { path: '/curriculum', body: practiceCurriculum() },
    { path: '/badges', body: { badges: [] } },
    { path: /^\/sessions\/[^/]+\/review$/, body: { questions: [] } },
    {
      method: 'POST',
      path: '/skills/7/sessions',
      body: { session_id: 's1', skill_id: 7, total: 1, questions: [{ id: 'q1', index: 0, kind: 'numeric', input: 'integer', prompt: L('Solve'), expression: '1 + 1 = ?', choices: null }] },
    },
    { method: 'POST', path: '/sessions/s1/answer', body: { correct: true, correct_answer: '2', explanation: null, answered: 1, correct_count: 1 } },
    {
      method: 'POST',
      path: '/sessions/s1/finish',
      body: { correct_count: 1, total: 1, stars: 2, xp_gained: 10, total_xp: 40, level: 1, level_up: false, streak_days: 4, unlocked_skill_ids: [], new_badges: [], ...finish },
    },
    ...extra,
  ])
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: { template: '<div />' } },
      { path: '/learn', name: 'learn', component: { template: '<div />' } },
      { path: '/badges', component: { template: '<div />' } },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: { template: '<div />' } },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: PracticeView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
    ],
  })
  router.push('/practice/7')
  await router.isReady()
  const auth = useAuthStore()
  auth.setUser(u as never)
  const App = defineComponent({ template: '<RouterView />' })
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  await wrapper.find('input#answer').setValue('2')
  await wrapper.find('form.answer-form').trigger('submit')
  await flushPromises()
  await wrapper.find('.feedback button').trigger('click')
  await flushPromises()
  expect(wrapper.find('.results').exists()).toBe(true)
  return { wrapper, calls, auth }
}

describe('PracticeView results (cycle 36)', () => {
  const goal = { kind: 'sessions', target: 3 }
  it('the session that reaches the goal: celebration with the bonus and "Shield earned", once', async () => {
    const reached = { weekly_progress: progress(3, true), weekly_goal_reached_now: true, shield_earned: true, weekly_bonus_xp: 30, streak_shields: 1, shields_spent: 0 }
    const a = await playOnce(player({ id: 5, weekly_goal: goal, weekly_progress: progress(2) }), reached)
    const c = a.wrapper.get('[data-testid="goal-celebration"]')
    expect(c.get('[data-testid="goal-bonus"]').text()).toBe('+30 XP bonus')
    expect(c.find('[data-testid="goal-shield-earned"]').exists()).toBe(true)
    expect(a.auth.user?.weekly_progress).toEqual(progress(3, true))
    expect(a.auth.user?.streak_shields).toBe(1)
    expect(a.auth.user?.xp).toBe(40) // total_xp includes the bonus
    // the streak tile shows the shield next to the streak
    expect(a.wrapper.get('.res-tile.streak [data-testid="shield-count"]').text()).toContain('🛡 x 1')
    expect(announcement.value).toContain('Weekly goal reached! +30 XP bonus. Shield earned.')
    // close: focus back on the results title
    await a.wrapper.get('[data-testid="goal-celebration-close"]').trigger('click')
    expect(a.wrapper.find('[data-testid="goal-celebration"]').exists()).toBe(false)
    expect(document.activeElement?.id).toBe('res-title')
    a.wrapper.unmount()
    document.body.innerHTML = ''
    // a replayed answer with the same flag (retry, second tab): no second celebration this week
    const b = await playOnce(player({ id: 5, weekly_goal: goal, weekly_progress: progress(3, true) }), reached)
    expect(b.wrapper.find('[data-testid="goal-celebration"]').exists()).toBe(false)
    b.wrapper.unmount()
  })
  it('a session that does not reach it: no celebration, the progress moves on', async () => {
    const { wrapper, auth } = await playOnce(player({ weekly_goal: goal, weekly_progress: progress(0) }), {
      weekly_progress: progress(1), weekly_goal_reached_now: false, shield_earned: false, weekly_bonus_xp: 0, streak_shields: 0, shields_spent: 0,
    })
    expect(wrapper.find('[data-testid="goal-celebration"]').exists()).toBe(false)
    expect(auth.user?.weekly_progress).toEqual(progress(1))
    expect(wrapper.find('.res-tile.streak [data-testid="shield-count"]').exists()).toBe(false)
    wrapper.unmount()
  })
  it('shields spent by this finish: the session is re-read so the notice can show', async () => {
    const { wrapper, calls, auth } = await playOnce(
      player({ weekly_goal: goal, streak_shields: 1 }),
      { weekly_progress: progress(1), weekly_goal_reached_now: false, shield_earned: false, weekly_bonus_xp: 0, streak_shields: 0, shields_spent: 1 },
      [{ path: '/auth/me', body: { user: player({ weekly_goal: goal, streak_shields: 0, shield_used_notice: 4 }) } }],
    )
    await flushPromises()
    expect(calls.some((c) => c.path === '/auth/me')).toBe(true)
    expect(auth.user?.shield_used_notice).toBe(4)
    wrapper.unmount()
  })
  it('an older API (no weekly fields): results as before', async () => {
    const { wrapper } = await playOnce(user(), {})
    expect(wrapper.find('[data-testid="goal-celebration"]').exists()).toBe(false)
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- Learn page
describe('/learn with the weekly goal', () => {
  const skill = (id: number, over: Record<string, unknown> = {}) => ({ id, key: `s${id}`, order: id, title: { en: `Skill ${id}` }, description: { en: '' }, unlocked: false, stars: 0, best_score: 0, best_time_ms: null, ...over })
  const world = (id: number, key: string, skills: ReturnType<typeof skill>[]) => ({ id, key, order: id, title: { en: key }, description: { en: '' }, unlocked: skills.some((s) => s.unlocked), unlocked_by_exam: false, is_new: false, exam: null, skills })
  const cur = () => ({
    worlds: [
      world(1, 'numbers', [skill(10, { unlocked: true, stars: 3 }), skill(11, { unlocked: true, stars: 3 })]),
      world(2, 'addition_subtraction', [skill(20, { unlocked: true, stars: 1 }), skill(21)]),
      world(3, 'multiplication_division', [skill(30)]),
    ],
  })
  async function mountLearn(u: Record<string, unknown>, extra: Route[] = []) {
    const calls = routeFetch([
      { path: '/curriculum', body: cur() },
      { path: '/content-updates/unseen', body: [] },
      { path: '/suggestions/unseen', body: [] },
      ...extra,
    ])
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: { template: '<div />' } },
        { path: '/learn', name: 'learn', component: LearnView },
        { path: '/learn/world/:worldKey', name: 'learn-world', component: LearnView, props: true },
        { path: '/practice/:skillId', name: 'practice', component: { template: '<div />' } },
        { path: '/lesson/:skillId', name: 'lesson', component: { template: '<div />' } },
        { path: '/daily', name: 'daily', component: { template: '<div />' } },
        { path: '/mistakes', name: 'mistakes', component: { template: '<div />' } },
        { path: '/exam/:worldKey', name: 'exam', component: { template: '<div />' } },
      ],
    })
    router.push('/learn')
    await router.isReady()
    useAuthStore().setUser(u as never)
    const App = defineComponent({ template: '<RouterView />' })
    const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
    await flushPromises()
    return { wrapper, calls }
  }

  it('planets view: the widget sits above the planets, after the heading and before the view switch', async () => {
    const { wrapper } = await mountLearn(player({ learn_view: 'planets', weekly_goal: { kind: 'sessions', target: 5 }, weekly_progress: progress(2) }))
    const html = wrapper.html()
    const at = (s: string) => html.indexOf(s)
    expect(at('data-testid="goal-widget"')).toBeGreaterThan(at('learn-head'))
    expect(at('data-testid="goal-widget"')).toBeLessThan(at('data-testid="view-switch"'))
    expect(at('data-testid="goal-widget"')).toBeLessThan(at('data-testid="planets"'))
    wrapper.unmount()
  })
  it('map view too; the prompt for a new player', async () => {
    const { wrapper } = await mountLearn(player({ learn_view: 'map' }))
    expect(wrapper.find('[data-testid="goal-prompt"]').exists()).toBe(true)
    expect(wrapper.findAll('section.world').length).toBeGreaterThan(0)
    wrapper.unmount()
  })
  it('the shield notice floats on Learn (never pushes the planets) and is acknowledged', async () => {
    const { wrapper, calls } = await mountLearn(player({ learn_view: 'planets', shield_used_notice: 3, streak_shields: 0 }), [
      { method: 'POST', path: '/me/shield-notice/seen', body: { user: player() } },
    ])
    expect(wrapper.get('[data-testid="shield-notice"]').text()).toContain('Your shield saved your 3-day streak')
    expect(calls.filter((c) => c.path === '/me/shield-notice/seen')).toHaveLength(1)
    // fixed at the bottom: not in the flow above the planets
    const src = readFileSync(resolve(process.cwd(), 'src/components/ShieldNotice.vue'), 'utf8')
    expect(src).toMatch(/\.sn-wrap \{[^}]*position: fixed/)
    wrapper.unmount()
  })
  it('cycle 34 keeps working: the current planet is still brought into view on load with the widget on the page', async () => {
    const observers: (() => void)[] = []
    vi.stubGlobal(
      'ResizeObserver',
      class {
        cb: () => void
        constructor(cb: () => void) {
          this.cb = cb
        }
        observe() {
          observers.push(this.cb)
        }
        disconnect() {
          const i = observers.indexOf(this.cb)
          if (i >= 0) observers.splice(i, 1)
        }
        unobserve() {}
      },
    )
    let planetTop = 1400
    const real = Element.prototype.getBoundingClientRect
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
      if (this.classList.contains('planet-link') && this.closest('[data-state="current"]')) return { top: planetTop, bottom: planetTop + 200, left: 0, right: 140, width: 140, height: 200 } as DOMRect
      return real.call(this)
    })
    const scrolls: { top: number }[] = []
    window.scrollTo = ((o: { top: number }) => {
      scrolls.push(o)
      planetTop = 300
    }) as unknown as typeof window.scrollTo
    const { wrapper } = await mountLearn(player({ learn_view: 'planets', weekly_goal: { kind: 'sessions', target: 3 }, weekly_progress: progress(1), streak_shields: 1 }))
    await flushPromises()
    expect(wrapper.find('[data-testid="goal-widget"]').exists()).toBe(true)
    expect(scrolls).toHaveLength(1)
    // a late card pushes the map: brought back
    planetTop = 1700
    for (const cb of [...observers]) cb()
    expect(scrolls).toHaveLength(2)
    // opening the goal sheet is the player's move: the keeper lets go (no fighting)
    window.dispatchEvent(new Event('pointerdown'))
    planetTop = 2000
    for (const cb of [...observers]) cb()
    expect(scrolls).toHaveLength(2)
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- i18n
describe('i18n (cycle 36)', () => {
  const ALL = { en, es, eu, ca, gl }
  const keys = (o: object, p = ''): string[] => Object.entries(o).flatMap(([k, v]) => (v && typeof v === 'object' ? keys(v, `${p}${k}.`) : [`${p}${k}`]))
  it('every language has every goals text, none empty', () => {
    const base = keys(en.goals).sort()
    for (const [name, loc] of Object.entries(ALL)) {
      expect(keys(loc.goals).sort(), name).toEqual(base)
      for (const k of base) expect(String((loc.goals as Record<string, string>)[k]).trim(), `${name}.${k}`).not.toBe('')
    }
  })
  it('the same placeholders in every language', () => {
    const ph = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort().join(',')
    for (const k of keys(en.goals)) {
      const want = ph((en.goals as Record<string, string>)[k])
      for (const [name, loc] of Object.entries(ALL)) {
        const got = String((loc.goals as Record<string, string>)[k])
        // plural forms: each form may drop {n} (e.g. Basque "egun bat"); compare the union
        expect(ph(got.split(' | ').join(' ')).split(',').filter((x, i, a) => a.indexOf(x) === i).join(','), `${name}.${k}`).toBe(
          want.split(',').filter((x, i, a) => a.indexOf(x) === i).join(','),
        )
      }
    }
  })
  it('Catalan uses the typographic apostrophe', () => {
    for (const s of Object.values(ca.goals)) expect(String(s)).not.toContain("'")
    expect(ca.goals.change).toBe('Canvia l’objectiu')
  })
  it('shield counts pluralize (none / one / many)', () => {
    expect(i18n.global.t('goals.shieldsLabel', { n: 0 }, 0)).toBe('No streak shields')
    expect(i18n.global.t('goals.shieldsLabel', { n: 1 }, 1)).toBe('1 streak shield')
    expect(i18n.global.t('goals.shieldsLabel', { n: 2 }, 2)).toBe('2 streak shields')
    applyLocale('eu')
    expect(i18n.global.t('goals.shieldsLabel', { n: 2 }, 2)).toBe('2 bolada-ezkutu')
    applyLocale('gl')
    expect(i18n.global.t('goals.shieldsLabel', { n: 1 }, 1)).toBe('1 escudo de racha')
    applyLocale('en')
  })
})
