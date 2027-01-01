<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { api } from '@/api/client'
import type { AgeAnswer } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import AgeQuestion from '@/components/AgeQuestion.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import { redirectOf } from '@/utils/redirect'

/**
 * Cycle 57: players from before the age question answer it once, and choose whether to be on the
 * leaderboards (they never were asked). The router sends them here; their own data stays reachable.
 */
const { t } = useI18n()
const auth = useAuthStore()
const route = useRoute()
const router = useRouter()

const group = ref<AgeAnswer['group'] | null>(null)
const parentOk = ref(false)
const board = ref(false)
const touched = ref(false)
const busy = ref(false)
const error = ref<unknown>(null)

async function submit() {
  touched.value = true
  if (busy.value || !group.value || (group.value === 'under14' && !parentOk.value)) return
  busy.value = true
  error.value = null
  try {
    auth.setUser(
      await api.updateMe({
        age: { group: group.value, parent_consent: group.value === 'under14' },
        show_on_leaderboard: board.value,
      }),
    )
    await router.replace(redirectOf(route.query) ?? { name: 'learn' })
  } catch (e) {
    error.value = e
  } finally {
    busy.value = false
  }
}

async function logout() {
  await auth.logout()
  await router.replace({ name: 'login' })
}
</script>

<template>
  <div class="auth-page">
    <div class="card">
      <h1>{{ t('gdpr.title') }}</h1>
      <p class="subtitle">{{ t('gdpr.text') }}</p>
      <form class="form" novalidate @submit.prevent="submit">
        <ErrorAlert :error="error" />
        <AgeQuestion v-model:group="group" v-model:parent-ok="parentOk" :touched="touched" />
        <label class="board">
          <input v-model="board" type="checkbox" data-testid="age-board" aria-describedby="age-board-hint" />
          <span>
            {{ t('gdpr.board') }}
            <span id="age-board-hint" class="hint">{{ t('gdpr.boardHint') }}</span>
          </span>
        </label>
        <button class="btn btn-lg btn-block" type="submit" :disabled="busy" data-testid="age-save">
          {{ busy ? t('common.loading') : t('gdpr.save') }}
        </button>
      </form>
      <p class="later">{{ t('gdpr.fairWarning') }}</p>
      <p class="links">
        <button type="button" class="btn btn-ghost" @click="logout">{{ t('nav.logout') }}</button>
        <RouterLink to="/profile#your-data" class="btn btn-ghost">{{ t('privacy.toProfile') }}</RouterLink>
        <RouterLink to="/privacy">{{ t('auth.privacyLink') }}</RouterLink>
      </p>
    </div>
  </div>
</template>

<style scoped>
.board {
  display: flex;
  gap: 0.6rem;
  font-weight: 700;
  cursor: pointer;
}
.board input {
  flex: none;
  width: 1.25rem;
  height: 1.25rem;
  margin-top: 0.15rem;
  accent-color: var(--c-primary);
}
.hint {
  display: block;
  font-weight: 400;
}
.later {
  margin: 1.2rem 0 0.6rem;
}
.links {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.6rem;
  margin: 0;
}
</style>
