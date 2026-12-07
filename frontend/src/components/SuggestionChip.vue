<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { suggestionStatus } from '@/utils/suggestions'

/** `soon`: the author's view says "Accepted — coming soon" (the admin view just "Accepted"). */
const props = defineProps<{ status: string; soon?: boolean }>()
const { t } = useI18n()
const st = computed(() => suggestionStatus({ status: props.status }))
const icon = computed(() => ({ accepted: '✓', applied: '✓', rejected: '✗', pending: '…' })[st.value])
const label = computed(() =>
  st.value === 'accepted' && props.soon ? t('suggestions.acceptedSoon') : t(`suggestions.status.${st.value}`),
)
</script>

<template>
  <span class="chip" :class="`chip-${st}`" :data-status="st">
    {{ label }}
    <span class="chip-icon" aria-hidden="true">{{ icon }}</span>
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
.chip-applied {
  /* distinct from "accepted" (green): teal, outlined; teal-ink on teal-soft is AA in both themes */
  background: var(--c-teal-soft);
  color: var(--c-teal-ink);
  box-shadow: inset 0 0 0 2px var(--c-teal-ink);
}
.chip-rejected {
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
</style>
