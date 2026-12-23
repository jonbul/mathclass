<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '@/api/client'
import {
  AGENT_NAMES,
  APPLIED_VERSION_MAX,
  SUGGESTION_STATUSES,
  type AdminSuggestion,
  type ClaudeStatus,
  type ControlAction,
  type SuggestionFilter,
  type SuggestionStatus,
} from '@/api/types'
import {
  appliedVersionProblem,
  canMarkApplied,
  canReview,
  canSubmitReview,
  effectiveCounts,
  sortSuggestions,
  suggestionStatus,
} from '@/utils/suggestions'
import SuggestionChip from '@/components/SuggestionChip.vue'
import { useL10n } from '@/composables/useL10n'
import { formatDateTime, formatTime } from '@/utils/format'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import ClaudeTabs, { type TabDef } from '@/components/claude/ClaudeTabs.vue'
import ClaudeRoadmap from '@/components/claude/ClaudeRoadmap.vue'
import ClaudeHistory from '@/components/claude/ClaudeHistory.vue'
import ClaudeResetPassword from '@/components/claude/ClaudeResetPassword.vue'
import ClaudeTeachers from '@/components/claude/ClaudeTeachers.vue'
import { buildRoadmap, tabFromHash, type ClaudeTab } from '@/utils/roadmap'

const REFRESH_MS = 15_000

const { t, te } = useI18n()
const { locale } = useL10n()

const data = ref<ClaudeStatus | null>(null)
const loading = ref(false)
const error = ref<unknown>(null)
const lastRefresh = ref<Date | null>(null)
const confirmAction = ref<ControlAction | null>(null)
const controlBusy = ref(false)
const controlError = ref<unknown>(null)

let timer: ReturnType<typeof setInterval> | undefined
let ctrl: AbortController | null = null

// ---- Suggestions review (admin only; GET/PATCH /api/admin/suggestions) ----
const suggestions = ref<AdminSuggestion[] | null>(null)
const suggError = ref<unknown>(null)
const suggFilter = ref<SuggestionFilter>('pending')
const SUGG_FILTERS: SuggestionFilter[] = [...SUGGESTION_STATUSES, 'all']
/** Server `counts` (unfiltered, uncapped); null = older API → count the list. */
const serverCounts = ref<Partial<Record<SuggestionStatus, number>> | null>(null)
const suggCounts = computed(() => effectiveCounts(serverCounts.value, suggestions.value ?? []))
const suggShown = computed(() =>
  (suggestions.value ?? []).filter((s) => suggFilter.value === 'all' || suggestionStatus(s) === suggFilter.value),
)
const filterCount = (f: SuggestionFilter) => suggCounts.value[f]
/** The open review form: which suggestion, which decision, the reason text. */
const review = ref<{ id: number; status: 'accepted' | 'rejected'; reason: string; tried: boolean } | null>(null)
const reviewBusy = ref(false)
const reviewError = ref<unknown>(null)
let suggCtrl: AbortController | null = null

async function loadSuggestions() {
  suggCtrl?.abort()
  suggCtrl = new AbortController()
  try {
    const r = await api.adminSuggestionsWithCounts('all', { signal: suggCtrl.signal })
    suggestions.value = sortSuggestions(r.suggestions)
    serverCounts.value = r.counts
    suggError.value = null
  } catch (e) {
    if (e instanceof DOMException && e.name === 'AbortError') return
    suggError.value = e
  }
}

function openReview(id: number, status: 'accepted' | 'rejected') {
  applying.value = null
  applyError.value = null
  reviewError.value = null
  review.value = { id, status, reason: '', tried: false }
  nextTick(() => document.getElementById(`sg-reason-${id}`)?.focus())
}

async function sendReview() {
  const r = review.value
  if (!r || reviewBusy.value) return
  r.tried = true
  if (!canSubmitReview(r.status, r.reason)) {
    document.getElementById(`sg-reason-${r.id}`)?.focus()
    return
  }
  reviewBusy.value = true
  reviewError.value = null
  try {
    const reason = r.reason.trim()
    const updated = await api.reviewSuggestion(r.id, reason ? { status: r.status, reason } : { status: r.status })
    if (suggestions.value) {
      suggestions.value = suggestions.value.map((s) =>
        s.id === r.id
          ? { ...s, ...(updated && typeof updated === 'object' && 'id' in updated ? updated : {}), status: r.status, reason: reason || s.reason }
          : s,
      )
    }
    review.value = null
    loadSuggestions()
  } catch (e) {
    reviewError.value = e
  } finally {
    reviewBusy.value = false
  }
}

