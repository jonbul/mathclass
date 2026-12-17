<script setup lang="ts">
import { computed, useId } from 'vue'
import type { AvatarSpec } from '@/api/types'
import { AVATAR_SIZES, avatarLayers, resolveAvatar, type AvatarSize } from '@/utils/avatar'

/**
 * A player's avatar (cycle 40): original SVG art built from parts (utils/avatarArt.ts). `avatar`
 * null or missing = the default, derived from `seed` (the user id or username) so it never changes
 * between screens. Decorative by default (the name sits next to it); pass `label` to make it an
 * image with a name (e.g. the editor preview).
 */
const props = withDefaults(
  defineProps<{
    avatar?: AvatarSpec | null
    seed?: string | number
    size?: AvatarSize | number
    label?: string
  }>(),
  { avatar: null, seed: '', size: 'md', label: '' },
)

const uid = useId()
const clipId = computed(() => `av-clip-${uid}`)
const px = computed(() => (typeof props.size === 'number' ? props.size : AVATAR_SIZES[props.size]))
const spec = computed(() => resolveAvatar(props.avatar, props.seed))
const layers = computed(() => avatarLayers(spec.value))
</script>

<template>
  <svg
    class="avatar-svg"
    :class="[`av-${typeof size === 'number' ? 'custom' : size}`, { 'av-framed': spec.frame !== 'none' }]"
    viewBox="0 0 120 120"
    :width="px"
    :height="px"
    :role="label ? 'img' : undefined"
    :aria-label="label || undefined"
    :aria-hidden="label ? undefined : 'true'"
    focusable="false"
    :data-avatar="`${spec.face}.${spec.hair}.${spec.hair_color}.${spec.eyes}.${spec.mouth}.${spec.accessory}.${spec.background}.${spec.frame}`"
  >
    <defs>
      <clipPath :id="clipId">
        <circle cx="60" cy="60" r="60" />
      </clipPath>
    </defs>
    <g :clip-path="`url(#${clipId})`">
      <component :is="s.tag" v-for="(s, i) in layers.clipped" :key="`c${i}`" v-bind="s.attrs" />
    </g>
    <component :is="s.tag" v-for="(s, i) in layers.over" :key="`o${i}`" v-bind="s.attrs" />
  </svg>
</template>

<style scoped>
.avatar-svg {
  display: block;
  flex: none;
  border-radius: 50%;
  overflow: visible;
}
</style>
