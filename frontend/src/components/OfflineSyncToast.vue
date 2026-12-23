<script setup lang="ts">
import { computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import type { L10n } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { announce } from '@/composables/useAnnouncer'
import { useAuthStore } from '@/stores/auth'
import { useOfflineStore } from '@/stores/offline'
import { useCurriculumStore } from '@/stores/curriculum'
import { summaryLines, summaryXp } from '@/offline/summary'

/**
 * After offline sessions sync (cycle 41): "Your offline practice is checked!", one line per session
 * ("You got 8/10 in Fractions — 2 stars!"), the XP, and "See the review". Stays until closed (it
 * holds a link), goes away on logout.
 */
const { t } = useI18n()
const { l } = useL10n()
const router = useRouter()
const auth = useAuthStore()
const offline = useOfflineStore()
const curriculum = useCurriculumStore()

const name = (title: L10n | null, id: number) => {
  const tt = title ?? curriculum.findSkill(id)?.skill.title ?? null
  return tt ? l(tt) : t('offline.unknownSkill', { n: id })
}
const credited = computed(() => offline.toastOpen && !!offline.summary?.sessions.length)
/** Only refused sessions (e.g. answered too fast): say so, no review. */
const onlyRejected = computed(() => !credited.value && offline.rejectedNotice > 0)
const show = computed(() => (credited.value || onlyRejected.value) && auth.isLoggedIn)
const lines = computed(() => summaryLines(offline.summary, (k, p, n) => (n === undefined ? t(k, p ?? {}) : t(k, p ?? {}, n)), name))
const xp = computed(() => summaryXp(offline.summary))
const rejected = computed(() => (credited.value ? (offline.summary?.rejected ?? 0) : offline.rejectedNotice))

watch(show, (v) => {
  if (!v) return
  if (onlyRejected.value) announce(`${t('offline.rejectedTitle')}. ${t('offline.rejected', { n: rejected.value }, rejected.value)}`)
  else announce(`${t('offline.syncedTitle')} ${lines.value.join(' ')}`)
})

function review() {
  offline.dismissToast()
  router.push({ name: 'offline-review' }).catch(() => undefined)
}
</script>

<template>
  <div class="sync-wrap">
    <Transition name="sync">
      <section v-if="show" class="sync-toast" aria-labelledby="sync-title" data-testid="offline-sync-toast">
        <div class="sync-text">
          <h2 v-if="onlyRejected" id="sync-title" class="sync-title"><span aria-hidden="true">⚠️</span> {{ t('offline.rejectedTitle') }}</h2>
          <h2 v-else id="sync-title" class="sync-title"><span aria-hidden="true">✅</span> {{ t('offline.syncedTitle') }}</h2>
          <ul v-if="!onlyRejected" class="sync-lines">
            <li v-for="(line, i) in lines" :key="i" data-testid="offline-sync-line">{{ line }}</li>
          </ul>
          <p v-if="xp > 0" class="sync-xp">{{ t('offline.syncedXp', { xp }) }}</p>
          <p v-if="rejected" class="sync-rej">{{ t('offline.rejected', { n: rejected }, rejected) }}</p>
        </div>
        <div class="sync-actions">
          <button v-if="!onlyRejected" type="button" class="btn btn-yellow sync-btn" data-testid="offline-see-review" @click="review">{{ t('offline.seeReview') }}</button>
          <button type="button" class="sync-close" :aria-label="t('common.close')" :title="t('common.close')" data-testid="offline-sync-close" @click="offline.dismissToast()">
            <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
              <path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" />
            </svg>
          </button>
        </div>
      </section>
    </Transition>
  </div>
</template>

<style scoped>
.sync-wrap {
  position: fixed;
  left: 0;
  right: 0;
  bottom: calc(5.5rem + env(safe-area-inset-bottom));
  display: flex;
  justify-content: center;
  pointer-events: none;
  z-index: 42;
  padding: 0 0.75rem;
}
.sync-toast {
  pointer-events: auto;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 0.75rem;
  width: 100%;
  max-width: 32rem;
  min-width: 0;
  background: var(--c-ink);
  color: var(--c-card);
  padding: 0.75rem 0.6rem 0.75rem 0.9rem;
  border-radius: 18px;
  box-shadow: 0 10px 30px rgba(var(--shadow-rgb), 0.3);
}
.sync-text {
  flex: 1 1 12rem;
  min-width: 0;
}
.sync-title {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 900;
}
.sync-lines {
  margin: 0.3rem 0 0;
  padding: 0;
  list-style: none;
  font-weight: 700;
  overflow-wrap: anywhere;
}
.sync-xp,
.sync-rej {
  margin: 0.25rem 0 0;
  font-weight: 700;
  font-size: 0.92rem;
}
.sync-actions {
  display: flex;
  align-items: center;
  gap: 0.25rem;
  margin-left: auto;
}
.sync-btn {
  min-height: 44px;
  padding: 0.4rem 1rem;
  font-size: 1rem;
}
.sync-close {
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
.sync-close:focus-visible {
  outline: none;
  box-shadow: 0 0 0 3px var(--c-yellow);
}
@media (min-width: 900px) {
  .sync-wrap {
    bottom: 1.5rem;
  }
}
.sync-enter-active,
.sync-leave-active {
  transition:
    transform 0.25s ease,
    opacity 0.25s ease;
}
.sync-enter-from,
.sync-leave-to {
  transform: translateY(1rem);
  opacity: 0;
}
@media (prefers-reduced-motion: reduce) {
  .sync-enter-active,
  .sync-leave-active {
    transition: none;
  }
}
</style>
