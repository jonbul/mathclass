<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { api, ApiError } from '@/api/client'
import type { Pupil, TeacherAssignment, TeacherClass, WorldOverview } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { useCurriculumStore } from '@/stores/curriculum'
import { formatDate, formatPercent } from '@/utils/format'
import {
  classroomErrorText,
  DEFAULT_DIR,
  dayAsIso,
  formatCode,
  isOverdue,
  isValidClassName,
  maxDueDate,
  NAME_MAX,
  PUPIL_SORTS,
  sortPupils,
  STATUS_KEY,
  todayIso,
  totalPupils,
  type PupilSort,
  type SortDir,
} from '@/utils/classroom'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'

/**
 * One class of a teacher (cycle 33): code / rename / new code / archive, and three sections —
 * pupils (sortable; only username, level, stars, last active, current world, sessions this week
 * and weak skills), the per-skill overview of a world, and the assignments with their status per
 * pupil. An archived class is read-only.
 */
const props = defineProps<{ classId: number }>()
const { t } = useI18n()
const { l, locale } = useL10n()
const curriculum = useCurriculumStore()

const cls = ref<TeacherClass | null>(null)
const pupils = ref<Pupil[]>([])
const loading = ref(true)
const loadError = ref<unknown>(null)
const notFound = computed(() => loadError.value instanceof ApiError && loadError.value.code === 'not_found')
const archived = computed(() => !!cls.value?.archived_at)
/** Status line (announced) and the last action's error. */
const flash = ref('')
const actionError = ref<unknown>(null)
const actionLimit = computed(() => {
  const x = classroomErrorText(actionError.value)
  return x ? t(x.key, x.params) : ''
})
const busy = ref(false)

const worlds = computed(() => curriculum.data?.worlds ?? [])
const worldOrder = computed(() => Object.fromEntries(worlds.value.map((w) => [w.key, w.order])))
const worldTitle = (key: string | null) => {
  if (!key) return '—'
  const w = worlds.value.find((x) => x.key === key)
  return w ? l(w.title) : key
}
const skillTitle = (id: number, key: string) => {
  const f = curriculum.findSkill(id)
  return f ? l(f.skill.title) : key
}

async function load() {
  loading.value = true
  loadError.value = null
  try {
    const [r] = await Promise.all([api.teacherClass(props.classId), curriculum.load()])
    cls.value = r.class
    pupils.value = r.pupils
    if (!overviewWorld.value) overviewWorld.value = defaultWorld()
  } catch (e) {
    loadError.value = e
  } finally {
    loading.value = false
  }
}
onMounted(() => {
  load()
  loadAssignments()
})

function done(msg: string) {
  actionError.value = null
  flash.value = msg
}

// ---- header actions: rename, copy, new code, archive ----
const renaming = ref(false)
const newName = ref('')
const renameInput = ref<HTMLInputElement | null>(null)
const renameInvalid = ref(false)
function startRename() {
  newName.value = cls.value?.name ?? ''
  renameInvalid.value = false
  renaming.value = true
  nextTick(() => renameInput.value?.focus())
}
async function saveRename() {
  if (!cls.value || busy.value) return
  if (!isValidClassName(newName.value)) {
    renameInvalid.value = true
    return
  }
  busy.value = true
  try {
    cls.value = await api.renameClass(cls.value.id, newName.value.trim())
    renaming.value = false
    done(t('classes.renamed'))
  } catch (e) {
    actionError.value = e
  } finally {
    busy.value = false
  }
}

const canCopy = typeof navigator !== 'undefined' && !!navigator.clipboard?.writeText
async function copyCode() {
  const c = cls.value?.join_code
  if (!c) return
  try {
    await navigator.clipboard.writeText(c)
    done(t('classes.copied'))
  } catch {
    /* clipboard refused: the code is on screen anyway */
  }
}

