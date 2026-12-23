<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { Stats } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useBadgesStore } from '@/stores/badges'
import { useL10n } from '@/composables/useL10n'
import { formatDate, formatPercent } from '@/utils/format'
import { levelProgress } from '@/utils/level'
import ProgressBar from '@/components/ProgressBar.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import BadgeIcon from '@/components/BadgeIcon.vue'
import AndroidAppLink from '@/components/AndroidAppLink.vue'
import InstallAppCard from '@/components/InstallAppCard.vue'
import ThemeSwitcher from '@/components/ThemeSwitcher.vue'
import YourDataCard from '@/components/YourDataCard.vue'
import ClassesCard from '@/components/ClassesCard.vue'
import OfflineSettingsCard from '@/components/OfflineSettingsCard.vue'
import ShieldCount from '@/components/ShieldCount.vue'
import WeeklyHistoryCard from '@/components/WeeklyHistoryCard.vue'
import { shieldCount } from '@/utils/weeklyGoal'
import { isNativeApp } from '@/utils/native'
import Avatar from '@/components/Avatar.vue'
import AvatarEditor from '@/components/AvatarEditor.vue'

const { t } = useI18n()
/** The "get the Android app" card makes no sense inside the app itself. */
const inApp = isNativeApp()
const { locale, l } = useL10n()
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
const badges = useBadgesStore()
const recentBadges = computed(() =>
  badges.badges
    .filter((b) => !!b.earned_at)
    .sort((a, b) => String(b.earned_at).localeCompare(String(a.earned_at)))
    .slice(0, 4),
)

// ---- cycle 40: the avatar editor (opened from the hero, or with ?avatar=1 from the unlock toast) ----
const route = useRoute()
const editorOpen = ref(route.query.avatar === '1')
const editorEl = ref<HTMLElement | null>(null)
const editBtn = ref<HTMLButtonElement | null>(null)
watch(
  () => route.query.avatar,
  (v) => {
    if (v !== '1') return
    editorOpen.value = true
    nextTick(() => editorEl.value?.scrollIntoView?.({ block: 'start' }))
  },
)
function toggleEditor() {
  editorOpen.value = !editorOpen.value
  if (editorOpen.value) nextTick(() => editorEl.value?.scrollIntoView?.({ block: 'start', behavior: 'smooth' }))
  else nextTick(() => editBtn.value?.focus())
}

onMounted(() => {
  load()
  if (editorOpen.value) nextTick(() => editorEl.value?.scrollIntoView?.({ block: 'start' }))
  badges.load(true).catch(() => undefined)
})

// ---- privacy: show me on leaderboards ----
const showOnBoard = computed(() => auth.user?.show_on_leaderboard !== false)
const privacySaving = ref(false)
const privacyError = ref<unknown>(null)
const privacySaved = ref(false)
async function toggleLeaderboard(e: Event) {
  const want = (e.target as HTMLInputElement).checked
  const prev = auth.user
  if (!prev) return
  privacySaving.value = true
  privacyError.value = null
  privacySaved.value = false
  auth.setUser({ ...prev, show_on_leaderboard: want })
  try {
    const u = await api.updateMe({ show_on_leaderboard: want })
    auth.setUser({ ...u, show_on_leaderboard: u.show_on_leaderboard ?? want })
    privacySaved.value = true
  } catch (err) {
    auth.setUser(prev)
    ;(e.target as HTMLInputElement).checked = prev.show_on_leaderboard !== false
    privacyError.value = err
  } finally {
    privacySaving.value = false
  }
}

const shields = computed(() => shieldCount(auth.user))
const xp = computed(() => stats.value?.xp ?? auth.user?.xp ?? 0)
const prog = computed(() => levelProgress(xp.value))
const level = computed(() => stats.value?.level ?? auth.user?.level ?? prog.value.level)

const tiles = computed(() => {
  const s = stats.value
  if (!s) return []
  return [
    { key: 'streak', icon: '🔥', label: t('profile.streak'), value: t('common.days', s.streak_days) },
    { key: 'stars', icon: '★', label: t('profile.starsTotal'), value: String(s.stars_total) },
    { key: 'skills', icon: '✓', label: t('profile.skillsCompleted'), value: String(s.skills_completed) },
    { key: 'sessions', icon: '▶', label: t('profile.sessions'), value: String(s.sessions_played) },
    { key: 'accuracy', icon: '◎', label: t('profile.accuracy'), value: formatPercent(s.accuracy, locale.value) },
    { key: 'xp', icon: '⚡', label: t('profile.xp'), value: String(s.xp) },
  ]
})
</script>

