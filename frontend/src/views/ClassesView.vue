<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { ClassLimits, TeacherClass } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { formatDate } from '@/utils/format'
import { classroomErrorText, formatCode, isValidClassName, NAME_MAX } from '@/utils/classroom'
import ErrorAlert from '@/components/ErrorAlert.vue'

/**
 * "My classes" (cycle 33, teachers only — the route checks `is_teacher`): create a class and see
 * every class with its join code, pupils and open assignments; archived ones below until purged.
 */
const { t } = useI18n()
const { locale } = useL10n()

const classes = ref<TeacherClass[]>([])
const limits = ref<ClassLimits>({ teacher_classes: 10, class_pupils: 50, open_assignments: 20 })
const loading = ref(true)
const loadError = ref<unknown>(null)
const name = ref('')
const touched = ref(false)
const creating = ref(false)
const createError = ref<unknown>(null)
const flash = ref('')

const active = computed(() => classes.value.filter((c) => !c.archived_at))
const archived = computed(() => classes.value.filter((c) => !!c.archived_at))
const atLimit = computed(() => active.value.length >= limits.value.teacher_classes)
const nameOk = computed(() => isValidClassName(name.value))
const showInvalid = computed(() => touched.value && !nameOk.value)
const limitText = computed(() => {
  const x = classroomErrorText(createError.value)
  return x ? t(x.key, x.params) : ''
})

async function load() {
  loading.value = true
  loadError.value = null
  try {
    const r = await api.teacherClasses()
    classes.value = r.classes
    limits.value = r.limits
  } catch (e) {
    loadError.value = e
  } finally {
    loading.value = false
  }
}
onMounted(load)

async function create() {
  touched.value = true
  createError.value = null
  flash.value = ''
  if (!nameOk.value || creating.value) return
  creating.value = true
  try {
    const c = await api.createClass(name.value.trim())
    classes.value = [c, ...classes.value]
    flash.value = t('classes.created', { name: c.name })
    name.value = ''
    touched.value = false
  } catch (e) {
    createError.value = e
  } finally {
    creating.value = false
  }
}
</script>

<template>
  <div class="classes-page">
    <header class="head">
      <h1>{{ t('classes.title') }}</h1>
      <p class="muted">{{ t('classes.subtitle') }}</p>
    </header>

    <section class="card create" aria-labelledby="cl-create-title">
      <h2 id="cl-create-title">{{ t('classes.createTitle') }}</h2>
      <p v-if="atLimit" class="notice" data-testid="class-limit">{{ t('classes.limitReached', { max: limits.teacher_classes }) }}</p>
      <form v-else class="create-form" novalidate @submit.prevent="create">
        <div class="field">
          <label for="cl-name">{{ t('classes.nameLabel') }}</label>
          <div class="create-row">
            <input
              id="cl-name"
              v-model="name"
              class="input"
              type="text"
              name="class-name"
              autocomplete="off"
              :maxlength="NAME_MAX + 10"
              :aria-invalid="showInvalid ? 'true' : 'false'"
              aria-describedby="cl-hint cl-error"
              data-testid="class-name"
              @blur="touched = name.trim() !== ''"
            />
            <button type="submit" class="btn" :disabled="creating" data-testid="class-create">
              {{ creating ? t('classes.creating') : t('classes.create') }}
            </button>
          </div>
          <p id="cl-hint" class="hint">{{ t('classes.nameHint') }}</p>
          <p id="cl-error" class="field-error" role="alert">
            <template v-if="showInvalid">{{ t('classes.nameInvalid') }}</template>
          </p>
        </div>
      </form>
      <p class="sr-only" role="status" aria-live="polite">{{ flash }}</p>
      <p v-if="flash" class="flash" aria-hidden="true">✓ {{ flash }}</p>
      <p v-if="limitText" class="notice" role="alert">{{ limitText }}</p>
      <ErrorAlert v-else :error="createError" />
      <p class="muted small">🔒 {{ t('classes.privacyNote') }}</p>
    </section>

    <div v-if="loading && !classes.length" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <ErrorAlert v-else-if="loadError" :error="loadError" retry @retry="load" />
    <p v-else-if="!active.length" class="card muted empty" data-testid="classes-empty">{{ t('classes.empty') }}</p>

    <ul v-if="active.length" class="class-list" data-testid="teacher-classes">
      <li v-for="c in active" :key="c.id" class="card class-card" :data-class-id="c.id">
        <h2 class="cname">{{ c.name }}</h2>
        <dl class="facts">
          <div>
            <dt>{{ t('classes.code') }}</dt>
            <dd class="code" data-testid="class-code-value">{{ formatCode(c.join_code) }}</dd>
          </div>
          <div>
            <dt class="sr-only">{{ t('classes.tabPupils') }}</dt>
            <dd>{{ t('classes.pupilsCount', { n: c.pupils }, c.pupils) }}</dd>
          </div>
          <div>
            <dt class="sr-only">{{ t('classes.tabAssignments') }}</dt>
            <dd>{{ t('classes.openAssignments', { n: c.open_assignments }, c.open_assignments) }}</dd>
          </div>
        </dl>
        <RouterLink
          :to="{ name: 'class', params: { classId: c.id } }"
          class="btn btn-sm open-link"
          :aria-label="t('classes.openClassFor', { name: c.name })"
          data-action="open-class"
        >
          {{ t('classes.openClass') }} <span aria-hidden="true">›</span>
        </RouterLink>
      </li>
    </ul>

    <section v-if="archived.length" class="archived" aria-labelledby="cl-arch-title">
      <h2 id="cl-arch-title">{{ t('classes.archivedTitle') }}</h2>
      <ul class="arch-list">
        <li v-for="c in archived" :key="c.id" class="arch-row">
          <RouterLink :to="{ name: 'class', params: { classId: c.id } }" class="arch-name">{{ c.name }}</RouterLink>
          <span class="muted small">{{ t('classes.purgeOn', { date: formatDate(c.purge_at, locale) }) }}</span>
        </li>
      </ul>
    </section>
  </div>
</template>

<style scoped>
.classes-page {
  max-width: 900px;
  margin: 0 auto;
  display: grid;
  grid-template-columns: minmax(0, 1fr);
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
  font-size: 0.9rem;
  font-weight: 700;
}
.create {
  display: grid;
  gap: 0.6rem;
}
.create h2 {
  margin: 0;
}
.create-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}
.create-row .input {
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
.notice {
  margin: 0;
}
.empty {
  text-align: center;
}
.class-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr));
  gap: 1rem;
}
.class-card {
  display: grid;
  gap: 0.6rem;
  align-content: start;
  min-width: 0;
}
.cname {
  margin: 0;
  font-size: 1.25rem;
  overflow-wrap: anywhere;
}
.facts {
  margin: 0;
  display: grid;
  gap: 0.2rem;
  font-weight: 700;
}
.facts dt {
  font-size: 0.85rem;
  color: var(--c-muted);
}
.facts dd {
  margin: 0;
}
.code {
  font-family: var(--font-num);
  font-size: 1.3rem;
  font-weight: 900;
  letter-spacing: 0.08em;
  color: var(--c-primary-dark);
}
.btn-sm {
  min-height: 44px;
  padding: 0.35rem 1rem;
  font-size: 0.98rem;
}
.open-link {
  justify-self: start;
}
.archived h2 {
  font-size: 1.1rem;
  margin: 0.5rem 0;
}
.arch-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.4rem;
}
.arch-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem 0.75rem;
}
.arch-name {
  min-height: 44px;
  display: inline-flex;
  align-items: center;
  font-weight: 800;
  overflow-wrap: anywhere;
}
</style>
