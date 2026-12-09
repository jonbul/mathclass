<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { rewardFor } from '@/utils/rewards'
import RewardIcon from '@/components/RewardIcon.vue'

/**
 * A skill's 0–3 reward icons. Since cycle 21 the icon follows the skill's world (`world` = world
 * key: flowers, drops, apples, …; stars when absent or unknown). Same aria-label everywhere:
 * "N of 3 stars".
 */
const props = withDefaults(
  defineProps<{ stars: number; size?: number; animate?: boolean; delay?: number; world?: string | null }>(),
  { size: 22, animate: false, delay: 350, world: null },
)
const { t } = useI18n()
const clamp = (n: number) => Math.max(0, Math.min(3, Math.round(n || 0)))
const kind = computed(() => rewardFor(props.world))
</script>

<template>
  <span class="stars" role="img" :aria-label="t('learn.stars', { n: clamp(props.stars) })" :data-reward="kind">
    <RewardIcon
      v-for="i in 3"
      :key="i"
      :kind="kind"
      :on="i <= clamp(stars)"
      :size="size"
      class="star"
      :class="{ anim: animate && i <= clamp(stars) }"
      :style="animate ? { animationDelay: `${(i - 1) * delay}ms` } : undefined"
    />
  </span>
</template>

<style scoped>
.stars {
  display: inline-flex;
  gap: 2px;
  vertical-align: middle;
}
.star.anim {
  animation: pop 0.5s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
</style>
