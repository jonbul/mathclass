<script setup lang="ts">
/** The × of the toasts (new version, new look, offline sync, language). The click falls through to the button. */
defineProps<{ label: string }>()
</script>

<template>
  <button type="button" :aria-label="label" :title="label">
    <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
      <path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" />
    </svg>
  </button>
</template>

<style scoped>
button {
  display: grid;
  place-items: center;
  width: 44px;
  height: 44px;
  flex: none;
  border: 0;
  border-radius: 12px;
  background: transparent;
  color: inherit;
  cursor: pointer;
}
button:focus-visible {
  outline: none;
  box-shadow: 0 0 0 3px var(--c-yellow);
}
</style>
