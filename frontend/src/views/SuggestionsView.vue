<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api, ApiError } from '@/api/client'
import { SUGGESTION_MAX, SUGGESTION_MAX_PENDING, SUGGESTION_MIN, type Suggestion } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { formatDate, formatDateTime } from '@/utils/format'
import { countByStatus, sortSuggestions, suggestionLength, suggestionProblem } from '@/utils/suggestions'
import ErrorAlert from '@/components/ErrorAlert.vue'
import SuggestionChip from '@/components/SuggestionChip.vue'

/**
 * One-way channel user → team: the form and the user's OWN suggestions (GET /suggestions/mine).
 * Nothing here ever shows another user's suggestion.
 */
const { t } = useI18n()
const { locale } = useL10n()

const text = ref('')
const touched = ref(false)
const sending = ref(false)
const sendError = ref<unknown>(null)
const sent = ref(false)
const rateLimited = ref(false)

const list = ref<Suggestion[]>([])
const loading = ref(true)
const loadError = ref<unknown>(null)

async function load() {
  loading.value = true
  loadError.value = null
  try {
    list.value = sortSuggestions(await api.mySuggestions())
  } catch (e) {
    loadError.value = e
  } finally {
    loading.value = false
  }
}
onMounted(load)

const length = computed(() => suggestionLength(text.value))
const problem = computed(() => suggestionProblem(text.value))
const showProblem = computed(() => (touched.value || length.value > SUGGESTION_MAX) && problem.value !== null)
const pending = computed(() => countByStatus(list.value).pending)
const atLimit = computed(() => rateLimited.value || pending.value >= SUGGESTION_MAX_PENDING)

function onInput(e: Event) {
  text.value = (e.target as HTMLTextAreaElement).value
  sent.value = false
}

async function submit() {
  touched.value = true
  sent.value = false
  if (problem.value || sending.value || atLimit.value) return
  sending.value = true
  sendError.value = null
  try {
    const s = await api.createSuggestion(text.value.trim())
    if (s && typeof s === 'object' && 'id' in s) list.value = sortSuggestions([s, ...list.value.filter((x) => x.id !== s.id)])
    else await load()
    text.value = ''
    touched.value = false
    sent.value = true
  } catch (e) {
    if (e instanceof ApiError && e.code === 'rate_limited') {
      // Keep what the user typed (they may copy it or send it later) and refresh the list: the
      // pending suggestions that caused the limit may have been sent from another device.
      rateLimited.value = true
      load()
    } else sendError.value = e
  } finally {
    sending.value = false
  }
}
</script>

