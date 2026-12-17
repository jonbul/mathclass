<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { WeeklyGoal, WeeklyGoalKind } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useModalDialog } from '@/composables/useModalDialog'
import ErrorAlert from '@/components/ErrorAlert.vue'
import { GOAL_CHOICES, sameGoal, validGoal, WEEKLY_BONUS_XP, type GoalCelebration } from '@/utils/weeklyGoal'

/**
 * The weekly-goal sheet (cycle 36): pick sessions 3/5/7, stars 5/10/20 or no goal, then Save
 * (PATCH /me `weekly_goal`). A bottom sheet on phones, a small dialog elsewhere. Focus stays inside
 * while open and goes back to the opener on close.
 */
const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{ close: []; saved: [goal: WeeklyGoal | null, celebration: GoalCelebration | null] }>()
const { t } = useI18n()
const auth = useAuthStore()

const dlg = ref<HTMLDialogElement | null>(null)
// the prompt that opened the sheet is replaced by the widget once a goal is saved: focus goes there
const modal = useModalDialog(dlg, {
  onEscape: () => cancel(),
  fallbackFocus: () => document.querySelector<HTMLElement>('[data-testid="goal-widget"], [data-testid="goal-change"]'),
})

/** The picked radio: `sessions:5`, `stars:10` or `none`. */
const picked = ref('none')
const saving = ref(false)
const error = ref<unknown>(null)

const current = computed(() => validGoal(auth.user?.weekly_goal))
const key = (g: WeeklyGoal | null) => (g ? `${g.kind}:${g.target}` : 'none')
function parse(v: string): WeeklyGoal | null {
  const [kind, n] = v.split(':')
  return validGoal({ kind, target: Number(n) })
}
const kinds: WeeklyGoalKind[] = ['sessions', 'stars']

watch(
  () => props.open,
  async (open) => {
    await nextTick()
    if (open) {
      picked.value = key(current.value)
      error.value = null
      await nextTick() // the radio of the current goal is checked in the DOM before it gets focus
      if (modal.open()) dlg.value?.querySelector<HTMLInputElement>('input:checked')?.focus()
    } else modal.close()
  },
  { immediate: true },
)

function cancel() {
  if (!saving.value) emit('close')
}
function onCancel(e: Event) {
  e.preventDefault()
  cancel()
}
function onBackdrop(e: MouseEvent) {
  if (e.target === dlg.value) cancel()
}

async function save() {
  const goal = parse(picked.value)
  if (sameGoal(goal, current.value)) {
    emit('close')
    return
  }
  saving.value = true
  error.value = null
  try {
    const cele = await auth.setWeeklyGoal(goal)
    emit('saved', goal, cele)
    emit('close')
  } catch (e) {
    error.value = e
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <dialog ref="dlg" class="dialog goal-sheet" aria-labelledby="goal-sheet-title" aria-describedby="goal-sheet-hint" data-testid="goal-sheet" @cancel="onCancel" @click="onBackdrop">
    <form class="body" @submit.prevent="save">
      <h2 id="goal-sheet-title">🎯 {{ t('goals.sheetTitle') }}</h2>
      <p id="goal-sheet-hint" class="hint">{{ t('goals.sheetHint') }}</p>
      <fieldset v-for="k in kinds" :key="k" class="group">
        <legend>{{ k === 'sessions' ? t('goals.kindSessions') : t('goals.kindStars') }}</legend>
        <div class="opts">
          <label v-for="n in GOAL_CHOICES[k]" :key="n" class="opt">
            <input v-model="picked" type="radio" name="weekly-goal" :value="`${k}:${n}`" :data-testid="`goal-opt-${k}-${n}`" />
            <span>{{ k === 'sessions' ? t('goals.optSessions', { n }) : t('goals.optStars', { n }) }}</span>
          </label>
        </div>
      </fieldset>
      <label class="opt opt-none">
        <input v-model="picked" type="radio" name="weekly-goal" value="none" data-testid="goal-opt-none" />
        <span>{{ t('goals.optNone') }}</span>
      </label>
      <p class="hint small">{{ t('goals.rewardHint', { xp: WEEKLY_BONUS_XP }) }} {{ t('goals.weekRule') }}</p>
      <ErrorAlert v-if="error" :error="error" />
      <div class="actions">
        <button type="button" class="btn btn-ghost" :disabled="saving" @click="cancel">{{ t('common.cancel') }}</button>
        <button type="submit" class="btn" :disabled="saving" data-testid="goal-save">{{ t('goals.save') }}</button>
      </div>
    </form>
  </dialog>
</template>

<style scoped>
.dialog {
  border: 0;
  padding: 0;
  border-radius: var(--radius);
  max-width: min(440px, calc(100vw - 1rem));
  width: 100%;
  max-height: calc(100dvh - 1rem);
  overflow: auto;
  box-shadow: 0 20px 60px rgba(var(--shadow-rgb), 0.35);
  color: var(--c-ink);
  background: var(--c-card);
}
.dialog[open] {
  animation: bounce-in 0.2s ease both;
}
.dialog::backdrop {
  background: rgba(20, 14, 52, 0.55);
}
/* phones: a bottom sheet */
@media (max-width: 599px) {
  .dialog {
    margin: auto 0 0;
    max-width: 100vw;
    border-radius: var(--radius) var(--radius) 0 0;
  }
  .dialog[open] {
    animation: sheet-up 0.22s ease both;
  }
}
@keyframes sheet-up {
  from {
    transform: translateY(40px);
    opacity: 0;
  }
}
.body {
  padding: 1.25rem 1.25rem calc(1.25rem + env(safe-area-inset-bottom));
  display: grid;
  gap: 0.75rem;
}
h2 {
  margin: 0;
  font-size: 1.3rem;
}
.hint {
  margin: 0;
  color: var(--c-ink-soft);
}
.small {
  font-size: 0.9rem;
}
.group {
  border: 0;
  margin: 0;
  padding: 0;
  min-width: 0;
}
legend {
  font-weight: 800;
  padding: 0;
  margin-bottom: 0.35rem;
}
.opts {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.5rem;
}
.opt {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 48px;
  padding: 0.35rem 0.4rem;
  border: 2px solid var(--c-line-strong);
  border-radius: 14px;
  background: var(--c-card);
  font-weight: 800;
  text-align: center;
  cursor: pointer;
  overflow-wrap: break-word;
}
.opt input {
  /* the label is the tap target (a click on it checks the radio); the native radio stays for
     keyboard and screen readers, and never sits on top of the label's text catching the click */
  position: absolute;
  opacity: 0;
  inset: 0;
  margin: 0;
  pointer-events: none;
}
.opt:has(input:checked) {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  box-shadow: inset 0 0 0 1px var(--c-primary);
}
.opt:has(input:checked)::before {
  /* a corner tick: it never takes room from the label (no "sessio-ns" at 320px) */
  content: '✓';
  position: absolute;
  top: -0.55rem;
  right: -0.4rem;
  width: 1.3rem;
  height: 1.3rem;
  display: grid;
  place-items: center;
  border-radius: 50%;
  background: var(--c-primary);
  color: var(--c-on-primary);
  font-size: 0.8rem;
  line-height: 1;
}
.opt:has(input:focus-visible) {
  outline: 3px solid var(--c-focus);
  outline-offset: 2px;
}
.opt-none {
  justify-content: center;
}
.actions {
  display: flex;
  justify-content: flex-end;
  flex-wrap: wrap;
  gap: 0.6rem;
  margin-top: 0.25rem;
}
@media (max-width: 380px) {
  .actions .btn {
    flex: 1 1 auto;
  }
}
</style>
