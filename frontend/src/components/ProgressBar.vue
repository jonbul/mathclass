<script setup lang="ts">
defineProps<{ value: number; max: number; label: string; color?: string }>()
</script>

<template>
  <div
    class="bar"
    role="progressbar"
    :aria-valuenow="value"
    aria-valuemin="0"
    :aria-valuemax="max"
    :aria-label="label"
  >
    <div class="fill" :style="{ width: `${max > 0 ? Math.min(100, (value / max) * 100) : 0}%`, background: color }" />
  </div>
</template>

<style scoped>
.bar {
  height: 16px;
  border-radius: 999px;
  background: var(--c-primary-soft);
  overflow: hidden;
  border: 2px solid var(--c-line-strong);
}
.fill {
  height: 100%;
  border-radius: 999px;
  background: linear-gradient(90deg, var(--c-teal), var(--c-green));
  transition: width 0.45s cubic-bezier(0.3, 1.3, 0.5, 1);
  position: relative;
}
.fill::after {
  content: '';
  position: absolute;
  left: 6px;
  right: 6px;
  top: 3px;
  height: 3px;
  border-radius: 3px;
  background: rgba(255, 255, 255, 0.45);
}
</style>
