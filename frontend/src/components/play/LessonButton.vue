<script setup lang="ts">
import { useI18n } from 'vue-i18n'

/** "Lesson": opens the lesson over the running session. */
const { t } = useI18n()
</script>

<template>
  <button type="button" class="lesson-btn" aria-haspopup="dialog">
    <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
      <path
        d="M12 6.5C10 5 7 4.5 3.5 5v13.5C7 18 10 18.5 12 20c2-1.5 5-2 8.5-1.5V5C17 4.5 14 5 12 6.5zM12 6.5V20"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linejoin="round"
      />
    </svg>
    {{ t('practice.lesson') }}
  </button>
</template>

<style scoped>
.lesson-btn {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  min-height: 44px;
  padding: 0 0.85rem;
  border-radius: 999px;
  border: 2px solid var(--c-primary-soft);
  background: var(--c-card);
  color: var(--c-primary-dark);
  font: inherit;
  font-weight: 800;
  cursor: pointer;
  box-shadow: 0 3px 0 var(--c-primary-soft);
  touch-action: manipulation;
}
.lesson-btn:hover {
  background: var(--c-primary-soft);
}
.lesson-btn:active {
  transform: translateY(2px);
  box-shadow: 0 1px 0 var(--c-primary-soft);
}
</style>
