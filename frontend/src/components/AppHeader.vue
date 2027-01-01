<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import { useBadgesStore } from '@/stores/badges'
import { useOfflineStore } from '@/stores/offline'
import ConfirmDialog from './ConfirmDialog.vue'
import LangSwitcher from './LangSwitcher.vue'
import ThemeSwitcher from './ThemeSwitcher.vue'
import Avatar from './Avatar.vue'
import { dailyPending } from '@/utils/daily'

const { t } = useI18n()
const auth = useAuthStore()
const curriculum = useCurriculumStore()
const badges = useBadgesStore()
const offline = useOfflineStore()
const router = useRouter()
const route = useRoute()
/** During a practice session or a live match the keypad needs the room: no bottom tab bar on phones. */
const inPractice = computed(() => route.name === 'practice' || route.name === 'live-room')

const showNav = computed(() => auth.isLoggedIn && !auth.mustChangePassword && !auth.needsAge)

type NavItem = { to: string; key: string; icon: 'map' | 'podium' | 'friends' | 'person' | 'spark' | 'board' }
/**
 * At most 5 entries so the phone tab bar fits at 390px (6 only for an admin who is also a teacher;
 * the labels then ellipsize at 320px). Badges live inside Profile (its card links
 * to /badges, and the Profile tab stays highlighted there).
 */
const items = computed<NavItem[]>(() => [
  { to: '/learn', key: 'learn', icon: 'map' },
  { to: '/leaderboard', key: 'leaderboard', icon: 'podium' },
  { to: '/friends', key: 'friends', icon: 'friends' },
  // cycle 33: "My classes", only for teachers
  ...(auth.isTeacher ? [{ to: '/classes', key: 'classes', icon: 'board' } as NavItem] : []),
  { to: '/profile', key: 'profile', icon: 'person' },
  ...(auth.isAdmin ? [{ to: '/claude', key: 'claude', icon: 'spark' } as NavItem] : []),
])
/** Pending friend requests received (badge on the Friends tab). */
const incoming = computed(() => Math.max(0, auth.user?.incoming_friend_requests ?? 0))
/** Duels waiting for the user: a challenge to answer, a duel to play or resume (cycle 12). */
const duelsWaiting = computed(() => Math.max(0, auth.user?.duels_waiting ?? 0))
/** The Friends tab badge counts both. */
const friendsBadge = computed(() => incoming.value + duelsWaiting.value)
/** Today's daily challenge is not done yet: a dot on the Learn tab (cycle 14). */
const dailyDot = computed(() => dailyPending(auth.user))
const activeExtra = (key: string) =>
  (key === 'profile' && route.name === 'badges') ||
  (key === 'friends' && ['duels', 'duel', 'live', 'live-room'].includes(String(route.name))) ||
  (key === 'learn' && (route.name === 'daily' || route.name === 'learn-world')) ||
  (key === 'classes' && route.name === 'class')

// Keep the incoming-requests badge fresh: re-read the session when the tab becomes visible again
// (at most once a minute).
let lastRefresh = Date.now()
function onVisible() {
  if (document.visibilityState !== 'visible' || !showNav.value) return
  if (Date.now() - lastRefresh < 60_000) return
  lastRefresh = Date.now()
  auth.refresh().catch(() => undefined)
}
onMounted(() => document.addEventListener('visibilitychange', onVisible))
onBeforeUnmount(() => document.removeEventListener('visibilitychange', onVisible))

// The badges store (Profile, /badges, results): loaded once per login, reset on logout or user change.
watch(
  () => (showNav.value ? auth.user?.id : null),
  (id, old) => {
    if (id == null) {
      if (old != null) badges.reset()
      return
    }
    if (old != null && old !== id) badges.reset()
    badges.load().catch(() => undefined)
  },
  { immediate: true },
)

/** Offline sessions that could not be sent: the player decides before the wipe. */
const unsent = ref(0)
const askLogout = ref(false)
let loggingOut = false

