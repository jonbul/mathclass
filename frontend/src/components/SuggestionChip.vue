<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { suggestionStatus } from '@/utils/suggestions'

const props = defineProps<{ status: string }>()
const { t } = useI18n()
const st = computed(() => suggestionStatus({ status: props.status }))
</script>

<template>
  <span class="chip" :class="`chip-${st}`">
    <span class="chip-icon" aria-hidden="true">{{ st === 'accepted' ? '✓' : st === 'rejected' ? '✗' : '…' }}</span>
    {{ t(`suggestions.status.${st}`) }}
  </span>
</template>

<style scoped>
.chip {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding: 0.15rem 0.65rem;
  border-radius: 999px;
  font-size: 0.85rem;
  font-weight: 800;
  white-space: nowrap;
}
.chip-icon {
  font-weight: 900;
}
.chip-pending {
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
}
.chip-accepted {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.chip-rejected {
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
</style>
