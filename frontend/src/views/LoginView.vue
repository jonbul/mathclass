<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import PasswordField from '@/components/PasswordField.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import { ApiError } from '@/api/client'
import { keepRedirect, redirectOf } from '@/utils/redirect'

const { t } = useI18n()
const auth = useAuthStore()
const curriculum = useCurriculumStore()
const route = useRoute()
const router = useRouter()

const login = ref('')
const password = ref('')
const busy = ref(false)
const error = ref<unknown>(route.query.expired ? new ApiError('unauthorized', 401) : null)

async function submit() {
  if (busy.value) return
  busy.value = true
  error.value = null
  try {
    await auth.login(login.value.trim(), password.value)
    curriculum.invalidate()
    if (auth.mustChangePassword) router.replace({ name: 'change-password', query: keepRedirect(route.query) })
    else router.replace(redirectOf(route.query) ?? '/learn')
  } catch (e) {
    error.value = e
    password.value = ''
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="auth-page">
    <div class="card">
      <h1>{{ t('auth.loginTitle') }}</h1>
      <p v-if="route.query.account === 'live'" class="why" role="note" data-testid="live-need-account">🎯 {{ t('live.needAccount') }}</p>
      <p v-else class="subtitle">{{ t('auth.loginSubtitle') }}</p>
      <form class="form" novalidate @submit.prevent="submit">
        <ErrorAlert id="login-error" :error="error" />
        <div class="field">
          <label for="login">{{ t('auth.loginField') }}</label>
          <input
            id="login"
            v-model="login"
            class="input"
            type="text"
            autocomplete="username"
            :aria-invalid="error ? 'true' : undefined"
            :aria-describedby="error ? 'login-error' : undefined"
            autocapitalize="off"
            spellcheck="false"
            required
          />
        </div>
        <PasswordField
          v-model="password"
          :label="t('auth.password')"
          autocomplete="current-password"
          required
          :described-by="error ? 'login-error' : undefined"
        />
        <button class="btn btn-lg btn-block" type="submit" :disabled="busy || !login.trim() || !password">
          {{ busy ? t('common.loading') : t('auth.loginSubmit') }}
        </button>
      </form>
      <p class="switch">
        {{ t('auth.noAccount') }} <RouterLink :to="{ path: '/register', query: keepRedirect(route.query) }">{{ t('auth.createOne') }}</RouterLink>
      </p>
    </div>
  </div>
</template>

<style scoped>
.why {
  margin: 0 0 1.25rem;
  padding: 0.75rem 1rem;
  border-radius: 14px;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  font-weight: 700;
}
</style>
