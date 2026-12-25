<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { DuelReaction } from '@/api/types'
import { useLiveStore } from '@/stores/live'
import { LIVE_REACTIONS } from '@/utils/live'

/** The fixed reactions (no text between players), one per second, and the last ones received. */
const { t } = useI18n()
const live = useLiveStore()
const resting = ref(false)
let timer: ReturnType<typeof setTimeout> | undefined

function react(r: DuelReaction) {
  if (resting.value || !live.react(r)) return
  resting.value = true
  timer = setTimeout(() => (resting.value = false), 1000)
}
onBeforeUnmount(() => clearTimeout(timer))
const emoji = (r: DuelReaction) => LIVE_REACTIONS.find((x) => x.key === r)?.emoji
</script>

<template>
  <section class="reactions" :aria-label="t('live.reactions')">
    <ul class="seen" data-testid="live-reactions-seen">
      <li v-for="r in live.reactions" :key="r.key"><span aria-hidden="true">{{ emoji(r.reaction) }}</span> {{ r.name }}: {{ t(`live.reaction.${r.reaction}`) }}</li>
    </ul>
    <div class="buttons">
      <!-- aria-disabled: a disabled button would lose the keyboard focus every time -->
      <button
        v-for="r in LIVE_REACTIONS"
        :key="r.key"
        type="button"
        class="react"
        :aria-disabled="resting || !live.connected"
        :data-reaction="r.key"
        @click="react(r.key)"
      >
        <span class="emoji" aria-hidden="true">{{ r.emoji }}</span> {{ t(`live.reaction.${r.key}`) }}
      </button>
    </div>
  </section>
</template>

<style scoped>
.reactions {
  display: grid;
  gap: 0.4rem;
  min-width: 0;
}
.seen {
  list-style: none;
  margin: 0;
  padding: 0;
  min-height: 1.8rem;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.25rem 0.9rem;
  font-size: 0.92rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.buttons {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.5rem;
}
.react {
  min-height: 48px;
  padding: 0.35rem 0.9rem;
  border: 2px solid var(--c-line-strong);
  border-radius: 999px;
  background: var(--c-card);
  color: var(--c-ink);
  font: inherit;
  font-size: 0.95rem;
  font-weight: 800;
  cursor: pointer;
  touch-action: manipulation;
}
.react:hover {
  border-color: var(--c-primary);
}
.react[aria-disabled='true'] {
  cursor: default;
  border-style: dashed;
}
.emoji {
  font-size: 1.3rem;
}
</style>
