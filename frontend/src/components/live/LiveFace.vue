<script setup lang="ts">
import { computed } from 'vue'
import type { AvatarSpec } from '@/api/types'
import { AVATAR_SIZES, type AvatarSize } from '@/utils/avatar'
import { useLiveStore } from '@/stores/live'
import Avatar from '@/components/Avatar.vue'

/**
 * The picture beside a player's name. Where names are hidden (cycle 52) it is
 * the same plain figure for everybody who does not show theirs; only the colour changes with the number. Decorative: the
 * name is always next to it.
 */
const props = withDefaults(defineProps<{ id: number; name: string; avatar?: AvatarSpec | null; size?: AvatarSize }>(), { avatar: null, size: 'sm' })
const live = useLiveStore()
const px = computed(() => AVATAR_SIZES[props.size])
const TINTS = 6
</script>

<template>
  <svg
    v-if="live.hidden && !avatar"
    class="plain"
    :class="`tint${props.id % TINTS}`"
    viewBox="0 0 40 40"
    :width="px"
    :height="px"
    aria-hidden="true"
    focusable="false"
    data-testid="live-plain-face"
  >
    <circle class="back" cx="20" cy="20" r="20" />
    <circle cx="20" cy="15.5" r="6.5" />
    <path d="M7.5 33a12.5 9.5 0 0 1 25 0a20 20 0 0 1-25 0z" />
  </svg>
  <Avatar v-else :avatar="avatar" :seed="name" :size="size" />
</template>

<style scoped>
.plain {
  display: block;
  flex: none;
  fill: var(--ink);
}
.back {
  fill: var(--soft);
}
.tint0 {
  --soft: var(--c-primary-soft);
  --ink: var(--c-primary-dark);
}
.tint1 {
  --soft: var(--c-yellow-soft);
  --ink: var(--c-yellow-ink);
}
.tint2 {
  --soft: var(--c-teal-soft);
  --ink: var(--c-teal-ink);
}
.tint3 {
  --soft: var(--c-pink-soft);
  --ink: var(--c-pink-ink);
}
.tint4 {
  --soft: var(--c-green-soft);
  --ink: var(--c-green-ink);
}
.tint5 {
  --soft: var(--c-orange-soft);
  --ink: var(--c-orange-ink);
}
</style>