<template>
  <div class="profile">
    <section v-if="auth.user" class="card hero">
      <Avatar class="hero-avatar" :avatar="auth.user.avatar" :seed="auth.user.id" size="lg" data-testid="profile-avatar" />
      <div class="who">
        <h1>{{ auth.user.username }}</h1>
        <p class="muted">
          {{ t('profile.memberSince', { date: formatDate(auth.user.created_at, locale) }) }}
          <span v-if="auth.user.is_admin" class="pill">{{ t('profile.admin') }}</span>
        </p>
        <button
          ref="editBtn"
          type="button"
          class="btn btn-ghost edit-avatar"
          :aria-expanded="editorOpen ? 'true' : 'false'"
          aria-controls="avatar-editor"
          data-testid="avatar-edit"
          @click="toggleEditor"
        >
          {{ editorOpen ? t('avatar.close') : t('avatar.edit') }}
        </button>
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

    <section v-if="auth.user && editorOpen" id="avatar-editor" ref="editorEl" class="card avatar-card" aria-labelledby="pav-title">
      <h2 id="pav-title">{{ t('avatar.title') }}</h2>
      <AvatarEditor />
    </section>

    <div v-if="loading && !stats" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <ErrorAlert v-else-if="error" :error="error" retry @retry="load" />

    <ul v-if="stats" class="tiles">
      <li v-for="tile in tiles" :key="tile.key" class="tile" :class="`tile-${tile.key}`">
        <span class="tile-icon" aria-hidden="true">{{ tile.icon }}</span>
        <span class="tile-value">{{ tile.value }}</span>
        <span class="tile-label">{{ tile.label }}</span>
        <!-- cycle 36: streak shields next to the streak -->
        <ShieldCount v-if="tile.key === 'streak'" :n="shields" class="tile-shields" />
      </li>
    </ul>

    <!-- cycle 36: this week's goal, shields and the last 8 weeks -->
    <WeeklyHistoryCard v-if="auth.user" />

    <section class="card badges-card" aria-labelledby="pb-title">
      <div class="badges-head">
        <h2 id="pb-title">{{ t('profile.badges') }}</h2>
        <RouterLink to="/badges" class="see-all">{{ t('profile.seeBadges') }}</RouterLink>
      </div>
      <p v-if="badges.loaded" class="muted badges-count">
        {{ t('profile.badgesEarned', { n: badges.earnedCount, total: badges.total }) }}
      </p>
      <ul v-if="recentBadges.length" class="recent">
        <li v-for="b in recentBadges" :key="b.key">
          <BadgeIcon :icon="b.icon" :badge-key="b.key" :category="b.category" :size="48" />
          <span class="sr-only">{{ l(b.title) }}</span>
        </li>
      </ul>
    </section>

    <section class="card privacy" aria-labelledby="pp-title">
      <h2 id="pp-title">{{ t('profile.privacyTitle') }}</h2>
      <label class="switch-row">
        <input
          type="checkbox"
          role="switch"
          class="switch"
          :checked="showOnBoard"
          :disabled="privacySaving"
          aria-describedby="pp-hint"
          @change="toggleLeaderboard"
        />
        <span class="switch-label">{{ t('profile.showOnLeaderboard') }}</span>
      </label>
      <p id="pp-hint" class="muted small">{{ t('profile.showOnLeaderboardHint') }}</p>
      <p v-if="privacySaved" class="saved" role="status">{{ t('profile.saved') }}</p>
      <ErrorAlert v-if="privacyError" :error="privacyError" />
    </section>

    <!-- cycle 33: join a class with a code, see / leave joined classes -->
    <ClassesCard v-if="auth.user" />

    <!-- cycle 41: keep an offline pack on this device -->
    <OfflineSettingsCard v-if="auth.user" />

    <section class="card appearance" aria-labelledby="pt-title" data-testid="appearance">
      <h2 id="pt-title">{{ t('profile.appearanceTitle') }}</h2>
      <ThemeSwitcher variant="radios" />
      <p class="muted small">{{ t('theme.hint') }}</p>
    </section>

    <section class="card suggest-card" aria-labelledby="ps-title">
      <h2 id="ps-title">{{ t('profile.suggestions') }}</h2>
      <p class="muted">{{ t('profile.suggestionsText') }}</p>
      <RouterLink to="/suggestions" class="btn btn-ghost suggest-link">💡 {{ t('profile.suggestionsLink') }}</RouterLink>
    </section>

    <!-- cycle 18: install the web app (hidden in the Android app and once installed) -->
    <InstallAppCard />

    <section v-if="!inApp" class="card suggest-card android-card" aria-labelledby="pa-title">
      <h2 id="pa-title">{{ t('profile.androidTitle') }}</h2>
      <p class="muted">{{ t('profile.androidText') }}</p>
      <AndroidAppLink variant="button" />
    </section>

    <!-- cycle 15: download / delete my data — never for the admin account -->
    <YourDataCard v-if="auth.user && !auth.isAdmin" />

    <p class="actions">
      <RouterLink to="/change-password" class="btn btn-ghost">{{ t('profile.changePassword') }}</RouterLink>
      <RouterLink to="/privacy" class="btn btn-ghost" data-testid="profile-privacy">{{ t('privacy.title') }}</RouterLink>
    </p>
  </div>
