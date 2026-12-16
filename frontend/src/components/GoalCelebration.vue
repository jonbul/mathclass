<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import ConfettiBurst from '@/components/ConfettiBurst.vue'
import { announce } from '@/composables/useAnnouncer'
import { celebrationText, MAX_SHIELDS, type GoalCelebration } from '@/utils/weeklyGoal'

/**
 * "Weekly goal reached!" after a session (cycle 36): a card on the results with the bonus XP and
 * "Shield earned", plus confetti (none under reduced motion). The parent shows it once (the server
 * flag `weekly_goal_reached_now` plus a per-week guard on this device, utils/weeklyGoal).
 * Screen readers hear it with the results announcement (`celebrationText`), or on its own with
 * `announce` (after a goal change on Learn / Profile).
 */
const props = defineProps<{ celebration: GoalCelebration; announce?: boolean }>()
defineEmits<{ close: [] }>()
const { t } = useI18n()
onMounted(() => {
  if (props.announce) announce(celebrationText((k, p) => t(k, p ?? {}), props.celebration))
})
</script>

<template>
  <section class="goal-cele" aria-labelledby="goal-cele-title" data-testid="goal-celebration">
    <ConfettiBurst />
    <span class="gc-icon" aria-hidden="true">🎯</span>
    <div class="gc-body">
      <h2 id="goal-cele-title" class="gc-title">{{ t('goals.celebrateTitle') }}</h2>
      <p class="gc-chips">
        <span class="gc-chip gc-xp" data-testid="goal-bonus">{{ t('goals.celebrateXp', { xp: celebration.bonusXp }) }}</span>
        <span v-if="celebration.shieldEarned" class="gc-chip gc-shield" data-testid="goal-shield-earned">
          <span aria-hidden="true">🛡</span> {{ t('goals.shieldEarned') }}
        </span>
        <span v-else class="gc-chip gc-shield muted">
          <span aria-hidden="true">🛡</span> {{ t('goals.shieldsFull', { n: MAX_SHIELDS }) }}
        </span>
      </p>
    </div>
    <button type="button" class="gc-close" :aria-label="t('common.close')" :title="t('common.close')" data-testid="goal-celebration-close" @click="$emit('close')">
      <span aria-hidden="true">✕</span>
    </button>
  </section>
</template>

<style scoped>
.goal-cele {
  position: relative;
  display: flex;
  gap: 0.75rem;
  align-items: center;
  padding: 0.9rem 3rem 0.9rem 1rem;
  border-radius: var(--radius);
  border: 2px solid var(--c-green-line);
  background: var(--c-green-soft);
  color: var(--c-green-ink);
  animation: bounce-in 0.35s ease both;
  text-align: left;
}
.gc-icon {
  font-size: 2rem;
  line-height: 1;
}
.gc-body {
  min-width: 0;
}
.gc-title {
  margin: 0;
  font-size: 1.15rem;
}
.gc-chips {
  margin: 0.35rem 0 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
}
.gc-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding: 0.2rem 0.65rem;
  border-radius: 999px;
  font-weight: 800;
  background: var(--c-card);
  color: var(--c-ink);
  border: 2px solid var(--c-green-line);
}
.gc-xp {
  background: var(--c-yellow);
  color: var(--c-on-yellow);
  border-color: var(--c-yellow-shadow);
}
.gc-shield.muted {
  color: var(--c-ink-soft);
}
.gc-close {
  position: absolute;
  top: 0.25rem;
  right: 0.25rem;
  width: 44px;
  height: 44px;
  border: 0;
  border-radius: 12px;
  background: transparent;
  color: inherit;
  font: inherit;
  font-weight: 800;
  cursor: pointer;
}
.gc-close:hover {
  background: color-mix(in srgb, var(--c-ink) 8%, transparent);
}
</style>
