<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import LangSwitcher from './LangSwitcher.vue'

const { t } = useI18n()
const auth = useAuthStore()
const curriculum = useCurriculumStore()
const router = useRouter()

async function logout() {
  await auth.logout()
  curriculum.invalidate()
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

      <nav v-if="auth.isLoggedIn && !auth.mustChangePassword" class="nav" :aria-label="t('nav.main')">
        <RouterLink to="/learn" class="nav-link">{{ t('nav.learn') }}</RouterLink>
        <RouterLink to="/profile" class="nav-link">{{ t('nav.profile') }}</RouterLink>
        <RouterLink v-if="auth.isAdmin" to="/claude" class="nav-link">{{ t('nav.claude') }}</RouterLink>
      </nav>

      <div class="right">
        <span v-if="auth.user && !auth.mustChangePassword" class="lvl" :title="`${auth.user.xp} XP`">
          <span aria-hidden="true">★</span> {{ t('nav.levelShort', { n: auth.user.level }) }}
        </span>
        <LangSwitcher />
        <button v-if="auth.isLoggedIn" type="button" class="hdr-btn" @click="logout">
          {{ t('nav.logout') }}
        </button>
        <template v-else>
          <RouterLink to="/login" class="hdr-btn">{{ t('nav.login') }}</RouterLink>
        </template>
      </div>
    </div>
  </header>
</template>

<style scoped>
.header {
  background: linear-gradient(120deg, var(--c-primary) 0%, #7a4cf5 55%, var(--c-pink) 130%);
  color: #fff;
  box-shadow: 0 3px 0 rgba(29, 22, 64, 0.15);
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
  color: #fff;
  text-decoration: none;
  font-weight: 900;
  font-size: 1.25rem;
  min-height: 44px;
}
.brand:focus-visible,
.nav-link:focus-visible,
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
.nav {
  display: flex;
  gap: 0.25rem;
  order: 3;
  width: 100%;
  justify-content: center;
}
.nav-link {
  color: #fff;
  text-decoration: none;
  font-weight: 800;
  padding: 0.45rem 0.9rem;
  border-radius: 999px;
  min-height: 44px;
  display: inline-flex;
  align-items: center;
}
.nav-link:hover {
  background: rgba(255, 255, 255, 0.15);
}
.nav-link.router-link-active {
  background: #fff;
  color: var(--c-primary-dark);
}
.right {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
.lvl {
  font-weight: 900;
  background: var(--c-yellow);
  color: var(--c-ink);
  border-radius: 999px;
  padding: 0.25rem 0.7rem;
  font-size: 0.9rem;
  white-space: nowrap;
}
.hdr-btn {
  border: 2px solid rgba(255, 255, 255, 0.6);
  background: transparent;
  color: #fff;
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
@media (max-width: 420px) {
  .brand-name {
    display: none;
  }
}
@media (min-width: 760px) {
  .nav {
    order: 0;
    width: auto;
    justify-content: flex-start;
  }
}
</style>
