<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { errorKey, type ErrorOverrides } from '@/utils/errors'

const props = defineProps<{ error: unknown; retry?: boolean; overrides?: ErrorOverrides }>()
defineEmits<{ retry: [] }>()
const { t } = useI18n()
const message = computed(() => (props.error ? t(errorKey(props.error, props.overrides)) : ''))
</script>

<template>
  <div v-if="error" class="alert" role="alert">
    <span class="icon" aria-hidden="true">!</span>
    <span class="msg">{{ message }}</span>
    <button v-if="retry" type="button" class="btn btn-ghost retry" @click="$emit('retry')">
      {{ t('common.retry') }}
    </button>
  </div>
</template>

<style scoped>
.alert {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.6rem;
  padding: 0.75rem 1rem;
  border-radius: 14px;
  background: var(--c-red-soft);
  border: 2px solid var(--c-red-line);
  color: var(--c-red-ink);
  font-weight: 700;
  animation: bounce-in 0.25s ease both;
}
.icon {
  flex: none;
  width: 26px;
  height: 26px;
  border-radius: 50%;
  background: var(--c-red);
  color: #fff;
  display: grid;
  place-items: center;
  font-weight: 900;
}
.msg {
  flex: 1;
  min-width: 10rem;
}
.retry {
  min-height: 40px;
  padding: 0.3rem 0.9rem;
  font-size: 0.95rem;
}
</style>