// ---- Mark as applied (cycle 19; POST /api/admin/suggestions/{id}/applied) ----
/** The open "mark as applied" form: which suggestion and the optional version. */
const applying = ref<{ id: number; version: string; tried: boolean } | null>(null)
const applyBusy = ref(false)
const applyError = ref<unknown>(null)
/** The running build's version (GET /health): the default the server uses when left empty. */
const currentVersion = ref<string | null>(null)
const applyProblem = computed(() => (applying.value ? appliedVersionProblem(applying.value.version) : null))

function openApplied(id: number) {
  review.value = null
  applyError.value = null
  applying.value = { id, version: '', tried: false }
  if (currentVersion.value == null)
    api
      .health()
      .then((h) => (currentVersion.value = typeof h?.version === 'string' ? h.version : null))
      .catch(() => undefined)
  nextTick(() => document.getElementById(`sg-version-${id}`)?.focus())
}

async function sendApplied() {
  const a = applying.value
  if (!a || applyBusy.value) return
  a.tried = true
  if (applyProblem.value) {
    document.getElementById(`sg-version-${a.id}`)?.focus()
    return
  }
  applyBusy.value = true
  applyError.value = null
  try {
    const version = a.version.trim()
    const updated = await api.markSuggestionApplied(a.id, version || undefined)
    if (suggestions.value) {
      suggestions.value = suggestions.value.map((s) =>
        s.id === a.id
          ? {
              ...s,
              applied_at: new Date().toISOString(),
              applied_version: version || currentVersion.value,
              ...(updated && typeof updated === 'object' && 'id' in updated ? updated : {}),
              status: 'applied',
            }
          : s,
      )
    }
    applying.value = null
    loadSuggestions()
  } catch (e) {
    applyError.value = e
    if (e instanceof ApiError && e.code === 'suggestion_wrong_state') {
      // the row changed under us: refresh the list and counts, close the form if it is no longer accepted
      await loadSuggestions()
      const row = suggestions.value?.find((s) => s.id === a.id)
      if (!row || row.status !== 'accepted') applying.value = null
    }
  } finally {
    applyBusy.value = false
  }
}

async function load() {
  loadSuggestions()
  ctrl?.abort()
  ctrl = new AbortController()
  loading.value = true
  try {
    data.value = await api.claudeStatus({ signal: ctrl.signal })
    error.value = null
    lastRefresh.value = new Date()
  } catch (e) {
    if (e instanceof DOMException && e.name === 'AbortError') return
    error.value = e
  } finally {
    loading.value = false
  }
}

function onVisibility() {
  if (document.visibilityState === 'visible') load()
}

onMounted(() => {
  load()
  timer = setInterval(() => {
    if (document.visibilityState !== 'hidden') load()
  }, REFRESH_MS)
  document.addEventListener('visibilitychange', onVisibility)
})
onBeforeUnmount(() => {
  clearInterval(timer)
  ctrl?.abort()
  suggCtrl?.abort()
  document.removeEventListener('visibilitychange', onVisibility)
})

const status = computed(() => data.value?.status ?? null)
const control = computed(() => data.value?.control ?? null)
const stopRequested = computed(() => !!control.value?.stop_requested)

const stateLabel = (s: string | undefined) =>
  s && te(`claude.state.${s}`) ? t(`claude.state.${s}`) : t('claude.state.unknown')
const agentStateLabel = (s: string | undefined) =>
  s && te(`claude.agentState.${s}`) ? t(`claude.agentState.${s}`) : t('claude.agentState.unknown')

