<script setup lang="ts">
import { computed } from 'vue'
import { REWARD_SHAPES, type RewardKind } from '@/utils/rewards'

/** One reward icon (cycle 21): a world's star / flower / shell…, earned (coloured) or empty (grey). Decorative. */
const props = withDefaults(defineProps<{ kind: RewardKind; on?: boolean; size?: number }>(), { on: true, size: 22 })
const shapes = computed(() => REWARD_SHAPES[props.kind] ?? REWARD_SHAPES.star)
function fill(s: { fill: string | null; detail?: boolean }): string {
  if (s.fill === null) return 'none'
  if (props.on) return s.fill
  return s.detail ? 'var(--c-star-empty-line)' : 'var(--c-star-empty)'
}
</script>

<template>
  <svg :width="size" :height="size" viewBox="0 0 24 24" aria-hidden="true" class="reward" :class="[`r-${kind}`, { on }]" :data-reward="kind">
    <path
      v-for="(s, i) in shapes"
      :key="i"
      :d="s.d"
      :fill="fill(s)"
      :stroke="on ? s.stroke : 'var(--c-star-empty-line)'"
      :stroke-width="s.width ?? 1.6"
      :transform="s.transform"
      stroke-linejoin="round"
      stroke-linecap="round"
    />
  </svg>
</template>