async function logout() {
  if (loggingOut) return
  loggingOut = true
  try {
    const n = await offline.unsentAfterSync().catch(() => 0)
    if (n > 0) {
      unsent.value = n
      askLogout.value = true
    } else await finishLogout()
  } finally {
    loggingOut = false
  }
}
async function finishLogout() {
  askLogout.value = false
  await auth.logout()
  curriculum.invalidate()
  badges.reset()
  router.push({ name: 'home' })
}
</script>

<template>
  <header class="header">
    <div class="header-inner">
      <RouterLink :to="auth.isLoggedIn ? '/learn' : '/'" class="brand">
        <span class="logo" aria-hidden="true">
          <svg viewBox="0 0 40 40" width="36" height="36">
            <rect x="2" y="2" width="36" height="36" rx="11" fill="#ffc61a" />
            <path d="M12 20h16M20 12v16" stroke="#1d1640" stroke-width="5" stroke-linecap="round" />
          </svg>
        </span>
        <span class="brand-name">{{ t('app.name') }}</span>
      </RouterLink>

      <nav v-if="showNav" class="nav" :class="{ 'in-practice': inPractice }" :aria-label="t('nav.main')">
        <RouterLink
          v-for="it in items"
          :key="it.key"
          :to="it.to"
          class="nav-link"
          :class="{ 'router-link-active': activeExtra(it.key) }"
          :data-nav="it.key"
        >
          <svg class="nav-icon" viewBox="0 0 24 24" width="22" height="22" aria-hidden="true" focusable="false">
            <g fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
              <path v-if="it.icon === 'map'" d="M9 4 3 6.5v13.5l6-2.5 6 2.5 6-2.5V4l-6 2.5zM9 4v13.5M15 6.5V20" />
              <path v-else-if="it.icon === 'podium'" d="M9 20V9h6v11M3 20v-7h6M15 20v-5h6v5M2 20h20M12 3.5l.9 1.8 2 .3-1.4 1.4.3 2-1.8-.9-1.8.9.3-2-1.4-1.4 2-.3z" />
              <path v-else-if="it.icon === 'friends'" d="M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM2.5 20a6.5 6.5 0 0 1 13 0M16 4.3a3.5 3.5 0 0 1 0 6.4M18 14.2a6.5 6.5 0 0 1 3.5 5.8" />
              <path v-else-if="it.icon === 'board'" d="M3 4h18v12H3zM8 20l4-4 4 4M7 9h6M7 12h4M16 8.5l1.5 1.5L20 7.5" />
              <path v-else-if="it.icon === 'person'" d="M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21a8 8 0 0 1 16 0" />
              <path v-else d="M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5 18 18M18 6l-2.5 2.5M8.5 15.5 6 18" />
            </g>
          </svg>
          <span class="nav-text">{{ it.key === 'classes' ? t('classes.navLabel') : t(`nav.${it.key}`) }}</span>
          <span v-if="it.key === 'learn' && dailyDot" class="nav-dot" data-testid="daily-dot">
            <span class="sr-only">{{ t('nav.dailyPending') }}</span>
          </span>
          <span v-if="it.key === 'friends' && friendsBadge > 0" class="nav-count" data-testid="friend-requests-badge">
            <span aria-hidden="true">{{ friendsBadge > 99 ? '99+' : friendsBadge }}</span>
            <span v-if="incoming > 0" class="sr-only">{{ t('nav.friendRequests', { n: incoming }, incoming) }}</span>
            <span v-if="duelsWaiting > 0" class="sr-only" data-testid="duels-badge-sr">{{ t('nav.duelsWaiting', { n: duelsWaiting }, duelsWaiting) }}</span>
          </span>
        </RouterLink>
      </nav>

      <div class="right">
        <!-- cycle 40: the player's avatar + level, a link to the Profile -->
        <RouterLink
          v-if="auth.user && !auth.mustChangePassword"
          to="/profile"
          class="me-link"
          :aria-label="`${t('avatar.profileLink')}: ${auth.user.username}, ${t('nav.levelShort', { n: auth.user.level })}`"
          data-testid="header-avatar"
        >
          <Avatar :avatar="auth.user.avatar" :seed="auth.user.id" size="sm" class="me-avatar" />
          <span class="lvl" aria-hidden="true" :title="`${auth.user.xp} XP`"><span>★</span> {{ t('nav.levelShort', { n: auth.user.level }) }}</span>
        </RouterLink>
        <ThemeSwitcher />
        <LangSwitcher />
        <button v-if="auth.isLoggedIn" type="button" class="hdr-btn hdr-logout" data-testid="logout" @click="logout">
          <svg class="hdr-icon" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
            <path d="M10 4H5v16h5M15 8l4 4-4 4M19 12H9" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
          <span class="hdr-label">{{ t('nav.logout') }}</span>
        </button>
        <template v-else>
          <RouterLink to="/login" class="hdr-btn">{{ t('nav.login') }}</RouterLink>
        </template>
      </div>
    </div>
    <!-- only once it is needed: views have dialogs of their own -->
    <ConfirmDialog
      v-if="unsent"
      :open="askLogout"
      :title="t('offline.logoutTitle')"
      :message="t('offline.logoutWarning', { n: unsent }, unsent)"
      :cancel-label="t('offline.logoutStay')"
      :confirm-label="t('offline.logoutAnyway')"
      danger
      data-testid="logout-dialog"
      @cancel="askLogout = false"
      @confirm="finishLogout"
    />
  </header>
