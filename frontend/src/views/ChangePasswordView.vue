<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import PasswordField from '@/components/PasswordField.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import { redirectOf } from '@/utils/redirect'

const { t } = useI18n()
const auth = useAuthStore()
const route = useRoute()
const router = useRouter()
const forced = computed(() => auth.mustChangePassword)

const current = ref('')
const next = ref('')
const confirm = ref('')
const touched = ref(false)
const busy = ref(false)
const done = ref(false)
const error = ref<unknown>(null)
// The API answers a wrong current password with invalid_credentials; the login wording would be misleading here.
const errorOverrides = { invalid_credentials: 'auth.currentPasswordWrong' }

const errs = computed(() => ({
  next: !touched.value
    ? ''
    : next.value.length < 8
      ? t('auth.passwordTooShort')
      : next.value === current.value
        ? t('auth.sameAsCurrent')
        : '',
  confirm: touched.value && confirm.value !== next.value ? t('auth.passwordsMismatch') : '',
}))

async function submit() {
  touched.value = true
  if (!current.value || errs.value.next || errs.value.confirm || busy.value) return
  busy.value = true
  error.value = null
  try {
    await auth.changePassword(current.value, next.value)
    done.value = true
    setTimeout(() => router.replace(redirectOf(route.query) ?? { name: 'learn' }), 900)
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
      <h1>{{ t('auth.changeTitle') }}</h1>
      <p v-if="forced" class="notice">{{ t('auth.changeForced') }}</p>
      <p v-if="done" class="success" role="status">✓ {{ t('auth.changed') }}</p>
      <form v-else class="form" novalidate @submit.prevent="submit">
        <ErrorAlert :error="error" :overrides="errorOverrides" />
        <PasswordField
          v-model="current"
          :label="t('auth.currentPassword')"
          autocomplete="current-password"
          :hint="forced ? t('auth.changeTempHint') : undefined"
          required
        />
        <PasswordField
          v-model="next"
          :label="t('auth.newPassword')"
          autocomplete="new-password"
          :hint="t('auth.passwordHint')"
          :error="errs.next"
          :minlength="8"
          required
        />
        <PasswordField
          v-model="confirm"
          :label="t('auth.confirmNewPassword')"
          autocomplete="new-password"
          :error="errs.confirm"
          required
        />
        <button class="btn btn-lg btn-block" type="submit" :disabled="busy">
          {{ busy ? t('common.loading') : t('auth.changeSubmit') }}
        </button>
      </form>
    </div>
  </div>
</template>

<style scoped>
.notice {
  margin: 0.5rem 0 1rem;
}
.success {
  padding: 1rem;
  border-radius: 14px;
  background: var(--c-green-soft);
  color: var(--c-success);
  font-weight: 800;
  font-size: 1.15rem;
  text-align: center;
  animation: pop 0.4s ease both;
}
</style>
