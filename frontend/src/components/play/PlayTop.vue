<script setup lang="ts">
import ProgressBar from '@/components/ProgressBar.vue'

/** The top row while playing: quit, progress, and the screen's own pill (score, time left, offline). */
defineProps<{ quitLabel: string; value: number; max: number; label: string }>()
const emit = defineEmits<{ quit: [] }>()
</script>

<template>
  <div class="top">
    <button type="button" class="quit" :aria-label="quitLabel" @click="emit('quit')">
      <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true">
        <path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
      </svg>
    </button>
    <ProgressBar class="grow" :value="value" :max="max" :label="label" />
    <slot />
  </div>
</template>

<style scoped>
.top {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}
.grow {
  flex: 1;
  min-width: 0;
}
.quit {
  flex: none;
  width: 44px;
  height: 44px;
  border-radius: 12px;
  border: 0;
  background: transparent;
  color: var(--c-muted);
  cursor: pointer;
  display: grid;
  place-items: center;
}
.quit:hover {
  background: var(--c-card);
  color: var(--c-ink);
}
</style>
