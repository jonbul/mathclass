<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import AgeQuestion from '@/components/AgeQuestion.vue'
import PasswordField from '@/components/PasswordField.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import { ApiError } from '@/api/client'
import type { AgeAnswer } from '@/api/types'
import type { ErrorOverrides } from '@/utils/errors'
import { keepRedirect, redirectOf } from '@/utils/redirect'

const { t } = useI18n()
const auth = useAuthStore()
const route = useRoute()
const router = useRouter()

const age = ref<AgeAnswer['group'] | null>(null)
const parentOk = ref(false)
const email = ref('')
const username = ref('')
const password = ref('')
const confirm = ref('')
const touched = ref(false)
const busy = ref(false)
const error = ref<unknown>(null)

const USERNAME_RE = /^[A-Za-z0-9_]{3,24}$/
const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/

const errs = computed(() => ({
  email: touched.value && !EMAIL_RE.test(email.value.trim()) ? t('auth.emailInvalid') : '',
  username: touched.value && !USERNAME_RE.test(username.value.trim()) ? t('auth.usernameInvalid') : '',
  password: touched.value && password.value.length < 8 ? t('auth.passwordTooShort') : '',
  confirm: touched.value && confirm.value !== password.value ? t('auth.passwordsMismatch') : '',
}))
const serverField = computed(() =>
  error.value instanceof ApiError ? error.value.code : null,
)

// 400 validation_error with message USERNAME_BLOCKED: a rude word in the new username.
const errorOverrides = computed<ErrorOverrides | undefined>(() =>
  error.value instanceof ApiError &&
  error.value.code === 'validation_error' &&
  error.value.serverMessage === 'USERNAME_BLOCKED'
    ? { validation_error: 'auth.usernameBlocked' }
    : undefined,
)

async function submit() {
  touched.value = true
  if (Object.values(errs.value).some(Boolean) || busy.value || !age.value) return
  if (age.value === 'under14' && !parentOk.value) return
  busy.value = true
  error.value = null
  try {
    await auth.register(email.value.trim().toLowerCase(), username.value.trim(), password.value, {
      group: age.value,
      parent_consent: age.value === 'under14',
    })
    router.replace(redirectOf(route.query) ?? { name: 'learn' })
  } catch (e) {
    error.value = e
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="auth-page">
    <div class="card">
      <h1>{{ t('auth.registerTitle') }}</h1>
      <p class="subtitle">{{ t('auth.registerSubtitle') }}</p>
      <form class="form" novalidate @submit.prevent="submit">
        <ErrorAlert :error="error" :overrides="errorOverrides" />
        <AgeQuestion v-model:group="age" v-model:parent-ok="parentOk" :touched="touched" />
        <div class="field">
          <label for="email">{{ t(age === 'under14' ? 'gdpr.parentEmail' : 'auth.email') }}</label>
          <input
            id="email"
            v-model="email"
            class="input"
            type="email"
            autocomplete="email"
            inputmode="email"
            autocapitalize="off"
            spellcheck="false"
            required
            :aria-invalid="errs.email || serverField === 'email_taken' ? 'true' : undefined"
            :aria-describedby="errs.email ? 'email-err' : undefined"
          />
          <span v-if="errs.email" id="email-err" class="field-error">{{ errs.email }}</span>
        </div>
        <div class="field">
          <label for="username">{{ t('auth.username') }}</label>
          <input
            id="username"
            v-model="username"
            class="input"
            type="text"
            autocomplete="username"
            autocapitalize="off"
            spellcheck="false"
            maxlength="24"
            required
            :aria-invalid="errs.username || serverField === 'username_taken' ? 'true' : undefined"
            aria-describedby="username-desc"
          />
          <span id="username-desc" :class="errs.username ? 'field-error' : 'hint'">
            {{ errs.username || t('auth.usernameHint') }}
          </span>
        </div>
        <PasswordField
          v-model="password"
          :label="t('auth.password')"
          autocomplete="new-password"
          :hint="t('auth.passwordHint')"
          :error="errs.password"
          :minlength="8"
          required
        />
        <PasswordField
          v-model="confirm"
          :label="t('auth.confirmPassword')"
          autocomplete="new-password"
          :error="errs.confirm"
          required
        />
        <button class="btn btn-lg btn-block btn-yellow" type="submit" :disabled="busy">
          {{ busy ? t('common.loading') : t('auth.registerSubmit') }}
        </button>
      </form>
      <p class="privacy-note" data-testid="register-privacy">
        {{ t('auth.privacyLead') }} <RouterLink to="/privacy">{{ t('auth.privacyLink') }}</RouterLink>
      </p>
      <p class="switch">
        {{ t('auth.haveAccount') }} <RouterLink :to="{ path: '/login', query: keepRedirect(route.query) }">{{ t('nav.login') }}</RouterLink>
      </p>
    </div>
  </div>
</template>