</template>

<style scoped>
.header {
  background: linear-gradient(120deg, var(--c-header-a) 0%, var(--c-header-b) 55%, var(--c-header-c) 130%);
  color: var(--c-on-header);
  box-shadow: 0 3px 0 rgba(var(--shadow-rgb), 0.15);
  position: sticky;
  top: 0;
  z-index: 20;
  padding-top: env(safe-area-inset-top);
}
.header-inner {
  max-width: 1080px;
  margin: 0 auto;
  padding: 0.5rem 1rem;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 1rem;
}
.brand {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  color: var(--c-on-header);
  text-decoration: none;
  font-weight: 900;
  font-size: 1.25rem;
  min-height: 44px;
}
.nav-link:focus-visible {
  box-shadow: var(--focus);
}
.brand:focus-visible,
.hdr-btn:focus-visible {
  box-shadow: 0 0 0 3px var(--c-yellow);
}
.logo {
  display: inline-flex;
  transition: transform 0.2s ease;
}
.brand:hover .logo {
  transform: rotate(-10deg) scale(1.08);
}
/* Phones/tablets: a bottom tab bar (icons + short labels); desktop: pills in the header. */
.nav {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 30;
  display: flex;
  justify-content: space-around;
  background: var(--c-nav-bg);
  border-top: 2px solid var(--c-line);
  box-shadow: 0 -4px 16px rgba(var(--shadow-rgb), 0.08);
  padding: 0.2rem 0.25rem calc(0.2rem + env(safe-area-inset-bottom));
}
.nav-link {
  position: relative;
  flex: 1 1 0;
  min-width: 0;
  min-height: 52px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.1rem;
  color: var(--c-muted);
  text-decoration: none;
  font-weight: 800;
  font-size: 0.72rem;
  line-height: 1.1;
  border-radius: 14px;
  padding: 0.2rem 0.15rem;
}
.nav-text {
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.nav-icon {
  flex: none;
}
.nav-link.router-link-active {
  color: var(--c-primary-dark);
  background: var(--c-primary-soft);
}
.nav-count {
  position: absolute;
  top: 0.15rem;
  left: calc(50% + 6px);
  min-width: 1.15rem;
  height: 1.15rem;
  padding: 0 0.3rem;
  border-radius: 999px;
  background: #d81b60;
  color: #fff;
  font-size: 0.68rem;
  font-weight: 900;
  font-family: var(--font-num);
  display: inline-grid;
  place-items: center;
  line-height: 1;
}
.nav-dot {
  position: absolute;
  top: 0.3rem;
  left: calc(50% + 7px);
  width: 0.7rem;
  height: 0.7rem;
  border-radius: 50%;
  background: #ff8a1f;
  box-shadow: 0 0 0 2px var(--c-nav-bg);
  animation: nav-dot-pulse 2s ease-in-out infinite;
}
@keyframes nav-dot-pulse {
  0%,
  100% {
    transform: scale(1);
  }
  50% {
    transform: scale(1.25);
  }
}
.right {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
.me-link {
  display: inline-flex;
  align-items: center;
  min-height: 44px;
  border-radius: 999px;
  text-decoration: none;
  color: inherit;
}
.me-link:focus-visible {
  box-shadow: 0 0 0 3px var(--c-yellow);
}
.me-avatar {
  position: relative;
  z-index: 1;
  box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.85);
}
.me-link .lvl {
  margin-left: -10px;
  padding-left: 0.95rem;
}
.me-link:hover .lvl {
  filter: brightness(1.05);
}
.lvl {
  font-weight: 900;
  background: var(--c-yellow);
  color: var(--c-on-yellow);
  border-radius: 999px;
  padding: 0.25rem 0.7rem;
  font-size: 0.9rem;
  white-space: nowrap;
}
.hdr-btn {
  border: 2px solid rgba(255, 255, 255, 0.6);
  background: transparent;
  color: var(--c-on-header);
  font: inherit;
  font-weight: 800;
  font-size: 0.92rem;
  border-radius: 999px;
  padding: 0.35rem 0.85rem;
  min-height: 44px;
  display: inline-flex;
  align-items: center;
  cursor: pointer;
  text-decoration: none;
  white-space: nowrap;
}
.hdr-btn:hover {
  background: rgba(255, 255, 255, 0.15);
}
.hdr-icon {
  display: none;
}
/* 320 px (cycle 32): the header row (level, theme, language, log out) is 339px wide: log out is an icon,
   still named "Log out" for screen readers */
@media (max-width: 380px) {
  .right {
    gap: 0.4rem;
  }
  .hdr-logout {
    width: 44px;
    padding: 0;
    justify-content: center;
  }
  .hdr-logout .hdr-icon {
    display: block;
  }
  .hdr-logout .hdr-label {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
  }
}
@media (max-width: 420px) {
  /* hidden on phones but still the link's name (cycle 20) */
  .brand-name {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
  }
}
@media (max-width: 759px) {
  .nav.in-practice {
    display: none;
  }
}
@media (min-width: 760px) {
  .nav {
    position: static;
    background: transparent;
    border: 0;
    box-shadow: none;
    padding: 0;
    gap: 0.25rem;
    justify-content: flex-start;
  }
  .nav-link {
    flex: none;
    flex-direction: row;
    gap: 0.35rem;
    min-height: 44px;
    color: var(--c-on-header);
    font-size: 1rem;
    padding: 0.45rem 0.8rem;
    border-radius: 999px;
  }
  .nav-icon {
    width: 18px;
    height: 18px;
  }
  .nav-link:hover {
    background: rgba(255, 255, 255, 0.15);
  }
  .nav-link:focus-visible {
    box-shadow: 0 0 0 3px var(--c-yellow);
  }
  .nav-link.router-link-active {
    background: #fff;
    color: #4027c9;
  }
  .nav-count {
    position: static;
  }
  .nav-dot {
    position: static;
    flex: none;
    width: 0.6rem;
    height: 0.6rem;
    box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.85);
  }
}
@media (min-width: 760px) and (max-width: 1000px) {
  .nav-link .nav-icon {
    display: none;
  }
}

/* Short screens (cycle 31): the two-row header would eat a third of the height — it scrolls away. */
@media (max-height: 640px) {
  .header {
    position: static;
  }
}
</style>