type Confirm = { kind: 'code' } | { kind: 'archive' } | { kind: 'remove'; username: string } | { kind: 'close'; a: TeacherAssignment }
const confirm = ref<Confirm | null>(null)
const confirmTexts = computed(() => {
  const c = confirm.value
  const name = cls.value?.name ?? ''
  if (!c) return { title: '', message: '', label: '', danger: false }
  switch (c.kind) {
    case 'code':
      return { title: t('classes.regenerateTitle'), message: t('classes.regenerateConfirm'), label: t('classes.regenerate'), danger: false }
    case 'archive':
      return { title: t('classes.archiveTitle', { name }), message: t('classes.archiveConfirm'), label: t('classes.archive'), danger: true }
    case 'remove':
      return {
        title: t('classes.removeTitle', { name: c.username }),
        message: t('classes.removeConfirm', { name: c.username }),
        label: t('classes.remove'),
        danger: true,
      }
    default:
      return { title: t('classes.closeAssignmentTitle'), message: t('classes.closeAssignmentConfirm'), label: t('classes.closeAssignment'), danger: false }
  }
})

async function doConfirm() {
  const c = confirm.value
  const k = cls.value
  if (!c || !k || busy.value) return
  busy.value = true
  try {
    if (c.kind === 'code') {
      cls.value = await api.regenerateClassCode(k.id)
      done(t('classes.regenerated'))
    } else if (c.kind === 'archive') {
      cls.value = await api.archiveClass(k.id)
      pupils.value = []
      done(t('classes.archived', { name: k.name }))
      loadAssignments()
    } else if (c.kind === 'remove') {
      await api.removePupil(k.id, c.username)
      pupils.value = pupils.value.filter((p) => p.username !== c.username)
      if (cls.value) cls.value = { ...cls.value, pupils: Math.max(0, cls.value.pupils - 1) }
      done(t('classes.removed', { name: c.username }))
      loadAssignments()
      if (overviewWorld.value) loadOverview()
    } else {
      const updated = await api.closeAssignment(k.id, c.a.id)
      assignments.value = [
        ...assignments.value.filter((a) => a.id !== c.a.id && !a.closed_at),
        updated,
        ...assignments.value.filter((a) => a.id !== c.a.id && !!a.closed_at),
      ]
      if (cls.value) cls.value = { ...cls.value, open_assignments: Math.max(0, cls.value.open_assignments - 1) }
      done(t('classes.closedAssignment'))
    }
  } catch (e) {
    actionError.value = e
  } finally {
    confirm.value = null
    busy.value = false
  }
}

// ---- sections (tabs) ----
type Section = 'pupils' | 'skills' | 'assignments'
const SECTIONS: Section[] = ['pupils', 'skills', 'assignments']
const section = ref<Section>('pupils')
const sectionLabel = (s: Section) =>
  s === 'pupils' ? t('classes.tabPupils') : s === 'skills' ? t('classes.tabSkills') : t('classes.tabAssignments')
function onTabKey(e: KeyboardEvent, i: number) {
  const n = SECTIONS.length
  let to: number | null = null
  if (e.key === 'ArrowRight' || e.key === 'ArrowDown') to = (i + 1) % n
  else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') to = (i - 1 + n) % n
  else if (e.key === 'Home') to = 0
  else if (e.key === 'End') to = n - 1
  if (to === null) return
  e.preventDefault()
  section.value = SECTIONS[to]
  nextTick(() => document.getElementById(`ctab-${SECTIONS[to!]}`)?.focus())
}

// ---- pupils ----
const sortKey = ref<PupilSort>('username')
const sortDir = ref<SortDir>('asc')
watch(sortKey, (k) => (sortDir.value = DEFAULT_DIR[k]))
const sorted = computed(() => sortPupils(pupils.value, sortKey.value, sortDir.value, worldOrder.value))
const SORT_LABEL: Record<PupilSort, string> = {
  username: 'classes.sortName',
  level: 'classes.sortLevel',
  stars: 'classes.sortStars',
  last_active: 'classes.sortLastActive',
  world: 'classes.sortWorld',
  sessions: 'classes.sortSessions',
}
function toggleDir() {
  sortDir.value = sortDir.value === 'asc' ? 'desc' : 'asc'
}

