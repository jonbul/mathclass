<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAuthStore } from '@/stores/auth'
import { shieldCount, shieldNotice } from '@/utils/weeklyGoal'
import ShieldCount from '@/components/ShieldCount.vue'

/**
 * "Your shield saved your N-day streak" (cycle 36): shown once. As soon as the session user carries
 * `shield_used_notice` the notice shows and is acknowledged at once (the server clears it), so it
 * never comes back on another page or device; "Great!" closes it. A floating card at the bottom of
 * the screen, so it never pushes the planets down.
 */
const { t } = useI18n()
const auth = useAuthStore()
const days = ref(0)
const left = computed(() => shieldCount(auth.user))
watch(
  () => shieldNotice(auth.user),
  (n) => {
    if (n > 0 && days.value === 0) {
      days.value = n
      auth.ackShieldNotice()
    }
  },
  { immediate: true },
)
</script>

<template>
  <div class="sn-wrap">
    <Transition name="sn">
      <section v-if="days > 0" class="sn" role="status" aria-labelledby="sn-title" data-testid="shield-notice">
        <span class="sn-icon" aria-hidden="true">🛡</span>
        <div class="sn-body">
          <h2 id="sn-title" class="sn-title">{{ t('goals.shieldSaved', { n: days }, days) }}</h2>
          <p class="sn-text">
            {{ t('goals.shieldSavedText') }}
            <ShieldCount :n="left" />
          </p>
        </div>
        <button type="button" class="btn btn-yellow sn-ok" data-testid="shield-notice-ok" @click="days = 0">
          {{ t('goals.shieldOk') }}
        </button>
      </section>
    </Transition>
  </div>
</template>

<style scoped>
.sn-wrap {
  position: fixed;
  left: 0;
  right: 0;
  bottom: calc(1rem + env(safe-area-inset-bottom));
  display: flex;
  justify-content: center;
  padding: 0 0.75rem;
  z-index: 31;
  pointer-events: none;
}
/* above the bottom tab bar on small screens */
@media (max-width: 759px) {
  .sn-wrap {
    bottom: calc(4.75rem + env(safe-area-inset-bottom));
  }
}
.sn {
  pointer-events: auto;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 0.75rem;
  max-width: 30rem;
  width: 100%;
  padding: 0.8rem 1rem;
  border-radius: var(--radius);
  background: var(--c-ink);
  color: var(--c-card);
  box-shadow: 0 10px 30px rgba(var(--shadow-rgb), 0.35);
}
.sn-icon {
  font-size: 1.8rem;
  line-height: 1;
}
.sn-body {
  flex: 1 1 12rem;
  min-width: 0;
}
.sn-title {
  margin: 0;
  font-size: 1.05rem;
}
.sn-text {
  margin: 0.2rem 0 0;
  font-size: 0.92rem;
  opacity: 0.92;
}
.sn-ok {
  min-height: 44px;
  padding: 0.45rem 1.1rem;
  font-size: 1rem;
  margin-left: auto;
}
.sn-enter-active,
.sn-leave-active {
  transition: all 0.25s ease;
}
.sn-enter-from,
.sn-leave-to {
  opacity: 0;
  transform: translateY(20px);
}
</style>
