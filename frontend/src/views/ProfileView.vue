<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { Stats } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useL10n } from '@/composables/useL10n'
import { formatDate, formatPercent } from '@/utils/format'
import { levelProgress } from '@/utils/level'
import ProgressBar from '@/components/ProgressBar.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'

const { t } = useI18n()
const { locale } = useL10n()
const auth = useAuthStore()
const stats = ref<Stats | null>(null)
const loading = ref(true)
const error = ref<unknown>(null)

async function load() {
  loading.value = true
  error.value = null
  try {
    stats.value = await api.stats()
    auth.patchProgress({ xp: stats.value.xp, level: stats.value.level, streak_days: stats.value.streak_days })
  } catch (e) {
    error.value = e
  } finally {
    loading.value = false
  }
}
onMounted(load)

const xp = computed(() => stats.value?.xp ?? auth.user?.xp ?? 0)
const prog = computed(() => levelProgress(xp.value))
const level = computed(() => stats.value?.level ?? auth.user?.level ?? prog.value.level)

const tiles = computed(() => {
  const s = stats.value
  if (!s) return []
  return [
    { key: 'streak', icon: '🔥', label: t('profile.streak'), value: t('common.days', s.streak_days), color: '#ffe9dc', ink: '#8a3a00' },
    { key: 'stars', icon: '★', label: t('profile.starsTotal'), value: String(s.stars_total), color: '#fff4cc', ink: '#6b4b00' },
    { key: 'skills', icon: '✓', label: t('profile.skillsCompleted'), value: String(s.skills_completed), color: '#dcf8e7', ink: '#0b5a2d' },
    { key: 'sessions', icon: '▶', label: t('profile.sessions'), value: String(s.sessions_played), color: '#dcf6f3', ink: '#0a6159' },
    { key: 'accuracy', icon: '◎', label: t('profile.accuracy'), value: formatPercent(s.accuracy, locale.value), color: '#ffe4ee', ink: '#9a1243' },
    { key: 'xp', icon: '⚡', label: t('profile.xp'), value: String(s.xp), color: '#ece8ff', ink: '#3a22b8' },
  ]
})
</script>

<template>
  <div class="profile">
    <section v-if="auth.user" class="card hero">
      <div class="avatar" aria-hidden="true">{{ auth.user.username.slice(0, 1).toUpperCase() }}</div>
      <div class="who">
        <h1>{{ auth.user.username }}</h1>
        <p class="muted">
          {{ t('profile.memberSince', { date: formatDate(auth.user.created_at, locale) }) }}
          <span v-if="auth.user.is_admin" class="pill">{{ t('profile.admin') }}</span>
        </p>
      </div>
      <div class="level-box">
        <span class="level-num">{{ level }}</span>
        <span class="level-label">{{ t('profile.level') }}</span>
      </div>
      <div class="lvl-progress">
        <ProgressBar
          :value="xp - prog.from"
          :max="prog.to - prog.from"
          :label="t('profile.toNext', { xp: prog.remaining, level: prog.level + 1 })"
          color="linear-gradient(90deg, #5b3df5, #ff4f8b)"
        />
        <p class="muted small">
          {{ xp }} XP · {{ t('profile.toNext', { xp: prog.remaining, level: prog.level + 1 }) }}
        </p>
      </div>
    </section>

    <div v-if="loading && !stats" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <ErrorAlert v-else-if="error" :error="error" retry @retry="load" />

    <ul v-if="stats" class="tiles">
      <li v-for="tile in tiles" :key="tile.key" class="tile" :style="{ background: tile.color, color: tile.ink }">
        <span class="tile-icon" aria-hidden="true">{{ tile.icon }}</span>
        <span class="tile-value">{{ tile.value }}</span>
        <span class="tile-label">{{ tile.label }}</span>
      </li>
    </ul>

    <p class="actions">
      <RouterLink to="/change-password" class="btn btn-ghost">{{ t('profile.changePassword') }}</RouterLink>
    </p>
  </div>
</template>

<style scoped>
.profile {
  max-width: 760px;
  margin: 0 auto;
  display: grid;
  gap: 1rem;
}
.hero {
  display: grid;
  grid-template-columns: auto 1fr auto;
  gap: 1rem;
  align-items: center;
}
.avatar {
  width: 72px;
  height: 72px;
  border-radius: 22px;
  display: grid;
  place-items: center;
  font-size: 2.2rem;
  font-weight: 900;
  color: #fff;
  background: linear-gradient(135deg, var(--c-primary), var(--c-pink));
  box-shadow: 0 4px 0 var(--c-primary-dark);
}
.who h1 {
  margin: 0;
  word-break: break-word;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.small {
  font-size: 0.9rem;
  margin-top: 0.35rem;
  font-weight: 700;
}
.level-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  background: var(--c-yellow);
  color: var(--c-ink);
  border-radius: 18px;
  padding: 0.4rem 0.9rem;
  box-shadow: 0 4px 0 #c48f00;
}
.level-num {
  font-size: 1.9rem;
  font-weight: 900;
  line-height: 1;
  font-family: var(--font-num);
}
.level-label {
  font-size: 0.75rem;
  font-weight: 800;
  text-transform: uppercase;
}
.lvl-progress {
  grid-column: 1 / -1;
}
.tiles {
  list-style: none;
  padding: 0;
  margin: 0;
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 0.75rem;
}
.tile {
  border-radius: var(--radius);
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.15rem;
  animation: bounce-in 0.3s ease both;
}
.tile:nth-child(2) { animation-delay: 0.05s; }
.tile:nth-child(3) { animation-delay: 0.1s; }
.tile:nth-child(4) { animation-delay: 0.15s; }
.tile:nth-child(5) { animation-delay: 0.2s; }
.tile:nth-child(6) { animation-delay: 0.25s; }
.tile-icon {
  font-size: 1.4rem;
}
.tile-value {
  font-size: 1.8rem;
  font-weight: 900;
  font-family: var(--font-num);
}
.tile-label {
  font-weight: 800;
  font-size: 0.92rem;
}
.actions {
  text-align: center;
}
@media (min-width: 640px) {
  .tiles {
    grid-template-columns: repeat(3, 1fr);
  }
}
</style>