// ---- per-skill overview ----
const overviewWorld = ref('')
const overview = ref<WorldOverview | null>(null)
const overviewError = ref<unknown>(null)
const overviewLoading = ref(false)
/** The world most pupils are in (else the first one). */
function defaultWorld(): string {
  const counts = new Map<string, number>()
  for (const p of pupils.value) if (p.current_world) counts.set(p.current_world, (counts.get(p.current_world) ?? 0) + 1)
  let best = ''
  let n = 0
  for (const [k, c] of counts) if (c > n) [best, n] = [k, c]
  return best || worlds.value[0]?.key || ''
}
let ovCtrl: AbortController | null = null
async function loadOverview() {
  if (!overviewWorld.value) return
  ovCtrl?.abort()
  ovCtrl = new AbortController()
  overviewLoading.value = true
  overviewError.value = null
  try {
    overview.value = await api.classWorld(props.classId, overviewWorld.value, { signal: ovCtrl.signal })
  } catch (e) {
    if (e instanceof DOMException && e.name === 'AbortError') return
    overviewError.value = e
  } finally {
    overviewLoading.value = false
  }
}
watch([section, overviewWorld], ([s]) => {
  if (s === 'skills' && overviewWorld.value && overview.value?.world_key !== overviewWorld.value) loadOverview()
})

// ---- assignments ----
const assignments = ref<TeacherAssignment[]>([])
const assignmentsError = ref<unknown>(null)
const openAssignments = computed(() => assignments.value.filter((a) => !a.closed_at))
const closedAssignments = computed(() => assignments.value.filter((a) => !!a.closed_at))
async function loadAssignments() {
  try {
    assignments.value = await api.classAssignments(props.classId)
    assignmentsError.value = null
  } catch (e) {
    assignmentsError.value = e
  }
}
/** `skill:<key>` or `exam:<world_key>` */
const pick = ref('')
const due = ref('')
const pickInvalid = ref(false)
const assigning = ref(false)
const today = todayIso()
const maxDue = maxDueDate()
const assignmentName = (a: TeacherAssignment) =>
  a.kind === 'exam' ? t('classes.examOption', { world: l(a.title) }) : l(a.title)
async function assign() {
  actionError.value = null
  flash.value = ''
  const [kind, key] = pick.value.split(':')
  if (!key) {
    pickInvalid.value = true
    return
  }
  pickInvalid.value = false
  if (assigning.value) return
  assigning.value = true
  try {
    const body = kind === 'exam' ? { exam_world_key: key } : { skill_key: key }
    const a = await api.createAssignment(props.classId, { ...body, due_date: due.value || null })
    assignments.value = [a, ...assignments.value]
    if (cls.value) cls.value = { ...cls.value, open_assignments: cls.value.open_assignments + 1 }
    pick.value = ''
    due.value = ''
    done(t('classes.assigned'))
  } catch (e) {
    actionError.value = e
  } finally {
    assigning.value = false
  }
}
</script>