// ---- Tab menu (cycle 23): the selected tab lives in the URL hash (#status, #roadmap, …) ----
const route = useRoute()
const router = useRouter()
const tab = computed<ClaudeTab>(() => tabFromHash(route.hash))
function selectTab(id: ClaudeTab, replace = false) {
  const hash = `#${id}`
  if (route.hash === hash) return
  const to = { query: route.query, hash }
  ;(replace ? router.replace(to) : router.push(to)).catch(() => undefined)
}
const plannedCount = computed(() => buildRoadmap(data.value?.plans, status.value?.cycle).next.length)
const tabs = computed<TabDef[]>(() => [
  { id: 'status', label: t('claude.tabs.status') },
  {
    id: 'roadmap',
    label: t('claude.tabs.roadmap'),
    badge: plannedCount.value,
    badgeLabel: t('claude.tabs.plannedCount', { n: plannedCount.value }),
  },
  {
    id: 'suggestions',
    label: t('claude.tabs.suggestions'),
    badge: suggCounts.value.pending,
    badgeLabel: t('claude.tabs.pendingCount', { n: suggCounts.value.pending }),
  },
  { id: 'history', label: t('claude.tabs.history') },
  // cycle 33: grant / revoke the teacher role
  { id: 'teachers', label: t('classes.adminTab') },
])

const agents = computed(() =>
  AGENT_NAMES.map((name) => ({ name, info: status.value?.agents?.[name] ?? null })),
)

function ask(action: ControlAction) {
  controlError.value = null
  confirmAction.value = action
}

async function doControl() {
  const action = confirmAction.value
  confirmAction.value = null
  if (!action) return
  controlBusy.value = true
  controlError.value = null
  try {
    const c = await api.claudeControl(action)
    if (data.value) data.value = { ...data.value, control: c }
    load()
  } catch (e) {
    controlError.value = e
  } finally {
    controlBusy.value = false
  }
}
</script>

