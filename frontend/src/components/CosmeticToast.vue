<script setup lang="ts">
import { computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { useAvatarText } from '@/composables/useAvatarText'
import { dismissCosmetics, newCosmetics, slotOfPart } from '@/utils/cosmetics'
import { resolveAvatar } from '@/utils/avatar'
import Avatar from './Avatar.vue'

/**
 * "New look unlocked!" (cycle 40): shown once after a session finish that answered a non-empty
 * `new_cosmetics` (the server announces each unlock once). The avatar wears the first new part.
 * It stays until closed or "Try it on" (no timer: it holds a link), and goes away on logout.
 */
const { t } = useI18n()
const auth = useAuthStore()
const router = useRouter()
const route = useRoute()
const { partName } = useAvatarText()

const show = computed(() => newCosmetics.value.length > 0 && auth.isLoggedIn)
const names = computed(() =>
  newCosmetics.value.map((id) => partName(slotOfPart(id) ?? 'accessory', id)).join(', '),
)
const preview = computed(() => {
  const base = resolveAvatar(auth.user?.avatar, auth.user?.id ?? '')
  const first = newCosmetics.value[0]
  const slot = first ? slotOfPart(first) : null
  return slot ? { ...base, [slot]: first } : base
})

watch(
  () => auth.isLoggedIn,
  (v) => {
    if (!v) dismissCosmetics()
  },
)

function tryIt() {
  dismissCosmetics()
  if (route.name === 'profile') router.replace({ name: 'profile', query: { avatar: '1' } }).catch(() => undefined)
  else router.push({ name: 'profile', query: { avatar: '1' } }).catch(() => undefined)
}
</script>

<template>
  <div class="cos-wrap" aria-live="polite">
    <Transition name="cos">
      <div v-if="show" class="cos-toast" role="status" data-testid="cosmetic-toast">
        <Avatar :avatar="preview" :seed="auth.user?.id ?? ''" size="md" class="cos-av" />
        <div class="cos-text">
          <strong class="cos-title">{{ t('avatar.toastTitle') }}</strong>
          <span class="cos-parts">{{ t('avatar.toastText', { parts: names }) }}</span>
        </div>
        <button type="button" class="btn btn-yellow cos-try" data-testid="cosmetic-try" @click="tryIt">{{ t('avatar.toastTry') }}</button>
        <button type="button" class="cos-close" :aria-label="t('avatar.toastClose')" :title="t('avatar.toastClose')" data-testid="cosmetic-close" @click="dismissCosmetics">
          <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
            <path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" />
          </svg>
        </button>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.cos-wrap {
  position: fixed;
  left: 0;
  right: 0;
  top: calc(5rem + env(safe-area-inset-top));
  display: flex;
  justify-content: center;
  pointer-events: none;
  z-index: 41;
  padding: 0 0.75rem;
}
.cos-toast {
  pointer-events: auto;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 0.7rem;
  max-width: 30rem;
  min-width: 0;
  background: var(--c-ink);
  color: var(--c-card);
  padding: 0.5rem 0.5rem 0.5rem 0.6rem;
  border-radius: 18px;
  box-shadow: 0 10px 30px rgba(var(--shadow-rgb), 0.3);
}
.cos-av {
  box-shadow: 0 0 0 3px var(--c-yellow);
}
.cos-text {
  display: grid;
  flex: 1 1 9rem;
  min-width: 0;
}
.cos-title {
  font-weight: 900;
}
.cos-parts {
  font-weight: 700;
  font-size: 0.92rem;
  overflow-wrap: anywhere;
}
.cos-try {
  min-height: 44px;
  padding: 0.4rem 1rem;
  font-size: 1rem;
  white-space: nowrap;
}
.cos-close {
  display: grid;
  place-items: center;
  width: 44px;
  height: 44px;
  flex: none;
  border: 0;
  border-radius: 12px;
  background: transparent;
  color: inherit;
  cursor: pointer;
}
.cos-close:focus-visible {
  outline: none;
  box-shadow: 0 0 0 3px var(--c-yellow);
}
.cos-enter-active,
.cos-leave-active {
  transition:
    transform 0.25s ease,
    opacity 0.25s ease;
}
.cos-enter-from,
.cos-leave-to {
  transform: translateY(-1rem);
  opacity: 0;
}
@media (prefers-reduced-motion: reduce) {
  .cos-enter-active,
  .cos-leave-active {
    transition: none;
  }
}
</style>
