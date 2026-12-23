<script setup lang="ts">
/** One dot per question: right, wrong, still open; the current one is ringed. */
defineProps<{ outcomes: (boolean | null)[]; current: number; label: string }>()
</script>

<template>
  <ol class="dots" :aria-label="label">
    <li v-for="(o, i) in outcomes" :key="i" class="dot" :class="{ ok: o === true, bad: o === false, cur: i === current }" aria-hidden="true" />
  </ol>
</template>

<style scoped>
.dots {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}
.dot {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: var(--c-line);
}
.dot.cur {
  box-shadow: 0 0 0 2px var(--c-primary);
}
.dot.ok {
  background: var(--c-green);
}
.dot.bad {
  background: var(--c-red);
}
</style>