<template>
  <div class="claude">
    <header class="head">
      <div>
        <h1>{{ t('claude.title') }}</h1>
        <p class="muted">{{ t('claude.subtitle') }}</p>
      </div>
      <div class="refresh">
        <span class="muted small" aria-live="polite">
          {{ t('claude.autoRefresh') }}<template v-if="lastRefresh">
            · {{ t('claude.lastRefresh', { time: formatTime(lastRefresh, locale) }) }}</template
          >
        </span>
        <button type="button" class="btn btn-ghost btn-sm" :disabled="loading" @click="load">
          <span class="spin-icon" :class="{ spinning: loading }" aria-hidden="true">↻</span>
          {{ t('claude.refresh') }}
        </button>
      </div>
    </header>

    <ErrorAlert :error="error" retry @retry="load" />
    <div v-if="!data && loading" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>

    <template v-if="data">
      <ClaudeTabs :tabs="tabs" :selected="tab" :label="t('claude.tabs.label')" @select="selectTab" />

      <!-- Status (default tab): state, current task, control, agents -->
      <div
        v-show="tab === 'status'"
        id="cpanel-status"
        class="cpanel"
        role="tabpanel"
        aria-labelledby="ctab-status"
        tabindex="0"
      >
        <div class="top-grid">
          <!-- State + cycle -->
          <section class="card state-card" :class="`st-${status?.state ?? 'unknown'}`" aria-labelledby="st-h">
            <h2 id="st-h" class="sr-only">{{ t('claude.title') }}</h2>
            <p class="cycle">{{ t('claude.cycle', { n: status?.cycle ?? 0 }) }}</p>
            <p class="state-badge"><span class="dot" aria-hidden="true" />{{ stateLabel(status?.state) }}</p>
            <p v-if="status?.updated_at" class="muted small">
              {{ t('claude.updated', { time: formatDateTime(status.updated_at, locale) }) }}
            </p>
          </section>

          <!-- Current task -->
          <section class="card task-card" aria-labelledby="task-h">
            <h2 id="task-h">{{ t('claude.currentTask') }}</h2>
            <template v-if="status?.current_task">
              <p class="task-title">{{ status.current_task.title }}</p>
              <p class="task-desc">{{ status.current_task.description }}</p>
              <dl class="meta">
                <div v-if="status.current_task.branch">
                  <dt>{{ t('claude.branch') }}</dt>
                  <dd><code>{{ status.current_task.branch }}</code></dd>
                </div>
                <div v-if="status.current_task.started_at">
                  <dt>{{ t('claude.startedAt') }}</dt>
                  <dd>{{ formatDateTime(status.current_task.started_at, locale) }}</dd>
                </div>
              </dl>
            </template>
            <p v-else class="muted">{{ t('claude.noTask') }}</p>
          </section>

          <!-- Control -->
          <section class="card control-card" :class="{ stopping: stopRequested }" aria-labelledby="ctl-h">
            <h2 id="ctl-h">{{ t('claude.control') }}</h2>
            <p class="ctl-state" role="status">
              {{ stopRequested ? t('claude.stopRequested') : t('claude.running') }}
            </p>
            <p v-if="control?.updated_by" class="muted small">
              {{ t('claude.requestedBy', { user: control.updated_by, time: formatDateTime(control.updated_at, locale) }) }}
            </p>
            <ErrorAlert :error="controlError" />
            <button
              v-if="!stopRequested"
              type="button"
              class="btn btn-red btn-block"
              :disabled="controlBusy"
              @click="ask('stop_after_current')"
            >
              ⏸ {{ t('claude.stopButton') }}
            </button>
            <button
              v-else
              type="button"
              class="btn btn-green btn-block"
              :disabled="controlBusy"
              @click="ask('resume')"
            >
              ▶ {{ t('claude.resumeButton') }}
            </button>
          </section>
        </div>

        <!-- Agents -->
        <section aria-labelledby="ag-h" class="block">
          <h2 id="ag-h">{{ t('claude.agents') }}</h2>
          <ul class="agents">
            <li v-for="a in agents" :key="a.name" class="card agent" :class="`ag-${a.info?.state ?? 'unknown'}`">
              <div class="agent-head">
                <span class="agent-avatar" aria-hidden="true">{{ t(`claude.agent.${a.name}`).slice(0, 1) }}</span>
                <h3>{{ t(`claude.agent.${a.name}`) }}</h3>
                <span class="agent-state"><span class="dot" aria-hidden="true" />{{ agentStateLabel(a.info?.state) }}</span>
              </div>
              <p class="agent-task">{{ a.info?.task || t('claude.noAgentTask') }}</p>
              <p v-if="a.info?.updated_at" class="muted small">
                {{ t('claude.updated', { time: formatDateTime(a.info.updated_at, locale) }) }}
              </p>
            </li>
          </ul>
        </section>
      </div>

      <!-- Roadmap -->
      <div
        v-show="tab === 'roadmap'"
        id="cpanel-roadmap"
        class="cpanel"
        role="tabpanel"
        aria-labelledby="ctab-roadmap"
        tabindex="0"
      >
        <ClaudeRoadmap :plans="data.plans" :cycle="status?.cycle" />
      </div>

      <!-- Suggestions from users (review) -->
      <div
        v-show="tab === 'suggestions'"
        id="cpanel-suggestions"
        class="cpanel"
        role="tabpanel"
        aria-labelledby="ctab-suggestions"
        tabindex="0"
      >
        <section aria-labelledby="sg-h" class="block sugg">
          <h2 id="sg-h">{{ t('claude.sugg.title') }}</h2>
          <ErrorAlert :error="suggError" retry @retry="loadSuggestions" />
          <ErrorAlert v-if="!applying" :error="applyError" data-testid="apply-stale" />
          <div class="sugg-filters" role="group" :aria-label="t('claude.sugg.filter')">
            <button
              v-for="f in SUGG_FILTERS"
              :key="f"
              type="button"
              class="sugg-filter"
              :class="`sf-${f}`"
              :aria-pressed="suggFilter === f ? 'true' : 'false'"
              :data-filter="f"
              @click="suggFilter = f"
            >
              {{ f === 'all' ? t('claude.sugg.all') : t(`suggestions.status.${f}`) }}
              <span class="pill">{{ filterCount(f) }}</span>
            </button>
          </div>
          <ul v-if="suggShown.length" class="sugg-list">
            <li v-for="sg in suggShown" :key="sg.id" class="card sugg-item" :data-id="sg.id">
              <div class="sugg-head">
                <SuggestionChip :status="sg.status" />
                <span class="muted small">
                  <strong>{{ sg.username }}</strong> · {{ String(sg.locale).toUpperCase() }} ·
                  {{ formatDateTime(sg.created_at, locale) }}
                </span>
              </div>
              <p class="sugg-text">{{ sg.text }}</p>
              <p v-if="sg.reason" class="sugg-reason">
                <strong>{{ t('suggestions.reply') }}:</strong> {{ sg.reason }}
              </p>
              <p v-if="sg.reviewed_at" class="muted small">
                {{ t('suggestions.reviewedOn', { date: formatDateTime(sg.reviewed_at, locale) }) }}
              </p>
              <p v-if="suggestionStatus(sg) === 'applied' && (sg.applied_at || sg.applied_version)" class="sugg-applied small">
                <template v-if="sg.applied_at">{{ t('suggestions.appliedOn', { date: formatDateTime(sg.applied_at, locale) }) }}</template>
                <template v-if="sg.applied_at && sg.applied_version"> · </template>
                <template v-if="sg.applied_version">{{ t('suggestions.inVersion', { version: sg.applied_version }) }}</template>
              </p>
              <form v-if="applying && applying.id === sg.id" class="sugg-form sg-applied-form" novalidate @submit.prevent="sendApplied">
                <label :for="`sg-version-${sg.id}`" class="sugg-label">{{ t('claude.sugg.versionLabel') }}</label>
                <input
                  :id="`sg-version-${sg.id}`"
                  v-model="applying.version"
                  class="input"
                  type="text"
                  autocomplete="off"
                  spellcheck="false"
                  :maxlength="APPLIED_VERSION_MAX * 2"
                  :placeholder="currentVersion ?? ''"
                  :aria-invalid="applying.tried && applyProblem ? 'true' : 'false'"
                  :aria-describedby="`sg-vhint-${sg.id} sg-verr-${sg.id}`"
                />
                <p :id="`sg-vhint-${sg.id}`" class="muted small">
                  {{ currentVersion ? t('claude.sugg.versionHint', { version: currentVersion }) : t('claude.sugg.versionHintNoCurrent') }}
                </p>
                <p :id="`sg-verr-${sg.id}`" class="sugg-err" aria-live="polite">
                  <template v-if="applying.tried && applyProblem">
                    {{ applyProblem === 'tooLong' ? t('claude.sugg.versionTooLong', { max: APPLIED_VERSION_MAX }) : t('errors.validation_error') }}
                  </template>
                </p>
                <ErrorAlert :error="applyError" />
                <div class="sugg-actions">
                  <button type="button" class="btn btn-ghost" :disabled="applyBusy" @click="applying = null">
                    {{ t('common.cancel') }}
                  </button>
                  <button type="submit" class="btn sg-applied-confirm" :disabled="applyBusy">
                    ✓ {{ t('claude.sugg.confirmApplied') }}
                  </button>
                </div>
              </form>
              <form v-else-if="review && review.id === sg.id" class="sugg-form" novalidate @submit.prevent="sendReview">
                <label :for="`sg-reason-${sg.id}`" class="sugg-label">
                  {{ review.status === 'rejected' ? t('claude.sugg.reasonLabel') : t('claude.sugg.noteLabel') }}
                </label>
                <textarea
                  :id="`sg-reason-${sg.id}`"
                  v-model="review.reason"
                  class="input"
                  rows="3"
                  maxlength="1000"
                  :required="review.status === 'rejected'"
                  :aria-invalid="review.tried && !canSubmitReview(review.status, review.reason) ? 'true' : 'false'"
                  :aria-describedby="`sg-err-${sg.id}`"
                />
                <p :id="`sg-err-${sg.id}`" class="sugg-err" aria-live="polite">
                  <template v-if="review.tried && !canSubmitReview(review.status, review.reason)">
                    {{ t('claude.sugg.reasonRequired') }}
                  </template>
                </p>
                <ErrorAlert :error="reviewError" />
                <div class="sugg-actions">
                  <button type="button" class="btn btn-ghost" :disabled="reviewBusy" @click="review = null">
                    {{ t('common.cancel') }}
                  </button>
                  <button
                    type="submit"
                    class="btn"
                    :class="review.status === 'rejected' ? 'btn-red' : 'btn-green'"
                    :disabled="reviewBusy"
                  >
                    {{ review.status === 'rejected' ? t('claude.sugg.confirmReject') : t('claude.sugg.confirmAccept') }}
                  </button>
                </div>
              </form>
              <div v-else-if="suggestionStatus(sg) !== 'applied'" class="sugg-actions">
                <button
                  v-if="canMarkApplied(sg)"
                  type="button"
                  class="btn btn-sm sg-applied"
                  @click="openApplied(sg.id)"
                >
                  🎉 {{ t('claude.sugg.markApplied') }}
                </button>
                <button
                  v-if="canReview(sg, 'rejected')"
                  type="button"
                  class="btn btn-ghost btn-sm sg-reject"
                  @click="openReview(sg.id, 'rejected')"
                >
                  ✗ {{ t('claude.sugg.reject') }}
                </button>
                <button
                  v-if="canReview(sg, 'accepted')"
                  type="button"
                  class="btn btn-green btn-sm sg-accept"
                  @click="openReview(sg.id, 'accepted')"
                >
                  ✓ {{ t('claude.sugg.accept') }}
                </button>
              </div>
            </li>
          </ul>
          <p v-else-if="suggestions" class="card muted">{{ t('claude.sugg.empty') }}</p>
        </section>
      </div>

      <!-- History -->
      <div
        v-show="tab === 'history'"
        id="cpanel-history"
        class="cpanel"
        role="tabpanel"
        aria-labelledby="ctab-history"
        tabindex="0"
      >
        <ClaudeHistory :history="data.history" />
      </div>

      <!-- Users: reset a password (cycle 47), teachers (cycle 33) -->
      <div
        v-show="tab === 'teachers'"
        id="cpanel-teachers"
        class="cpanel"
        role="tabpanel"
        aria-labelledby="ctab-teachers"
        tabindex="0"
      >
        <ClaudeResetPassword :active="tab === 'teachers'" />
        <ClaudeTeachers :active="tab === 'teachers'" />
      </div>
    </template>

    <ConfirmDialog
      :open="confirmAction !== null"
      :title="confirmAction === 'resume' ? t('claude.confirmResumeTitle') : t('claude.confirmStopTitle')"
      :message="confirmAction === 'resume' ? t('claude.confirmResume') : t('claude.confirmStop')"
      :confirm-label="confirmAction === 'resume' ? t('claude.resumeButton') : t('claude.stopButton')"
      :danger="confirmAction !== 'resume'"
      @confirm="doControl"
      @cancel="confirmAction = null"
    />
  </div>
