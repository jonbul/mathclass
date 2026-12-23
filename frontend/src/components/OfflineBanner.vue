<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useL10n } from '@/composables/useL10n'
import { isOffline } from '@/offline/connectivity'
import { useOfflineStore } from '@/stores/offline'
import { useCurriculumStore } from '@/stores/curriculum'

/**
 * Learn page, offline practice (cycle 41): with no connection, "You're offline" and a "Practise
 * offline" button for each skill of the pack (a skill whose sessions are all played is disabled,
 * with why). Online it only shows while played sessions wait to be checked.
 */
const { t } = useI18n()
const { l } = useL10n()
const offline = useOfflineStore()
const curriculum = useCurriculumStore()

const visible = computed(() => isOffline.value || offline.pending > 0)
const skills = computed(() =>
  offline.skills.map((s) => {
    const title = s.title ?? curriculum.findSkill(s.skill_id)?.skill.title ?? null
    return { ...s, name: title ? l(title) : t('offline.unknownSkill', { n: s.skill_id }) }
  }),
)
</script>

<template>
  <section v-if="visible" id="offline-banner" tabindex="-1" class="obanner card" :class="{ off: isOffline }" aria-labelledby="offline-banner-title" data-testid="offline-banner">
    <div class="ob-head">
      <span class="ob-icon" aria-hidden="true">
        <svg viewBox="0 0 24 24" width="28" height="28" focusable="false">
          <path d="M2 8.5a15 15 0 0 1 20 0M5.5 12a10 10 0 0 1 13 0M9 15.5a5 5 0 0 1 6 0" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" />
          <circle cx="12" cy="19" r="1.6" fill="currentColor" />
          <path v-if="isOffline" d="M3 3l18 18" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
        </svg>
      </span>
      <div class="ob-text">
        <h2 id="offline-banner-title" class="ob-title">{{ isOffline ? t('offline.bannerTitle') : t('offline.syncing') }}</h2>
        <p v-if="isOffline" class="ob-p">{{ t('offline.bannerText') }}</p>
        <p v-if="offline.pending" class="ob-pending" data-testid="offline-pending">
          <span aria-hidden="true">⏳</span> {{ t('offline.pending', { n: offline.pending }, offline.pending) }}
        </p>
      </div>
    </div>

    <template v-if="isOffline">
      <p v-if="!offline.enabled" class="ob-p">{{ t('offline.disabled') }}</p>
      <p v-else-if="!skills.length" class="ob-p" data-testid="offline-empty">{{ t('offline.empty') }}</p>
      <template v-else>
        <h3 class="ob-sub">{{ t('offline.packTitle') }}</h3>
        <ul class="ob-list">
          <li v-for="s in skills" :key="s.skill_id" class="ob-item" :data-skill-id="s.skill_id">
            <span class="ob-skill">
              <strong>{{ s.name }}</strong>
              <span :id="`ob-left-${s.skill_id}`" class="ob-left">{{ s.left ? t('offline.sessionsLeft', { n: s.left }, s.left) : t('offline.noneLeftHint') }}</span>
            </span>
            <RouterLink
              v-if="s.left"
              :to="{ name: 'offline-practice', params: { skillId: s.skill_id } }"
              class="btn btn-green ob-btn"
              :aria-label="t('offline.practiseSkill', { skill: s.name })"
              :aria-describedby="`ob-left-${s.skill_id}`"
              data-testid="offline-practise"
            >
              {{ t('offline.practise') }}
            </RouterLink>
            <button v-else type="button" class="btn ob-btn" disabled :aria-describedby="`ob-left-${s.skill_id}`">{{ t('offline.noneLeft') }}</button>
          </li>
        </ul>
        <p class="ob-note">{{ t('offline.otherSkills') }}</p>
      </template>
    </template>
  </section>
</template>

<style scoped>
.obanner {
  border: 3px solid var(--c-teal);
  background: var(--c-teal-soft);
  color: var(--c-ink);
  padding: 1rem;
  margin-bottom: 1rem;
  min-width: 0;
}
.obanner:not(.off) {
  border-color: var(--c-line-strong);
  background: var(--c-card);
}
.ob-head {
  display: flex;
  gap: 0.75rem;
  align-items: flex-start;
}
.ob-icon {
  flex: none;
  display: grid;
  place-items: center;
  width: 44px;
  height: 44px;
  border-radius: 50%;
  background: var(--c-card);
  color: var(--c-teal-ink);
}
.ob-text {
  min-width: 0;
}
.ob-title {
  margin: 0;
  font-size: 1.2rem;
}
.ob-p,
.ob-pending,
.ob-note {
  margin: 0.35rem 0 0;
  overflow-wrap: anywhere;
}
.ob-pending {
  font-weight: 800;
}
.ob-note {
  color: var(--c-ink-soft);
  font-size: 0.95rem;
}
.ob-sub {
  margin: 0.9rem 0 0.4rem;
  font-size: 1rem;
}
.ob-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.5rem;
}
.ob-item {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  background: var(--c-card);
  border: 2px solid var(--c-line);
  border-radius: 14px;
  padding: 0.6rem 0.75rem;
}
.ob-skill {
  display: flex;
  flex-direction: column;
  min-width: 0;
  flex: 1 1 10rem;
  overflow-wrap: anywhere;
}
.ob-left {
  color: var(--c-ink-soft);
  font-size: 0.9rem;
}
.ob-btn {
  min-height: 44px;
  flex: 0 1 auto;
  max-width: 100%;
  white-space: normal;
}
</style>
