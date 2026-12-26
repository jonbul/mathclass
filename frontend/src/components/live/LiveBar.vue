<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useLiveStore } from '@/stores/live'

/** The top row during a match: leave, which question, a small line (or "Reconnecting…") and the timer. */
defineProps<{ sub?: string; sticky?: boolean; big?: boolean }>()
const emit = defineEmits<{ quit: [] }>()
const { t } = useI18n()
const live = useLiveStore()
/** Which player I am, where nobody has a name. Not on the host's big screen: the class reads that one. */
const who = computed(() => (live.myNumber && live.state?.me.plays ? t('live.youAre', { name: live.myNumber }) : null))
</script>

<template>
  <div class="bar" :class="{ sticky, big }">
    <button type="button" class="quit" :aria-label="t('live.quit')" data-testid="live-quit" @click="emit('quit')">
      <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true">
        <path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
      </svg>
    </button>
    <div class="mid">
      <slot />
      <p v-if="who" class="sub"><strong data-testid="live-you-are">{{ who }}</strong></p>
      <p v-if="live.connected" class="sub" data-testid="live-sub">{{ sub }}</p>
      <!-- only this one speaks: the number of answers changes all the time -->
      <p class="sub" role="status" data-testid="live-reconnecting">{{ live.connected ? '' : t('live.reconnecting') }}</p>
    </div>
    <slot name="end" />
  </div>
</template>

<style scoped>
.bar {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.35rem 0.75rem 0.35rem 0.25rem;
  border: 2px solid var(--c-line);
  border-radius: 16px;
  background: var(--c-card);
  min-width: 0;
}
/* The timer stays in sight while the child types: under the app's header, or at the top of a short
   screen (an open keyboard makes it short), where the header scrolls away. */
.sticky {
  position: sticky;
  top: calc(3.9rem + env(safe-area-inset-top));
  z-index: 10;
}
@media (max-height: 640px) {
  .sticky {
    top: 0.25rem;
  }
}
.quit {
  flex: none;
  width: 44px;
  height: 44px;
  border: 0;
  border-radius: 12px;
  background: transparent;
  color: var(--c-ink-soft);
  display: grid;
  place-items: center;
  cursor: pointer;
}
.quit:hover {
  background: var(--c-surface-2);
  color: var(--c-ink);
}
.mid {
  flex: 1;
  min-width: 0;
}
.mid :slotted(*) {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 900;
  line-height: 1.2;
  overflow-wrap: anywhere;
}
.mid :slotted(*:focus) {
  outline: none;
}
.sub {
  margin: 0;
  font-size: 0.88rem;
  font-weight: 700;
  line-height: 1.25;
  color: var(--c-ink-soft);
}
.sub:empty {
  display: none;
}
@media (min-width: 760px) {
  .big .mid :slotted(*) {
    font-size: clamp(1.5rem, 2.2vw, 2.4rem);
  }
  .big .sub {
    font-size: clamp(1.2rem, 1.7vw, 2rem);
  }
  .big {
    font-size: clamp(1.4rem, 2vw, 2.2rem);
    padding-right: 1.5rem;
  }
}
</style>
