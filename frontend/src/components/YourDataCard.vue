<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { api, ApiError } from '@/api/client'
import { useAuthStore } from '@/stores/auth'
import { isNativeApp } from '@/utils/native'
import { saveFile } from '@/utils/download'
import ErrorAlert from './ErrorAlert.vue'
import PasswordField from './PasswordField.vue'
import ConfirmDialog from './ConfirmDialog.vue'

/**
 * Profile → "Your data" (cycle 15, docs/API.md "Your data"): download a JSON copy, or delete the
 * account. Deleting takes three deliberate steps: open the form (what is deleted is listed), enter
 * the password and type the username, then a final confirmation dialog (Cancel has the focus).
 * Never rendered for the admin (the profile hides it; the API refuses with `admin_cannot_delete`).
 */
const { t } = useI18n()
const auth = useAuthStore()
const router = useRouter()
const inApp = isNativeApp()
const username = computed(() => auth.user?.username ?? '')

// ---- download ----
const exporting = ref(false)
const exported = ref(false)
const exportError = ref<unknown>(null)
async function download() {
  if (exporting.value) return
  exporting.value = true
  exported.value = false
  exportError.value = null
  try {
    const { filename, blob } = await api.exportMe()
    saveFile(blob, filename)
    exported.value = true
  } catch (e) {
    exportError.value = e
  } finally {
    exporting.value = false
  }
}

// ---- delete ----
const formOpen = ref(false)
const password = ref('')
const confirmName = ref('')
const errs = ref<{ password?: string; confirm?: string }>({})
const deleteError = ref<unknown>(null)
const finalOpen = ref(false)
const deleting = ref(false)
const formEl = ref<HTMLFormElement | null>(null)
const startBtn = ref<HTMLButtonElement | null>(null)

/** Same rule as the API: the username, compared case-insensitively, no trimming. */
const nameMatches = computed(() => !!username.value && confirmName.value.toLowerCase() === username.value.toLowerCase())

function focusFirstInvalid() {
  nextTick(() => formEl.value?.querySelector<HTMLInputElement>('input[aria-invalid="true"]')?.focus())
}

async function openForm() {
  formOpen.value = true
  await nextTick()
  formEl.value?.querySelector<HTMLInputElement>('input')?.focus()
}

function closeForm() {
  formOpen.value = false
  finalOpen.value = false
  password.value = ''
  confirmName.value = ''
  errs.value = {}
  deleteError.value = null
  nextTick(() => startBtn.value?.focus())
}

/** Step 2 → 3: check the fields, then ask for the final confirmation. */
function ask() {
  if (deleting.value) return
  deleteError.value = null
  const e: { password?: string; confirm?: string } = {}
  if (!password.value) e.password = t('account.errPassword')
  if (!nameMatches.value) e.confirm = t('account.errConfirm', { username: username.value })
  errs.value = e
  if (e.password || e.confirm) {
    focusFirstInvalid()
    return
  }
  finalOpen.value = true
}

async function doDelete() {
  if (deleting.value) return
  finalOpen.value = false
  deleting.value = true
  deleteError.value = null
  try {
    await api.deleteMe({ password: password.value, confirm: confirmName.value })
    password.value = ''
    auth.forgetDeletedAccount()
    await router.replace({ name: 'goodbye' })
  } catch (e) {
    if (e instanceof ApiError && e.code === 'invalid_credentials') {
      errs.value = { password: t('account.wrongPassword') }
      focusFirstInvalid()
    } else if (e instanceof ApiError && e.code === 'confirm_mismatch') {
      errs.value = { confirm: t('account.errConfirm', { username: username.value }) }
      focusFirstInvalid()
    } else {
      deleteError.value = e
    }
  } finally {
    deleting.value = false
  }
}
</script>

