<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api, ApiError } from '@/api/client'
import type { ClassPreview, JoinedClass } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { formatDate } from '@/utils/format'
import { classroomErrorText, isValidCode, normalizeCode, sharedTextKeys } from '@/utils/classroom'
import ConfirmDialog from './ConfirmDialog.vue'
import ErrorAlert from './ErrorAlert.vue'

/**
 * Profile → Classes (cycle 33, pupil side): join a class with its code — always behind a confirm
 * dialog listing exactly what the teacher will see —, see the classes joined (name + teacher
 * username) and leave one. Only fixed texts, usernames and the class name: no free text.
 */
const { t } = useI18n()
const { locale } = useL10n()

const classes = ref<JoinedClass[]>([])
const loaded = ref(false)
const loadError = ref<unknown>(null)
const code = ref('')
const touched = ref(false)
const busy = ref(false)
const joinError = ref<unknown>(null)
const preview = ref<{ code: string; data: ClassPreview } | null>(null)
const toLeave = ref<JoinedClass | null>(null)
const flash = ref('')
const joinBtn = ref<HTMLButtonElement | null>(null)

const codeOk = computed(() => isValidCode(code.value))
const showInvalid = computed(() => touched.value && code.value.trim() !== '' && !codeOk.value)
const limitText = computed(() => {
  const x = classroomErrorText(joinError.value)
  return x ? t(x.key, x.params) : ''
})
const seeKeys = computed(() => sharedTextKeys(preview.value?.data.shared))

async function load() {
  loadError.value = null
  try {
    classes.value = await api.myClasses()
  } catch (e) {
    loadError.value = e
  } finally {
    loaded.value = true
  }
}
onMounted(load)

/** Step 1: check the code (nothing is written) and show what joining means. */
async function check() {
  touched.value = true
  joinError.value = null
  flash.value = ''
  if (!codeOk.value || busy.value) return
  busy.value = true
  const c = normalizeCode(code.value)
  try {
    preview.value = { code: c, data: await api.previewClass(c) }
  } catch (e) {
    joinError.value = e
  } finally {
    busy.value = false
  }
}

/** Step 2: the pupil confirmed the privacy text. */
async function confirmJoin() {
  const p = preview.value
  if (!p || busy.value) return
  busy.value = true
  try {
    const joined = await api.joinClass(p.code)
    preview.value = null
    code.value = ''
    touched.value = false
    flash.value = t('classes.joined', { name: joined.name })
    await load()
  } catch (e) {
    preview.value = null
    joinError.value = e
  } finally {
    busy.value = false
  }
}

/** Cancel / Escape on the join confirm: back to the Join button (it was disabled while checking, so the dialog cannot restore focus to it). */
async function cancelJoin() {
  preview.value = null
  await nextTick()
  await nextTick()
  joinBtn.value?.focus()
}

async function confirmLeave() {
  const c = toLeave.value
  if (!c || busy.value) return
  busy.value = true
  joinError.value = null
  try {
    await api.leaveClass(c.id)
    classes.value = classes.value.filter((x) => x.id !== c.id)
    flash.value = t('classes.left', { name: c.name })
  } catch (e) {
    // already gone (removed by the teacher, archived): just refresh the list
    if (e instanceof ApiError && e.code === 'not_found') await load()
    else joinError.value = e
  } finally {
    toLeave.value = null
    busy.value = false
  }
}
</script>

