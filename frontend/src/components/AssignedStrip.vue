<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import { onReconnect } from '@/offline/connectivity'
import type { PupilAssignment } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { useCurriculumStore } from '@/stores/curriculum'
import { formatDate } from '@/utils/format'
import { assignmentTarget, dayAsIso, isOverdue, openCount, stripOrder } from '@/utils/classroom'

/**
 * "Assigned" strip at the top of the Learn page (cycle 33): the open assignments of the pupil's
 * classes (skill or skip exam, due date, a tick when done). Tapping opens the skill (same rules
 * as the map: its lesson first when never seen) or the world's exam. Shown only when there is at
 * least one; a load error (or an API without classes) just leaves it out.
 */
const { t } = useI18n()
const { l, locale } = useL10n()
const store = useCurriculumStore()

const list = ref<PupilAssignment[]>([])
const items = computed(() => stripOrder(list.value))
const open = computed(() => openCount(list.value))

let failed = false
async function load() {
  failed = false
  try {
    list.value = (await api.myAssignments()).assignments
  } catch {
    failed = true
    list.value = []
  }
}
onMounted(load)
// loaded with no connection: try again when it is back
onBeforeUnmount(
  onReconnect(() => {
    if (failed) load()
  }),
)
defineExpose({ load })

/** A skill the teacher assigned may still be locked for the pupil: no link then. */
function locked(a: PupilAssignment): boolean {
  if (a.kind !== 'skill' || a.skill_id == null) return false
  const found = store.findSkill(a.skill_id)
  return !!found && !found.skill.unlocked
}
/** Read out after the name: done / not done yet (+ locked). */
function srStatus(a: PupilAssignment): string {
  const s = a.status === 'done' ? t('classes.assignedDone') : t('classes.assignedOpen')
  return locked(a) ? `${s}. ${t('classes.assignedLocked')}` : s
}
</script>

<template>
  <section v-if="list.length" class="astrip card" aria-labelledby="astrip-title" data-testid="assigned-strip">
    <div class="as-head">
      <span class="as-icon" aria-hidden="true">📝</span>
      <div class="as-head-text">
        <p class="as-kicker">{{ t('classes.assignedKicker') }}</p>
        <h2 id="astrip-title" class="as-title">
          {{ open > 0 ? t('classes.assignedTitle', { n: open }, open) : t('classes.assignedAllDone') }}
        </h2>
      </div>
    </div>
    <ul class="as-list">
      <li v-for="a in items" :key="a.id" class="as-item" :class="{ done: a.status === 'done' }" :data-assignment-id="a.id">
        <component
          :is="locked(a) || !assignmentTarget(a) ? 'span' : 'RouterLink'"
          :to="locked(a) ? undefined : assignmentTarget(a) ?? undefined"
          class="as-link"
          :class="{ locked: locked(a) }"
          :data-status="a.status"
          data-testid="assigned-item"
        >
          <span class="as-tick" aria-hidden="true">{{ a.status === 'done' ? '✓' : locked(a) ? '🔒' : a.kind === 'exam' ? '🏁' : '▶' }}</span>
          <span class="as-text">
            <span class="as-name">{{ a.kind === 'exam' ? `${t('classes.exam')}: ${l(a.title)}` : l(a.title) }}</span>
            <span class="sr-only">. {{ srStatus(a) }}.</span>
            <span class="as-meta">
              <template v-if="a.due_date">{{ t('classes.due', { date: formatDate(dayAsIso(a.due_date), locale) }) }}</template>
              <span v-if="a.status !== 'done' && isOverdue(a.due_date)" class="as-late"> · {{ t('classes.overdue') }}</span>
              <template v-if="a.due_date"> · </template>{{ a.class_name }}
            </span>
          </span>
        </component>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.astrip {
  margin: 0 auto 1.5rem;
  max-width: 640px;
  padding: 1rem 1.1rem;
  border: 3px solid var(--c-primary-soft);
  display: grid;
  gap: 0.6rem;
  min-width: 0;
  animation: bounce-in 0.3s ease both;
}
.as-head {
  display: flex;
  gap: 0.75rem;
  align-items: center;
}
.as-icon {
  flex: none;
  width: 2.6rem;
  height: 2.6rem;
  display: grid;
  place-items: center;
  font-size: 1.5rem;
  border-radius: 50%;
  background: var(--c-primary-soft);
}
.as-head-text {
  min-width: 0;
}
.as-kicker {
  margin: 0;
  font-weight: 900;
  font-size: 0.8rem;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--c-primary-dark);
}
.as-title {
  margin: 0;
  font-size: clamp(1.05rem, 4.6vw, 1.3rem);
  overflow-wrap: anywhere;
}
/* wraps (never scrolls sideways): one column on phones, more on wide screens */
.as-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 13rem), 1fr));
  gap: 0.5rem;
}
.as-item {
  min-width: 0;
}
.as-link {
  display: flex;
  gap: 0.55rem;
  align-items: flex-start;
  height: 100%;
  min-height: 44px;
  padding: 0.6rem 0.7rem;
  border-radius: 14px;
  border: 2px solid var(--c-line);
  background: var(--c-card);
  color: var(--c-ink);
  text-decoration: none;
}
a.as-link:hover {
  border-color: var(--c-primary);
}
a.as-link:focus-visible {
  box-shadow: var(--focus);
  outline: none;
}
.as-link.locked {
  opacity: 0.8;
  border-style: dashed;
}
.done .as-link {
  background: var(--c-green-soft);
  border-color: var(--c-green-line);
}
.as-tick {
  flex: none;
  width: 1.7rem;
  height: 1.7rem;
  display: grid;
  place-items: center;
  border-radius: 50%;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  font-weight: 900;
  font-size: 0.9rem;
}
.done .as-tick {
  background: var(--c-green-strong);
  color: #fff;
}
.as-text {
  display: grid;
  gap: 0.1rem;
  min-width: 0;
}
.as-name {
  font-weight: 900;
  overflow-wrap: anywhere;
}
.as-meta {
  font-size: 0.85rem;
  font-weight: 700;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
.done .as-meta {
  color: var(--c-green-ink);
}
.as-late {
  color: var(--c-danger);
}
</style>