<template>
  <section id="your-data" class="card your-data" aria-labelledby="yd-title" data-testid="your-data">
    <h2 id="yd-title">{{ t('account.dataTitle') }}</h2>
    <p class="muted">{{ t('account.dataText') }}</p>

    <div class="row">
      <button
        v-if="!inApp"
        type="button"
        class="btn btn-ghost"
        :disabled="exporting"
        :aria-busy="exporting ? 'true' : undefined"
        data-testid="export-btn"
        @click="download"
      >
        ⬇ {{ exporting ? t('account.downloading') : t('account.download') }}
      </button>
      <RouterLink to="/privacy" class="privacy-link" data-testid="profile-privacy-link">{{ t('account.privacyLink') }}</RouterLink>
    </div>
    <p v-if="inApp" class="muted small">{{ t('account.downloadInApp') }}</p>
    <p class="saved" role="status">{{ exported ? t('account.downloaded') : '' }}</p>
    <ErrorAlert :error="exportError" />

    <div class="danger" role="group" aria-labelledby="yd-del-title" data-testid="delete-zone">
      <h3 id="yd-del-title">{{ t('account.deleteTitle') }}</h3>
      <p class="warn">{{ t('account.deleteIntro') }}</p>
      <p id="yd-del-list" class="list-title">{{ t('account.deleteListTitle') }}</p>
      <ul aria-labelledby="yd-del-list">
        <li>{{ t('account.deleteAccount') }}</li>
        <li>{{ t('account.deleteProgress') }}</li>
        <li>{{ t('account.deleteGames') }}</li>
        <li>{{ t('account.deleteFriends') }}</li>
        <li>{{ t('account.deleteSuggestions') }}</li>
      </ul>
      <p class="muted small">{{ t('account.deleteTip') }}</p>

      <button
        v-if="!formOpen"
        ref="startBtn"
        type="button"
        class="btn btn-ghost danger-start"
        aria-controls="yd-del-form"
        :aria-expanded="formOpen"
        data-testid="delete-start"
        @click="openForm"
      >
        {{ t('account.deleteStart') }}
      </button>

      <form
        v-else
        id="yd-del-form"
        ref="formEl"
        class="form del-form"
        novalidate
        data-testid="delete-form"
        @submit.prevent="ask"
      >
        <ErrorAlert :error="deleteError" />
        <PasswordField
          v-model="password"
          :label="t('account.password')"
          autocomplete="current-password"
          :error="errs.password"
          required
        />
        <div class="field">
          <label for="yd-confirm">{{ t('account.confirmLabel', { username }) }}</label>
          <input
            id="yd-confirm"
            v-model="confirmName"
            class="input"
            type="text"
            autocomplete="off"
            autocapitalize="off"
            spellcheck="false"
            maxlength="64"
            required
            data-testid="delete-confirm"
            :aria-invalid="errs.confirm ? 'true' : undefined"
            :aria-describedby="errs.confirm ? 'yd-confirm-err' : undefined"
          />
          <span v-if="errs.confirm" id="yd-confirm-err" class="field-error">{{ errs.confirm }}</span>
        </div>
        <div class="form-actions">
          <button type="button" class="btn btn-ghost" :disabled="deleting" @click="closeForm">{{ t('common.cancel') }}</button>
          <button type="submit" class="btn btn-red" :disabled="deleting" data-testid="delete-submit">
            {{ deleting ? t('account.deleting') : t('account.submit') }}
          </button>
        </div>
      </form>
    </div>

    <ConfirmDialog
      :open="finalOpen"
      :title="t('account.finalTitle')"
      :message="t('account.finalText', { username })"
      :confirm-label="t('account.finalConfirm')"
      danger
      @confirm="doDelete"
      @cancel="finalOpen = false"
    />
  </section>
</template>

<style scoped>
.your-data {
  display: grid;
  gap: 0.6rem;
}
.your-data h2,
.your-data h3 {
  margin: 0;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.small {
  font-size: 0.9rem;
  font-weight: 700;
}
.row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 1rem;
}
.privacy-link {
  min-height: 44px;
  display: inline-flex;
  align-items: center;
  font-weight: 800;
}
.saved {
  color: var(--c-success);
  font-weight: 800;
  margin: 0;
}
.saved:empty {
  display: none;
}
.danger {
  margin-top: 0.6rem;
  padding: 1rem;
  border-radius: 14px;
  border: 2px solid var(--c-red-line);
  background: var(--c-red-soft);
  color: var(--c-red-ink);
  display: grid;
  gap: 0.5rem;
  min-width: 0;
}
.danger .muted {
  color: inherit;
}
.warn,
.list-title {
  margin: 0;
  font-weight: 800;
}
.danger ul {
  margin: 0;
  padding-left: 1.3rem;
  display: grid;
  gap: 0.2rem;
}
.danger-start {
  justify-self: start;
  white-space: normal;
}
.del-form {
  background: var(--c-card);
  color: var(--c-ink);
  border-radius: 12px;
  padding: 1rem;
}
.field label {
  overflow-wrap: anywhere;
}
.form-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 0.75rem;
}
</style>