<template>
  <div class="suggestions">
    <header class="head">
      <h1>{{ t('suggestions.title') }}</h1>
      <p class="muted">{{ t('suggestions.subtitle') }}</p>
    </header>

    <section class="card" aria-labelledby="sg-form-label">
      <p v-if="atLimit" class="notice" role="status">{{ t('suggestions.tooMany', { max: SUGGESTION_MAX_PENDING }) }}</p>
      <form v-if="!atLimit || text.length > 0" class="form" novalidate @submit.prevent="submit">
        <div class="field">
          <label id="sg-form-label" for="sg-text">{{ t('suggestions.label') }}</label>
          <textarea
            id="sg-text"
            class="input sg-text"
            :value="text"
            rows="5"
            :placeholder="t('suggestions.placeholder')"
            :aria-invalid="showProblem ? 'true' : 'false'"
            aria-describedby="sg-counter sg-problem"
            @input="onInput"
            @blur="touched = text.length > 0"
          />
          <div class="under">
            <p id="sg-problem" class="field-error" :class="{ hidden: !showProblem }" aria-live="polite">
              <template v-if="showProblem">
                {{ problem === 'tooLong' ? t('suggestions.tooLong', { max: SUGGESTION_MAX }) : t('suggestions.tooShort', { min: SUGGESTION_MIN }) }}
              </template>
            </p>
            <p id="sg-counter" class="counter" :class="{ over: length > SUGGESTION_MAX }">
              {{ t('suggestions.counter', { n: length, max: SUGGESTION_MAX }) }}
            </p>
          </div>
        </div>
        <ErrorAlert :error="sendError" />
        <div class="actions">
          <p v-if="pending > 0" class="muted small">
            {{ t('suggestions.pendingCount', { n: pending, max: SUGGESTION_MAX_PENDING }) }}
          </p>
          <button type="submit" class="btn" :disabled="sending || atLimit">
            {{ sending ? t('suggestions.sending') : t('suggestions.submit') }}
          </button>
        </div>
      </form>
      <p v-if="sent" class="sent" role="status">✓ {{ t('suggestions.sent') }}</p>
    </section>

    <section aria-labelledby="sg-mine">
      <h2 id="sg-mine">{{ t('suggestions.mine') }}</h2>
      <div v-if="loading && !list.length" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
      <ErrorAlert v-else-if="loadError" :error="loadError" retry @retry="load" />
      <p v-else-if="!list.length" class="card muted">{{ t('suggestions.empty') }}</p>
      <ul v-if="list.length" class="mine">
        <li v-for="s in list" :key="s.id" class="card item" :data-status="s.status">
          <div class="item-head">
            <SuggestionChip :status="s.status" soon />
            <span class="muted small">{{ t('suggestions.sentOn', { date: formatDate(s.created_at, locale) }) }}</span>
          </div>
          <p class="item-text">{{ s.text }}</p>
          <div v-if="s.reason" class="reply" :class="`reply-${s.status}`">
            <p class="reply-title">{{ t('suggestions.reply') }}</p>
            <p class="reply-text">{{ s.reason }}</p>
          </div>
          <p v-if="s.reviewed_at" class="muted small">
            {{ t('suggestions.reviewedOn', { date: formatDate(s.reviewed_at, locale) }) }}
          </p>
          <p
            v-if="s.status === 'applied' && (s.applied_at || s.applied_version)"
            class="applied-info small"
            data-testid="applied-info"
          >
            <span aria-hidden="true">🎉</span>
            <template v-if="s.applied_at">{{ t('suggestions.appliedOn', { date: formatDateTime(s.applied_at, locale) }) }}</template>
            <template v-if="s.applied_at && s.applied_version"> · </template>
            <template v-if="s.applied_version">{{ t('suggestions.inVersion', { version: s.applied_version }) }}</template>
          </p>
        </li>
      </ul>
    </section>
  </div>
</template>

<style scoped>
.suggestions {
  max-width: 720px;
  margin: 0 auto;
  display: grid;
  gap: 1rem;
}
.head h1 {
  margin: 0 0 0.25rem;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.small {
  font-size: 0.88rem;
}
.sg-text {
  resize: vertical;
  min-height: 8rem;
  line-height: 1.4;
}
.under {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 0.75rem;
}
.under p {
  margin: 0;
}
.field-error.hidden {
  visibility: hidden;
}
.counter {
  flex: none;
  font-family: var(--font-num);
  font-weight: 800;
  font-size: 0.9rem;
  color: var(--c-muted);
}
.counter.over {
  color: var(--c-danger);
}
.actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 0.75rem;
}
.actions .muted {
  margin-right: auto;
}
.sent {
  margin: 0.75rem 0 0;
  padding: 0.75rem 1rem;
  border-radius: 14px;
  background: var(--c-green-soft);
  color: var(--c-success);
  font-weight: 800;
}
.notice {
  margin: 0;
}
h2 {
  margin: 0.5rem 0 0.75rem;
}
.mine {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.75rem;
}
.item {
  display: grid;
  gap: 0.5rem;
  padding: 1rem;
}
.item-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}
.item-text {
  margin: 0;
  white-space: pre-line;
  overflow-wrap: anywhere;
}
.reply {
  border-radius: 12px;
  padding: 0.6rem 0.8rem;
  background: var(--c-surface-2);
  border-left: 4px solid var(--c-muted);
}
.reply-accepted {
  background: var(--c-green-soft);
  border-left-color: var(--c-green);
}
.reply-applied {
  background: var(--c-teal-soft);
  border-left-color: var(--c-teal-ink);
}
.applied-info {
  margin: 0;
  font-weight: 800;
  color: var(--c-teal-ink);
  background: var(--c-teal-soft);
  border-radius: 10px;
  padding: 0.35rem 0.7rem;
  justify-self: start;
  overflow-wrap: anywhere;
}
.reply-rejected {
  background: var(--c-red-soft);
  border-left-color: var(--c-red);
}
.reply-title {
  margin: 0;
  font-weight: 900;
  font-size: 0.85rem;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}
.reply-text {
  margin: 0.15rem 0 0;
  white-space: pre-line;
  overflow-wrap: anywhere;
}
</style>
