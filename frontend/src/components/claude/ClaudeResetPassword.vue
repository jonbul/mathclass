<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { api, ApiError } from '@/api/client'
import type { PasswordReset } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { formatDateTime } from '@/utils/format'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'

/**
 * /claude → Users (cycle 47, admin only): a temporary password for a user who forgot theirs. The
 * confirmation names the user; the password is shown once and forgotten when the tab is left.
 */
const props = defineProps<{ active: boolean }>()
const { t } = useI18n()
const { locale } = useL10n()

const login = ref('')
const busy = ref(false)
const error = ref<unknown>(null)
const notFound = ref(false)
/** The username to confirm. */
const found = ref<string | null>(null)
const result = ref<PasswordReset | null>(null)
const copied = ref(false)
const resultEl = ref<HTMLElement | null>(null)

function forget() {
  result.value = null
  copied.value = false
}
watch(
  () => props.active,
  (a) => {
    if (!a) forget()
  },
)

/** Run one call; an unknown user is told next to the box. */
async function attempt(call: () => Promise<void>) {
  if (busy.value) return
  busy.value = true
  error.value = null
  notFound.value = false
  try {
    await call()
  } catch (e) {
    if (e instanceof ApiError && e.code === 'not_found') notFound.value = true
    else error.value = e
  } finally {
    busy.value = false
  }
}

function ask() {
  const l = login.value.trim()
  if (!l) return
  forget()
  return attempt(async () => {
    found.value = await api.findUser(l)
  })
}

async function reset() {
  const name = found.value
  if (!name) return
  await attempt(async () => {
    const r = await api.resetPassword(name)
    login.value = ''
    if (props.active) result.value = r
  })
  found.value = null
  // the dialog gives focus back to its opener first
  await nextTick()
  await nextTick()
  resultEl.value?.focus()
}

const canCopy = typeof navigator !== 'undefined' && !!navigator.clipboard?.writeText
async function copy() {
  if (!result.value) return
  try {
    await navigator.clipboard.writeText(result.value.temporary_password)
    copied.value = true
  } catch {
    /* clipboard refused: the password is on screen anyway */
  }
}
</script>

<template>
  <section class="reset" aria-labelledby="rp-h" data-testid="claude-reset-password">
    <h2 id="rp-h">{{ t('resetPassword.title') }}</h2>
    <p class="muted">{{ t('resetPassword.intro') }}</p>

    <form class="card" novalidate @submit.prevent="ask">
      <div class="field">
        <label for="rp-login">{{ t('auth.loginField') }}</label>
        <div class="row">
          <input
            id="rp-login"
            v-model="login"
            class="input"
            type="text"
            autocomplete="off"
            autocapitalize="none"
            spellcheck="false"
            maxlength="254"
            :aria-invalid="notFound ? 'true' : 'false'"
            aria-describedby="rp-error"
            data-testid="reset-login"
          />
          <button type="submit" class="btn" :disabled="busy" data-testid="reset-submit">{{ t('resetPassword.submit') }}</button>
        </div>
        <p id="rp-error" class="field-error" role="alert">
          <template v-if="notFound">{{ t('resetPassword.notFound') }}</template>
        </p>
      </div>
    </form>
    <ErrorAlert :error="error" />

    <div v-if="result" ref="resultEl" class="card result" role="group" aria-labelledby="rp-done" tabindex="-1" data-testid="reset-result">
      <h3 id="rp-done">{{ t('resetPassword.doneTitle', { name: result.username }) }}</h3>
      <code class="password" data-testid="temporary-password">{{ result.temporary_password }}</code>
      <p>
        <strong>{{ t('resetPassword.once') }}</strong> {{ t('resetPassword.valid', { date: formatDateTime(result.expires_at, locale) }) }}
      </p>
      <div class="row">
        <button v-if="canCopy" type="button" class="btn" data-testid="reset-copy" @click="copy">{{ t('resetPassword.copy') }}</button>
        <button type="button" class="btn btn-ghost" data-testid="reset-close" @click="forget">{{ t('resetPassword.close') }}</button>
      </div>
      <p class="copied" role="status">
        <template v-if="copied">✓ {{ t('resetPassword.copied') }}</template>
      </p>
    </div>

    <ConfirmDialog
      :open="found !== null"
      :title="found ? t('resetPassword.confirmTitle', { name: found }) : ''"
      :message="t('resetPassword.confirmText')"
      :confirm-label="t('resetPassword.confirm')"
      :busy="busy"
      danger
      @confirm="reset"
      @cancel="found = null"
    />
  </section>
</template>

<style scoped>
.reset {
  display: grid;
  gap: 0.75rem;
  min-width: 0;
  margin-bottom: 2rem;
}
.reset h2,
.result h3,
.result p {
  margin: 0;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}
.row .input {
  flex: 1 1 12rem;
  width: auto;
  min-width: 0;
}
.field-error:empty,
.copied:empty {
  display: none;
}
.result {
  display: grid;
  gap: 0.75rem;
  overflow-wrap: anywhere;
}
.password {
  justify-self: start;
  max-width: 100%;
  padding: 0.6rem 0.9rem;
  border: 2px dashed var(--c-line-strong);
  border-radius: 14px;
  background: var(--c-surface-2);
  color: var(--c-ink);
  /* in one line at 320px */
  font-size: min(1.3rem, 5.6vw);
  font-weight: 800;
  white-space: nowrap;
  user-select: all;
}
.copied {
  color: var(--c-success);
  font-weight: 800;
}
</style>
