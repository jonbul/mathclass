<script setup lang="ts">
import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { api, ApiError } from '@/api/client'
import type { AdminTeacher } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { useAuthStore } from '@/stores/auth'
import { formatDate } from '@/utils/format'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'

/**
 * /claude → Teachers (cycle 33, admin only): the teachers list, make a user a teacher by exact
 * username, and remove the role (their active classes are archived — behind a confirm).
 * Loaded the first time the tab is shown.
 */
const props = defineProps<{ active: boolean }>()
const { t } = useI18n()
const { locale } = useL10n()
const auth = useAuthStore()

const teachers = ref<AdminTeacher[] | null>(null)
const loadError = ref<unknown>(null)
const username = ref('')
const busy = ref(false)
const actionError = ref<unknown>(null)
const notFound = ref(false)
const flash = ref('')
const toRemove = ref<AdminTeacher | null>(null)

async function load() {
  try {
    teachers.value = await api.adminTeachers()
    loadError.value = null
  } catch (e) {
    loadError.value = e
  }
}
watch(
  () => props.active,
  (a) => {
    if (a && teachers.value === null) load()
  },
  { immediate: true },
)

const sameName = (a: string, b: string) => a.toLowerCase() === b.toLowerCase()

async function add() {
  const name = username.value.trim()
  actionError.value = null
  notFound.value = false
  flash.value = ''
  if (!name || busy.value) return
  busy.value = true
  try {
    const tch = await api.addTeacher(name)
    const rest = (teachers.value ?? []).filter((x) => !sameName(x.username, tch.username))
    teachers.value = [...rest, tch].sort((a, b) => a.username.toLowerCase().localeCompare(b.username.toLowerCase()))
    username.value = ''
    flash.value = t('classes.adminAdded', { name: tch.username })
    if (auth.user && sameName(auth.user.username, tch.username)) auth.refresh().catch(() => undefined)
  } catch (e) {
    if (e instanceof ApiError && e.code === 'not_found') notFound.value = true
    else actionError.value = e
  } finally {
    busy.value = false
  }
}

async function confirmRemove() {
  const tch = toRemove.value
  if (!tch || busy.value) return
  busy.value = true
  actionError.value = null
  try {
    await api.removeTeacher(tch.username)
    teachers.value = (teachers.value ?? []).filter((x) => !sameName(x.username, tch.username))
    flash.value = t('classes.adminRemoved', { name: tch.username })
    if (auth.user && sameName(auth.user.username, tch.username)) auth.refresh().catch(() => undefined)
  } catch (e) {
    actionError.value = e
  } finally {
    toRemove.value = null
    busy.value = false
  }
}
</script>

<template>
  <section class="block teachers" aria-labelledby="tc-h" data-testid="claude-teachers">
    <h2 id="tc-h">{{ t('classes.adminTitle') }}</h2>
    <p class="muted">{{ t('classes.adminIntro') }}</p>

    <form class="card add-form" novalidate @submit.prevent="add">
      <div class="field">
        <label for="tc-user">{{ t('classes.adminAddLabel') }}</label>
        <div class="add-row">
          <input
            id="tc-user"
            v-model="username"
            class="input"
            type="text"
            autocomplete="off"
            autocapitalize="none"
            spellcheck="false"
            maxlength="24"
            :aria-invalid="notFound ? 'true' : 'false'"
            aria-describedby="tc-error"
            data-testid="teacher-username"
          />
          <button type="submit" class="btn" :disabled="busy" data-testid="teacher-add">{{ t('classes.adminAdd') }}</button>
        </div>
        <p id="tc-error" class="field-error" role="alert">
          <template v-if="notFound">{{ t('classes.adminNotFound') }}</template>
        </p>
      </div>
    </form>
    <p class="sr-only" role="status" aria-live="polite">{{ flash }}</p>
    <p v-if="flash" class="flash" aria-hidden="true">✓ {{ flash }}</p>
    <ErrorAlert :error="actionError" />

    <h3 class="list-h">{{ t('classes.adminListTitle') }}</h3>
    <ErrorAlert v-if="loadError" :error="loadError" retry @retry="load" />
    <template v-else-if="teachers === null"><div v-if="active" class="loading"><span class="spinner" />{{ t('common.loading') }}</div></template>
    <p v-else-if="!teachers.length" class="card muted">{{ t('classes.adminNone') }}</p>
    <ul v-else class="tlist" data-testid="teachers-list">
      <li v-for="x in teachers" :key="x.username" class="card trow" :data-username="x.username">
        <span class="ttext">
          <strong class="tname">{{ x.username }}</strong>
          <span class="muted small">
            {{ t('classes.adminSince', { date: formatDate(x.teacher_since, locale) }) }} ·
            {{ t('classes.adminClasses', { n: x.classes }, x.classes) }}
          </span>
        </span>
        <button
          type="button"
          class="btn btn-ghost btn-sm"
          :disabled="busy"
          :aria-label="t('classes.adminRemoveFor', { name: x.username })"
          data-action="remove-teacher"
          @click="toRemove = x"
        >
          {{ t('classes.adminRemove') }}
        </button>
      </li>
    </ul>

    <ConfirmDialog
      :open="toRemove !== null"
      :title="toRemove ? t('classes.adminRemoveTitle', { name: toRemove.username }) : ''"
      :message="t('classes.adminRemoveConfirm')"
      :confirm-label="t('classes.adminRemove')"
      :busy="busy"
      danger
      @confirm="confirmRemove"
      @cancel="toRemove = null"
    />
  </section>
</template>

<style scoped>
.teachers {
  display: grid;
  gap: 0.75rem;
  min-width: 0;
}
.teachers h2,
.list-h {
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
.add-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}
.add-row .input {
  flex: 1 1 12rem;
  width: auto;
  min-width: 0;
}
.field-error:empty {
  display: none;
}
.flash {
  margin: 0;
  color: var(--c-success);
  font-weight: 800;
}
.tlist {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.5rem;
}
.trow {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding: 0.75rem 1rem;
}
.ttext {
  display: grid;
  min-width: 0;
  flex: 1 1 12rem;
}
.tname {
  overflow-wrap: anywhere;
}
.btn-sm {
  min-height: 44px;
  padding: 0.35rem 0.9rem;
  font-size: 0.95rem;
}
</style>