<template>
  <div class="class-page">
    <RouterLink to="/classes" class="back">‹ {{ t('classes.backToList') }}</RouterLink>

    <div v-if="loading && !cls" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <p v-else-if="notFound" class="card muted" data-testid="class-not-found">{{ t('classes.notFound') }}</p>
    <ErrorAlert v-else-if="loadError && !cls" :error="loadError" retry @retry="load" />

    <template v-if="cls">
      <header class="card class-head">
        <div v-if="!renaming" class="title-row">
          <h1 class="cname" data-testid="class-title">{{ cls.name }}</h1>
          <button v-if="!archived" type="button" class="btn btn-ghost btn-sm" data-action="rename" @click="startRename">
            {{ t('classes.rename') }}
          </button>
        </div>
        <form v-else class="rename-form" novalidate @submit.prevent="saveRename">
          <h1 class="sr-only">{{ cls.name }}</h1>
          <div class="field">
            <label for="cv-name">{{ t('classes.renameTitle') }}</label>
            <input
              id="cv-name"
              ref="renameInput"
              v-model="newName"
              class="input"
              type="text"
              autocomplete="off"
              :maxlength="NAME_MAX"
              :aria-invalid="renameInvalid ? 'true' : 'false'"
              aria-describedby="cv-name-hint cv-name-error"
              data-testid="rename-input"
            />
            <p id="cv-name-hint" class="hint">{{ t('classes.nameHint') }}</p>
            <p id="cv-name-error" class="field-error" role="alert">
              <template v-if="renameInvalid">{{ t('classes.nameInvalid') }}</template>
            </p>
          </div>
          <div class="row-actions">
            <button type="submit" class="btn btn-sm" :disabled="busy" data-action="save-name">{{ t('classes.save') }}</button>
            <button type="button" class="btn btn-ghost btn-sm" @click="renaming = false">{{ t('common.cancel') }}</button>
          </div>
        </form>

        <p v-if="archived" class="notice" data-testid="class-archived">
          {{ t('classes.purgeOn', { date: formatDate(cls.purge_at, locale) }) }}
        </p>
        <div v-else class="code-box">
          <span class="code-label">{{ t('classes.code') }}</span>
          <span class="code" data-testid="class-code-value">{{ formatCode(cls.join_code) }}</span>
          <span class="code-actions">
            <button v-if="canCopy" type="button" class="btn btn-ghost btn-sm" data-action="copy-code" @click="copyCode">
              {{ t('classes.copyCode') }}
            </button>
            <button type="button" class="btn btn-ghost btn-sm" :disabled="busy" data-action="new-code" @click="confirm = { kind: 'code' }">
              {{ t('classes.regenerate') }}
            </button>
          </span>
          <p class="muted small code-hint">{{ t('classes.codeHint') }}</p>
        </div>
        <p class="muted small">
          {{ t('classes.pupilsCount', { n: cls.pupils }, cls.pupils) }} ·
          {{ t('classes.openAssignments', { n: cls.open_assignments }, cls.open_assignments) }}
        </p>
      </header>

      <p class="sr-only" role="status" aria-live="polite">{{ flash }}</p>
      <p v-if="flash" class="flash" aria-hidden="true">✓ {{ flash }}</p>
      <p v-if="actionLimit" class="notice" role="alert" data-testid="class-action-limit">{{ actionLimit }}</p>
      <ErrorAlert v-else :error="actionError" />

      <div class="tabs" role="tablist" :aria-label="t('classes.sectionsLabel')">
        <button
          v-for="(s, i) in SECTIONS"
          :id="`ctab-${s}`"
          :key="s"
          type="button"
          role="tab"
          class="tab"
          :data-tab="s"
          :aria-selected="section === s ? 'true' : 'false'"
          :aria-controls="`cpanel-${s}`"
          :tabindex="section === s ? 0 : -1"
          @click="section = s"
          @keydown="onTabKey($event, i)"
        >
          {{ sectionLabel(s) }}
        </button>
      </div>

      <!-- Pupils -->
      <div v-show="section === 'pupils'" id="cpanel-pupils" class="panel" role="tabpanel" aria-labelledby="ctab-pupils" tabindex="0">
        <p class="muted small">🔒 {{ t('classes.privacyNote') }}</p>
        <p v-if="!pupils.length" class="card muted empty" data-testid="no-pupils">{{ t('classes.noPupils') }}</p>
        <template v-else>
          <div class="sort-row">
            <label for="cv-sort">{{ t('classes.sortBy') }}</label>
            <select id="cv-sort" v-model="sortKey" class="input select" data-testid="pupil-sort">
              <option v-for="k in PUPIL_SORTS" :key="k" :value="k">{{ t(SORT_LABEL[k]) }}</option>
            </select>
            <button type="button" class="btn btn-ghost btn-sm" data-testid="pupil-sort-dir" @click="toggleDir">
              <span aria-hidden="true">{{ sortDir === 'asc' ? '↑' : '↓' }}</span>
              {{ sortDir === 'asc' ? t('classes.sortAsc') : t('classes.sortDesc') }}
            </button>
          </div>
          <p class="muted small">{{ t('classes.weakHint') }}</p>
          <ul class="pupils" :aria-label="t('classes.pupilsCaption')" data-testid="pupils">
            <li v-for="p in sorted" :key="p.username" class="card pupil" :data-username="p.username">
              <div class="pupil-head">
                <span class="avatar" aria-hidden="true">{{ p.username.slice(0, 1).toUpperCase() }}</span>
                <h3 class="pname">{{ p.username }}</h3>
                <button
                  v-if="!archived"
                  type="button"
                  class="btn-link remove"
                  :disabled="busy"
                  :aria-label="t('classes.removeFor', { name: p.username })"
                  data-action="remove-pupil"
                  @click="confirm = { kind: 'remove', username: p.username }"
                >
                  {{ t('classes.remove') }}
                </button>
              </div>
              <dl class="pstats">
                <div><dt>{{ t('classes.colLevel') }}</dt><dd data-col="level">{{ p.level }}</dd></div>
                <div><dt>{{ t('classes.colStars') }}</dt><dd data-col="stars"><span aria-hidden="true">★ </span>{{ p.stars_total }}</dd></div>
                <div><dt>{{ t('classes.colLastActive') }}</dt><dd>{{ p.last_active_date ? formatDate(dayAsIso(p.last_active_date), locale) : t('classes.never') }}</dd></div>
                <div><dt>{{ t('classes.colSessions') }}</dt><dd>{{ p.sessions_this_week }}</dd></div>
                <div class="wide"><dt>{{ t('classes.colWorld') }}</dt><dd>{{ worldTitle(p.current_world) }}</dd></div>
                <div class="wide">
                  <dt>{{ t('classes.colWeak') }}</dt>
                  <dd>
                    <ul v-if="p.weak_skills.length" class="weak">
                      <li v-for="w in p.weak_skills" :key="w.skill_id">
                        {{ t('classes.weakItem', { skill: skillTitle(w.skill_id, w.skill_key), pct: formatPercent(w.accuracy, locale) }) }}
                      </li>
                    </ul>
                    <template v-else>{{ t('classes.noWeak') }}</template>
                  </dd>
                </div>
              </dl>
            </li>
          </ul>
        </template>
      </div>

      <!-- Per-skill overview -->
      <div v-show="section === 'skills'" id="cpanel-skills" class="panel" role="tabpanel" aria-labelledby="ctab-skills" tabindex="0">
        <div class="sort-row">
          <label for="cv-world">{{ t('classes.worldLabel') }}</label>
          <select id="cv-world" v-model="overviewWorld" class="input select" data-testid="overview-world">
            <option v-for="w in worlds" :key="w.key" :value="w.key">{{ l(w.title) }}</option>
          </select>
        </div>
        <p class="muted small">{{ t('classes.skillsHint') }}</p>
        <div v-if="overviewLoading && !overview" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
        <ErrorAlert v-else-if="overviewError" :error="overviewError" retry @retry="loadOverview" />
        <ul v-if="overview" class="ov-list" :aria-label="t('classes.skillsCaption', { world: l(overview.title) })" data-testid="overview">
          <li v-for="s in overview.skills" :key="s.skill_id" class="card ov-skill">
            <h3 class="ov-name">{{ l(s.title) }}</h3>
            <dl class="ov-stars">
              <div v-for="(n, i) in s.stars" :key="i" :class="`st-${i}`">
                <dt>
                  <span aria-hidden="true">{{ t('classes.starsCol', { n: i }) }}</span>
                  <span class="sr-only">{{ t('classes.starsColLabel', { n: i }) }}</span>
                </dt>
                <dd>{{ n }}</dd>
              </div>
              <div class="ov-acc">
                <dt>{{ t('classes.colAccuracy') }}</dt>
                <dd>{{ s.accuracy == null ? t('classes.noAnswers') : formatPercent(s.accuracy, locale) }}</dd>
              </div>
            </dl>
          </li>
        </ul>
      </div>

      <!-- Assignments -->
      <div
        v-show="section === 'assignments'"
        id="cpanel-assignments"
        class="panel"
        role="tabpanel"
        aria-labelledby="ctab-assignments"
        tabindex="0"
      >
        <section v-if="!archived" class="card assign" aria-labelledby="cv-assign-title">
          <h2 id="cv-assign-title">{{ t('classes.assignTitle') }}</h2>
          <form class="assign-form" novalidate @submit.prevent="assign">
            <div class="field">
              <label for="cv-pick">{{ t('classes.assignWhat') }}</label>
              <select
                id="cv-pick"
                v-model="pick"
                class="input select"
                :aria-invalid="pickInvalid ? 'true' : 'false'"
                aria-describedby="cv-pick-error"
                data-testid="assign-pick"
              >
                <option value="">{{ t('classes.assignPick') }}</option>
                <optgroup v-for="w in worlds" :key="w.key" :label="l(w.title)">
                  <option v-for="s in w.skills" :key="s.key" :value="`skill:${s.key}`">{{ l(s.title) }}</option>
                  <option :value="`exam:${w.key}`">{{ t('classes.examOption', { world: l(w.title) }) }}</option>
                </optgroup>
              </select>
              <p id="cv-pick-error" class="field-error" role="alert">
                <template v-if="pickInvalid">{{ t('classes.pickSomething') }}</template>
              </p>
            </div>
            <div class="field">
              <label for="cv-due">{{ t('classes.dueLabel') }}</label>
              <input id="cv-due" v-model="due" class="input date" type="date" :min="today" :max="maxDue" data-testid="assign-due" />
            </div>
            <button type="submit" class="btn" :disabled="assigning" data-testid="assign-submit">
              {{ assigning ? t('classes.assigning') : t('classes.assign') }}
            </button>
          </form>
        </section>

        <ErrorAlert v-if="assignmentsError" :error="assignmentsError" retry @retry="loadAssignments" />
        <h2 class="list-title">{{ t('classes.assignmentsTitle') }}</h2>
        <p v-if="!openAssignments.length" class="card muted empty" data-testid="no-assignments">{{ t('classes.noAssignments') }}</p>
        <ul v-else class="assignments" data-testid="assignments">
          <li v-for="a in openAssignments" :key="a.id" class="card assignment" :data-assignment-id="a.id">
            <div class="a-head">
              <h3 class="a-name">{{ assignmentName(a) }}</h3>
              <button
                v-if="!archived"
                type="button"
                class="btn-link"
                :disabled="busy"
                :aria-label="t('classes.closeAssignmentFor', { name: assignmentName(a) })"
                data-action="close-assignment"
                @click="confirm = { kind: 'close', a }"
              >
                {{ t('classes.closeAssignment') }}
              </button>
            </div>
            <p class="a-meta">
              <span>{{ a.due_date ? t('classes.due', { date: formatDate(dayAsIso(a.due_date), locale) }) : t('classes.noDue') }}</span>
              <span v-if="isOverdue(a.due_date)" class="late"> · {{ t('classes.overdue') }}</span>
            </p>
            <p class="a-count" data-testid="assignment-done-count">
              {{ t('classes.doneCount', { done: a.counts.done, total: totalPupils(a) }) }}
            </p>
            <RouterLink
              v-if="a.skill_id"
              :to="`/worksheet/${a.skill_id}`"
              class="a-print"
              :aria-label="t('worksheet.openFor', { skill: assignmentName(a) })"
              data-action="print-worksheet"
            >
              <span aria-hidden="true">🖨</span> {{ t('worksheet.open') }}
            </RouterLink>
            <details v-if="a.pupils.length" class="a-pupils">
              <summary>{{ t('classes.perPupil') }}</summary>
              <ul>
                <li v-for="p in a.pupils" :key="p.username" :class="`s-${p.status}`" :data-username="p.username" :data-status="p.status">
                  <span class="s-dot" aria-hidden="true">{{ p.status === 'done' ? '✓' : p.status === 'in_progress' ? '…' : '○' }}</span>
                  <span class="s-name">{{ p.username }}</span>
                  <span class="s-text">{{ t(STATUS_KEY[p.status]) }}</span>
                </li>
              </ul>
            </details>
          </li>
        </ul>
        <details v-if="closedAssignments.length" class="closed">
          <summary>{{ t('classes.closedTitle') }} ({{ closedAssignments.length }})</summary>
          <ul class="closed-list">
            <li v-for="a in closedAssignments" :key="a.id">
              <strong>{{ assignmentName(a) }}</strong>
              <span class="muted small">
                · {{ t('classes.closedOn', { date: formatDate(a.closed_at, locale) }) }} ·
                {{ t('classes.doneCount', { done: a.counts.done, total: totalPupils(a) }) }}
              </span>
            </li>
          </ul>
        </details>
      </div>

      <section v-if="!archived" class="danger-zone">
        <button type="button" class="btn btn-ghost btn-sm" :disabled="busy" data-action="archive" @click="confirm = { kind: 'archive' }">
          {{ t('classes.archive') }}
        </button>
      </section>
    </template>

    <ConfirmDialog
      :open="confirm !== null"
      :title="confirmTexts.title"
      :message="confirmTexts.message"
      :confirm-label="confirmTexts.label"
      :danger="confirmTexts.danger"
      :busy="busy"
      @confirm="doConfirm"
      @cancel="confirm = null"
    />
  </div>