</template>

<style scoped>
.suggest-card {
  display: grid;
  gap: 0.6rem;
  justify-items: start;
}
.suggest-card h2 {
  margin: 0;
}
.profile {
  max-width: 760px;
  margin: 0 auto;
  display: grid;
  /* minmax(0, …): a card never grows past the screen because of a long word or a wide tile (cycle 32, 320px) */
  grid-template-columns: minmax(0, 1fr);
  gap: 1rem;
}
.hero {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  gap: 1rem;
  align-items: center;
}
.hero-avatar {
  box-shadow: 0 4px 0 var(--c-primary-shadow);
}
.edit-avatar {
  margin-top: 0.4rem;
  min-height: 44px;
  padding: 0.35rem 0.9rem;
  font-size: 0.95rem;
}
.avatar-card {
  scroll-margin-top: 5rem;
}
.avatar-card h2 {
  margin: 0 0 0.5rem;
}
.who {
  min-width: 0;
}
.who h1 {
  margin: 0;
  overflow-wrap: anywhere;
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
  color: var(--c-on-yellow);
  border-radius: 18px;
  padding: 0.4rem 0.9rem;
  box-shadow: 0 4px 0 var(--c-yellow-shadow);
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
  grid-template-columns: repeat(2, minmax(0, 1fr));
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
.tile-streak { background: var(--c-orange-soft); color: var(--c-orange-ink); }
.tile-stars { background: var(--c-yellow-soft); color: var(--c-yellow-ink); }
.tile-skills { background: var(--c-green-soft); color: var(--c-green-ink); }
.tile-sessions { background: var(--c-teal-soft); color: var(--c-teal-ink); }
.tile-accuracy { background: var(--c-pink-soft); color: var(--c-pink-ink); }
.tile-xp { background: var(--c-primary-soft); color: var(--c-primary-dark); }
.tile-icon {
  font-size: 1.4rem;
}
.tile-shields {
  align-self: flex-start;
  margin-top: 0.25rem;
}
.tile-value {
  font-size: 1.8rem;
  font-weight: 900;
  font-family: var(--font-num);
}
.tile-label {
  font-weight: 800;
  font-size: 0.92rem;
  overflow-wrap: anywhere;
}
.actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.75rem;
  margin: 0;
}
.badges-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 0.5rem;
  flex-wrap: wrap;
}
.badges-head h2,
.privacy h2,
.appearance h2 {
  margin: 0;
}
.see-all {
  min-height: 44px;
  display: inline-flex;
  align-items: center;
}
.badges-count {
  font-weight: 700;
}
.recent {
  list-style: none;
  margin: 0.5rem 0 0;
  padding: 0;
  display: flex;
  gap: 0.5rem;
  flex-wrap: wrap;
}
.switch-row {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  margin-top: 0.5rem;
  min-height: 44px;
  cursor: pointer;
  font-weight: 800;
}
.switch {
  appearance: none;
  flex: none;
  width: 52px;
  height: 30px;
  border-radius: 999px;
  background: var(--c-locked);
  position: relative;
  margin: 0;
  cursor: pointer;
  transition: background 0.2s ease;
}
.switch::after {
  content: '';
  position: absolute;
  top: 3px;
  left: 3px;
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background: #fff;
  box-shadow: 0 2px 4px rgba(var(--shadow-rgb), 0.25);
  transition: transform 0.2s ease;
}
.switch:checked {
  background: var(--c-green);
}
.switch:checked::after {
  transform: translateX(22px);
}
.switch:disabled {
  opacity: 0.6;
}
.switch:focus-visible {
  box-shadow: var(--focus);
}
.saved {
  color: var(--c-success);
  font-weight: 800;
  margin: 0.35rem 0 0;
}
@media (prefers-reduced-motion: reduce) {
  .switch,
  .switch::after {
    transition: none;
  }
}
/* Phones (cycle 40): the avatar and the level box share the first column, so the name gets the room */
@media (max-width: 480px) {
  .hero {
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-areas:
      'av who'
      'lvl who'
      'prog prog';
    gap: 0.6rem 1rem;
  }
  .hero-avatar {
    grid-area: av;
  }
  .who {
    grid-area: who;
    align-self: center;
  }
  .level-box {
    grid-area: lvl;
    align-self: start;
    flex-direction: row;
    align-items: baseline;
    justify-content: center;
    gap: 0.3rem;
    padding: 0.3rem 0.6rem;
  }
  .level-num {
    font-size: 1.4rem;
  }
  .lvl-progress {
    grid-area: prog;
  }
}
@media (min-width: 640px) {
  .tiles {
    grid-template-columns: repeat(3, 1fr);
  }
}
</style>
