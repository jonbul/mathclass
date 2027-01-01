<script setup lang="ts">
import { computed, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import type { AgeAnswer } from '@/api/types'

/** "14 or older?" and, if not, a parent's permission (cycle 57). On sign-up and on /age. */
const group = defineModel<AgeAnswer['group'] | null>('group', { required: true })
const parentOk = defineModel<boolean>('parentOk', { required: true })
const props = defineProps<{ touched: boolean }>()

const { t } = useI18n()
const uid = useId()
const OPTIONS = [
  { value: '14plus', text: 'gdpr.plus14' },
  { value: 'under14', text: 'gdpr.under14' },
] as const
const error = computed(() => {
  if (!props.touched) return ''
  if (!group.value) return t('gdpr.choose')
  return group.value === 'under14' && !parentOk.value ? t('gdpr.parentNeeded') : ''
})
</script>

<template>
  <fieldset class="age" :aria-describedby="error ? `${uid}-err` : undefined">
    <legend>{{ t('gdpr.legend') }}</legend>
    <label v-for="o in OPTIONS" :key="o.value" class="opt" :class="{ on: group === o.value }">
      <input v-model="group" type="radio" :name="`${uid}-age`" :value="o.value" :data-testid="`age-${o.value}`" />
      <span>{{ t(o.text) }}</span>
    </label>
    <label v-if="group === 'under14'" class="opt parent" :class="{ on: parentOk }">
      <input v-model="parentOk" type="checkbox" data-testid="age-parent" />
      <span>{{ t('gdpr.parentOk') }}</span>
    </label>
    <p v-if="error" :id="`${uid}-err`" class="field-error" role="alert">{{ error }}</p>
  </fieldset>
</template>

<style scoped>
.age {
  border: 0;
  margin: 0;
  padding: 0;
  min-width: 0;
  display: grid;
  gap: 0.5rem;
}
legend {
  padding: 0;
  margin-bottom: 0.4rem;
  font-weight: 800;
}
.opt {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  min-height: 48px;
  padding: 0.5rem 0.8rem;
  border: 2px solid var(--c-line-strong);
  border-radius: 14px;
  font-weight: 700;
  cursor: pointer;
}
.opt.on {
  border-color: var(--c-primary);
}
.opt input {
  flex: none;
  width: 1.25rem;
  height: 1.25rem;
  accent-color: var(--c-primary);
}
.field-error {
  margin: 0;
}
</style>
