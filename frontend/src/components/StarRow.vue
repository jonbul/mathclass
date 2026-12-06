<script setup lang="ts">
import { useI18n } from 'vue-i18n'

const props = withDefaults(defineProps<{ stars: number; size?: number; animate?: boolean; delay?: number }>(), {
  size: 22,
  animate: false,
  delay: 350,
})
const { t } = useI18n()
const clamp = (n: number) => Math.max(0, Math.min(3, Math.round(n || 0)))
</script>

<template>
  <span class="stars" role="img" :aria-label="t('learn.stars', { n: clamp(props.stars) })">
    <svg
      v-for="i in 3"
      :key="i"
      :width="size"
      :height="size"
      viewBox="0 0 24 24"
      aria-hidden="true"
      class="star"
      :class="{ on: i <= clamp(stars), anim: animate && i <= clamp(stars) }"
      :style="animate ? { animationDelay: `${(i - 1) * delay}ms` } : undefined"
    >
      <path
        d="M12 2.6l2.9 6 6.5.8-4.8 4.5 1.2 6.5L12 17.3l-5.8 3.1 1.2-6.5L2.6 9.4l6.5-.8z"
        stroke-linejoin="round"
        stroke-width="1.6"
      />
    </svg>
  </span>
</template>

<style scoped>
.stars {
  display: inline-flex;
  gap: 2px;
  vertical-align: middle;
}
.star path {
  fill: var(--c-star-empty);
  stroke: var(--c-star-empty-line);
}
.star.on path {
  fill: var(--c-yellow);
  stroke: #d69e00;
}
.star.anim {
  animation: pop 0.5s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
</style>
