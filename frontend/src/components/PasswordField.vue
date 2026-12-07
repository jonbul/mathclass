<script setup lang="ts">
import { ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'

defineProps<{
  label: string
  autocomplete: string
  hint?: string
  error?: string
  required?: boolean
  minlength?: number
  /** id of a form-level message about this field (e.g. "wrong password"), linked with aria-describedby. */
  describedBy?: string
}>()
const model = defineModel<string>({ required: true })
const { t } = useI18n()
const show = ref(false)
const id = useId()
</script>

<template>
  <div class="field">
    <label :for="id">{{ label }}</label>
    <div class="pw">
      <input
        :id="id"
        v-model="model"
        class="input"
        :type="show ? 'text' : 'password'"
        :autocomplete="autocomplete"
        :required="required"
        :minlength="minlength"
        :aria-invalid="error ? 'true' : undefined"
        :aria-describedby="[hint || error ? `${id}-desc` : '', describedBy ?? ''].filter(Boolean).join(' ') || undefined"
        autocapitalize="off"
        spellcheck="false"
      />
      <button
        type="button"
        class="toggle"
        :aria-pressed="show"
        :aria-label="show ? t('auth.hidePassword') : t('auth.showPassword')"
        @click="show = !show"
      >
        <svg v-if="!show" viewBox="0 0 24 24" width="22" height="22" aria-hidden="true">
          <path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12z" fill="none" stroke="currentColor" stroke-width="2" />
          <circle cx="12" cy="12" r="3" fill="currentColor" />
        </svg>
        <svg v-else viewBox="0 0 24 24" width="22" height="22" aria-hidden="true">
          <path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12z" fill="none" stroke="currentColor" stroke-width="2" />
          <path d="M4 4l16 16" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" />
        </svg>
      </button>
    </div>
    <span v-if="error || hint" :id="`${id}-desc`" :class="error ? 'field-error' : 'hint'">{{ error || hint }}</span>
  </div>
</template>

<style scoped>
.pw {
  position: relative;
}
.pw .input {
  padding-right: 3.4rem;
}
.toggle {
  position: absolute;
  right: 4px;
  top: 50%;
  transform: translateY(-50%);
  width: 44px;
  height: 44px;
  border: 0;
  background: transparent;
  color: var(--c-ink-soft);
  border-radius: 10px;
  cursor: pointer;
  display: grid;
  place-items: center;
}
.toggle:hover {
  color: var(--c-primary-dark);
}
</style>