<template>
  <section id="classes" class="card classes-card" aria-labelledby="pc-title" data-testid="classes-card">
    <h2 id="pc-title">{{ t('classes.pupilTitle') }}</h2>
    <p class="muted">{{ t('classes.pupilText') }}</p>

    <form class="join-form" novalidate @submit.prevent="check">
      <div class="field">
        <label for="pc-code">{{ t('classes.codeLabel') }}</label>
        <div class="join-row">
          <input
            id="pc-code"
            v-model="code"
            class="input code-input"
            type="text"
            name="class-code"
            autocomplete="off"
            autocapitalize="characters"
            spellcheck="false"
            maxlength="12"
            enterkeyhint="go"
            :aria-invalid="showInvalid ? 'true' : 'false'"
            aria-describedby="pc-hint pc-error"
            data-testid="class-code"
            @blur="touched = code.trim() !== ''"
          />
          <button ref="joinBtn" type="submit" class="btn" :disabled="busy" data-testid="class-join">
            {{ busy && !toLeave ? t('classes.joining') : t('classes.join') }}
          </button>
        </div>
        <p id="pc-hint" class="hint">{{ t('classes.codeFieldHint') }}</p>
        <p id="pc-error" class="field-error" role="alert">
          <template v-if="showInvalid">{{ t('classes.codeInvalid') }}</template>
        </p>
      </div>
    </form>
    <p class="sr-only" role="status" aria-live="polite">{{ flash }}</p>
    <p v-if="flash" class="flash" aria-hidden="true">✓ {{ flash }}</p>
    <div v-if="limitText" class="alert-limit" role="alert" data-testid="class-limit">{{ limitText }}</div>
    <ErrorAlert v-else :error="joinError" />

    <h3 class="sub">{{ t('classes.yourClasses') }}</h3>
    <ErrorAlert v-if="loadError" :error="loadError" retry @retry="load" />
    <p v-else-if="loaded && !classes.length" class="muted" data-testid="no-classes">{{ t('classes.noClasses') }}</p>
    <ul v-if="classes.length" class="joined" data-testid="joined-classes">
      <li v-for="c in classes" :key="c.id" class="joined-row">
        <span class="joined-text">
          <strong class="cname">{{ c.name }}</strong>
          <span class="muted small">{{ t('classes.teacherBy', { name: c.teacher }) }} · {{ formatDate(c.joined_at, locale) }}</span>
        </span>
        <button
          type="button"
          class="btn btn-ghost btn-sm"
          :disabled="busy"
          :aria-label="t('classes.leaveFor', { name: c.name })"
          data-action="leave-class"
          @click="toLeave = c"
        >
          {{ t('classes.leave') }}
        </button>
      </li>
    </ul>

    <ConfirmDialog
      :open="preview !== null"
      :title="preview ? t('classes.joinTitleNamed', { name: preview.data.class.name }) : ''"
      :message="preview ? t('classes.joinTeacher', { name: preview.data.class.teacher }) : ''"
      :confirm-label="t('classes.joinConfirm')"
      :busy="busy"
      @confirm="confirmJoin"
      @cancel="cancelJoin"
    >
      <div class="sees" data-testid="join-privacy">
        <p class="sees-title">{{ t('classes.joinSees') }}</p>
        <ul>
          <li v-for="k in seeKeys" :key="k">{{ t(k) }}</li>
        </ul>
        <p class="sees-not">🔒 {{ t('classes.joinNotSees') }}</p>
      </div>
    </ConfirmDialog>

    <ConfirmDialog
      :open="toLeave !== null"
      :title="toLeave ? t('classes.leaveTitle', { name: toLeave.name }) : ''"
      :message="t('classes.leaveConfirm')"
      :confirm-label="t('classes.leave')"
      :busy="busy"
      danger
      @confirm="confirmLeave"
      @cancel="toLeave = null"
    />
  </section>
</template>

<style scoped>
.classes-card {
  display: grid;
  gap: 0.6rem;
  min-width: 0;
}
.classes-card h2,
.sub {
  margin: 0;
}
.sub {
  font-size: 1.05rem;
  margin-top: 0.4rem;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.small {
  font-size: 0.88rem;
  font-weight: 700;
}
.join-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}
.code-input {
  flex: 1 1 10rem;
  min-width: 0;
  width: auto;
  text-transform: uppercase;
  letter-spacing: 0.12em;
  font-family: var(--font-num);
  font-weight: 800;
}
.join-row .btn {
  flex: none;
}
.field-error:empty {
  display: none;
}
.flash {
  margin: 0;
  color: var(--c-success);
  font-weight: 800;
}
.alert-limit {
  padding: 0.75rem 1rem;
  border-radius: 14px;
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
  border: 2px solid var(--c-yellow-line);
  font-weight: 700;
}
.joined {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.5rem;
}
.joined-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding: 0.6rem 0.8rem;
  border-radius: 14px;
  background: var(--c-primary-soft);
}
.joined-text {
  display: grid;
  min-width: 0;
  flex: 1 1 10rem;
}
.joined-row .muted {
  /* --c-muted is 4.33:1 on the tinted row; ink-soft passes AA in both themes */
  color: var(--c-ink-soft);
}
.cname {
  overflow-wrap: anywhere;
}
.btn-sm {
  min-height: 44px;
  padding: 0.35rem 0.9rem;
  font-size: 0.95rem;
}
.sees {
  margin-top: 0.75rem;
  padding: 0.75rem 0.9rem;
  border-radius: 14px;
  background: var(--c-primary-soft);
  color: var(--c-ink);
}
.sees-title {
  margin: 0;
  font-weight: 900;
}
.sees ul {
  margin: 0.35rem 0;
  padding-left: 1.2rem;
}
.sees li {
  font-weight: 700;
}
.sees-not {
  margin: 0;
  font-weight: 700;
  color: var(--c-ink-soft);
}
</style>