</template>

<style scoped>
.class-page {
  max-width: 900px;
  margin: 0 auto;
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 1rem;
}
.back {
  justify-self: start;
  min-height: 44px;
  display: inline-flex;
  align-items: center;
  font-weight: 800;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.small {
  font-size: 0.9rem;
  font-weight: 700;
}
.class-head {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 0.75rem;
  min-width: 0;
}
.title-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 1rem;
}
.cname {
  margin: 0;
  overflow-wrap: anywhere;
  min-width: 0;
}
.rename-form {
  display: grid;
  gap: 0.5rem;
}
.row-actions,
.code-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}
.code-box {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.4rem 0.75rem;
  padding: 0.75rem 0.9rem;
  border-radius: 14px;
  background: var(--c-primary-soft);
}
.code-label {
  font-weight: 800;
}
.code {
  font-family: var(--font-num);
  font-size: 1.5rem;
  font-weight: 900;
  letter-spacing: 0.1em;
  color: var(--c-primary-dark);
}
.code-hint {
  flex-basis: 100%;
  color: var(--c-ink-soft);
}
.btn-sm {
  min-height: 44px;
  padding: 0.35rem 0.9rem;
  font-size: 0.95rem;
}
.flash {
  margin: 0;
  color: var(--c-success);
  font-weight: 800;
}
.notice {
  margin: 0;
}
.field-error:empty {
  display: none;
}
.tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
}
.tab {
  min-height: 44px;
  padding: 0.4rem 1rem;
  border-radius: 999px;
  border: 2px solid var(--c-line);
  background: var(--c-card);
  color: var(--c-ink);
  font: inherit;
  font-weight: 800;
  cursor: pointer;
}
.tab[aria-selected='true'] {
  background: var(--c-primary);
  border-color: var(--c-primary);
  color: var(--c-on-primary);
}
.tab:focus-visible,
.panel:focus-visible {
  outline: none;
  box-shadow: var(--focus);
}
.panel {
  display: grid;
  /* minmax(0, …): a long world / skill name in a select never widens the page (320px) */
  grid-template-columns: minmax(0, 1fr);
  gap: 0.75rem;
  min-width: 0;
  border-radius: var(--radius);
}
.empty {
  text-align: center;
}
.sort-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
.sort-row label {
  font-weight: 800;
}
.select {
  width: auto;
  max-width: 100%;
  min-width: 0;
  flex: 1 1 12rem;
}
.pupils,
.ov-list,
.assignments {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 18rem), 1fr));
  gap: 0.75rem;
}
.pupil,
.ov-skill,
.assignment {
  min-width: 0;
  padding: 1rem;
  display: grid;
  gap: 0.5rem;
  align-content: start;
}
.pupil-head {
  display: flex;
  align-items: center;
  gap: 0.6rem;
}
.avatar {
  flex: none;
  width: 40px;
  height: 40px;
  border-radius: 12px;
  display: grid;
  place-items: center;
  font-weight: 900;
  color: #fff;
  background: linear-gradient(135deg, var(--c-primary), var(--c-pink));
}
.pname {
  margin: 0;
  font-size: 1.05rem;
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}
.remove {
  flex: none;
  color: var(--c-danger);
}
.pstats,
.ov-stars {
  margin: 0;
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.4rem 0.75rem;
}
.pstats dt,
.ov-stars dt {
  font-size: 0.8rem;
  font-weight: 800;
  color: var(--c-muted);
}
.pstats dd,
.ov-stars dd {
  margin: 0;
  font-weight: 800;
  overflow-wrap: anywhere;
}
.pstats .wide,
.ov-acc {
  grid-column: 1 / -1;
}
.weak {
  margin: 0;
  padding-left: 1.1rem;
}
.ov-name,
.a-name {
  margin: 0;
  font-size: 1.02rem;
  overflow-wrap: anywhere;
  min-width: 0;
}
.ov-stars {
  grid-template-columns: repeat(4, minmax(0, 1fr));
}
.ov-stars dd {
  font-family: var(--font-num);
  font-size: 1.15rem;
}
.assign {
  display: grid;
  gap: 0.6rem;
}
.assign h2,
.list-title {
  margin: 0;
  font-size: 1.15rem;
}
.assign-form {
  display: grid;
  gap: 0.75rem;
  justify-items: start;
}
.assign-form .field {
  width: 100%;
  grid-template-columns: minmax(0, 1fr);
}
.assign-form .select {
  width: 100%;
}
.date {
  width: auto;
  max-width: 100%;
}
.a-print {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  min-height: 44px;
  font-weight: 800;
}
.a-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.5rem;
}
.a-meta,
.a-count {
  margin: 0;
  font-weight: 700;
}
.late {
  color: var(--c-danger);
}
.a-pupils summary,
.closed summary {
  min-height: 44px;
  display: flex;
  align-items: center;
  cursor: pointer;
  font-weight: 800;
}
.a-pupils ul,
.closed-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.25rem;
}
.a-pupils li {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
  align-items: center;
}
.s-dot {
  width: 1.4rem;
  height: 1.4rem;
  display: inline-grid;
  place-items: center;
  border-radius: 50%;
  background: var(--c-primary-soft);
  font-weight: 900;
  font-size: 0.8rem;
}
.s-done .s-dot {
  background: var(--c-green-strong);
  color: #fff;
}
.s-name {
  font-weight: 800;
  overflow-wrap: anywhere;
}
.s-text {
  color: var(--c-ink-soft);
  font-weight: 700;
  font-size: 0.9rem;
}
.closed-list li {
  overflow-wrap: anywhere;
}
.danger-zone {
  display: flex;
  justify-content: flex-end;
}
</style>