</template>

<style scoped>
.sugg-filters {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-bottom: 0.75rem;
}
.sugg-filter {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  min-height: 44px;
  padding: 0.3rem 0.9rem;
  border-radius: 999px;
  border: 2px solid var(--c-line);
  background: var(--c-card);
  font: inherit;
  font-weight: 800;
  color: var(--c-ink);
  cursor: pointer;
}
.sugg-filter[aria-pressed='true'] {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
}
.sugg-filter:focus-visible {
  outline: none;
  box-shadow: var(--focus);
}
.sugg-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.75rem;
}
.sugg-item {
  display: grid;
  gap: 0.5rem;
  padding: 1rem;
}
.sugg-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 0.75rem;
}
.sugg-text,
.sugg-reason {
  margin: 0;
  white-space: pre-line;
  overflow-wrap: anywhere;
}
.sugg-reason {
  background: var(--c-surface-2);
  border-radius: 10px;
  padding: 0.5rem 0.7rem;
}
.sugg-applied {
  margin: 0;
  justify-self: start;
  padding: 0.3rem 0.7rem;
  border-radius: 10px;
  background: var(--c-teal-soft);
  color: var(--c-teal-ink);
  font-weight: 800;
  overflow-wrap: anywhere;
}
.sugg-form p.muted {
  margin: 0;
}
.sugg-form {
  display: grid;
  gap: 0.4rem;
}
.sugg-label {
  font-weight: 800;
}
.sugg-err {
  margin: 0;
  min-height: 1.2em;
  color: var(--c-danger);
  font-weight: 700;
  font-size: 0.92rem;
}
.sugg-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 0.5rem;
}
.claude {
  display: grid;
  gap: 1rem;
}
.head {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  align-items: flex-end;
  gap: 0.75rem;
}
.head h1 {
  margin: 0;
}
.refresh {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.6rem;
}
.btn-sm {
  min-height: 44px;
  padding: 0.4rem 0.9rem;
  font-size: 0.95rem;
}
.spin-icon {
  display: inline-block;
}
.spin-icon.spinning {
  animation: spin 0.8s linear infinite;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.small {
  font-size: 0.88rem;
}
.block h2 {
  margin-bottom: 0.75rem;
}
.top-grid {
  display: grid;
  gap: 1rem;
}
.state-card {
  --st: var(--c-muted);
  --st-soft: var(--c-locked-soft);
  background: linear-gradient(140deg, var(--st-soft), var(--c-card) 80%);
  border-color: var(--st-soft);
}
.st-planning { --st: var(--c-primary-dark); --st-soft: var(--c-primary-soft); }
.st-developing { --st: var(--c-teal-ink); --st-soft: var(--c-teal-soft); }
.st-testing { --st: var(--c-orange-ink); --st-soft: var(--c-orange-soft); }
.st-fixing { --st: var(--c-pink-ink); --st-soft: var(--c-pink-soft); }
.st-deploying { --st: var(--c-green-ink); --st-soft: var(--c-green-soft); }
.st-idle { --st: var(--c-muted); --st-soft: var(--c-locked-soft); }
.st-paused { --st: var(--c-yellow-ink); --st-soft: var(--c-yellow-soft); }
.cycle {
  margin: 0;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  font-size: 0.85rem;
  color: var(--st);
}
.state-badge {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  font-size: 2rem;
  font-weight: 900;
  margin: 0.2rem 0 0.4rem;
  color: var(--st);
}
.state-badge .dot {
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: var(--st);
}
.st-idle .state-badge .dot::after,
.st-paused .state-badge .dot::after {
  animation: none;
  opacity: 0;
}
.task-title {
  font-weight: 900;
  font-size: 1.15rem;
  margin: 0 0 0.25rem;
}
.task-desc {
  color: var(--c-ink-soft);
  white-space: pre-line;
}
.meta {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem 1.5rem;
  margin: 0;
}
.meta dt {
  font-size: 0.8rem;
  font-weight: 800;
  color: var(--c-muted);
  text-transform: uppercase;
}
.meta dd {
  margin: 0;
  font-weight: 700;
}
code {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  background: var(--c-surface-2);
  border-radius: 6px;
  padding: 0.05rem 0.4rem;
  font-size: 0.88em;
  word-break: break-all;
}
.control-card {
  display: grid;
  gap: 0.6rem;
  align-content: start;
}
.control-card h2 {
  margin: 0;
}
.control-card.stopping {
  border-color: var(--c-yellow-line);
  background: var(--c-yellow-soft);
}
.ctl-state {
  font-weight: 800;
  margin: 0;
}

.agents {
  list-style: none;
  padding: 0;
  margin: 0;
  display: grid;
  gap: 0.75rem;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
}
.agent {
  --ag: var(--c-locked);
  padding: 1rem;
  border-left: 6px solid var(--ag);
}
.ag-working { --ag: var(--c-green); }
.ag-waiting { --ag: var(--c-orange); }
.ag-idle { --ag: var(--c-locked); }
.agent-head {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  flex-wrap: wrap;
}
.agent-head h3 {
  margin: 0;
  flex: 1;
}
.agent-avatar {
  width: 38px;
  height: 38px;
  border-radius: 12px;
  display: grid;
  place-items: center;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  font-weight: 900;
}
.agent-state {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  font-weight: 800;
  font-size: 0.88rem;
  color: var(--c-ink-soft);
}
.agent-state .dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: var(--ag);
}
.agent-state .dot::after {
  animation: none;
  opacity: 0;
}
.ag-working .agent-state .dot::after {
  animation: ping 1.6s ease-out infinite;
}
.dot {
  position: relative;
  flex: none;
}
.dot::after {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: inherit;
  animation: ping 1.8s ease-out infinite;
}
@keyframes ping {
  0% {
    transform: scale(1);
    opacity: 0.6;
  }
  100% {
    transform: scale(2.6);
    opacity: 0;
  }
}
.agent-task {
  margin: 0.6rem 0 0.3rem;
  font-weight: 600;
  word-break: break-word;
}

.cpanel {
  display: grid;
  gap: 1rem;
  min-width: 0;
}
.cpanel:focus-visible {
  border-radius: var(--radius-sm);
}

@media (min-width: 760px) {
  .top-grid {
    grid-template-columns: 1fr 1.4fr 1fr;
  }
}
</style>
