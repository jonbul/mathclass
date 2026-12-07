<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useAuthStore } from '@/stores/auth'

/**
 * Privacy note (cycle 15): short, friendly and true to what the app really does. Public page.
 * Keep it in sync with the code: the only cookie is the API's `mc_session`; the localStorage keys
 * are `mc_locale`, `mc_locale_explicit` (src/i18n), `mc_theme` (utils/theme, public/theme-init.js)
 * and `mathclass.exam.<id>` (utils/exam). The service worker cache (cycle 18, pwa/sw.js) holds only
 * the app's own files ("mathclass-<version>"), never /api answers.
 */
const { t } = useI18n()
const auth = useAuthStore()
</script>

<template>
  <article class="privacy-page card" aria-labelledby="pv-title">
    <h1 id="pv-title">{{ t('privacy.title') }}</h1>
    <p class="lead">{{ t('privacy.intro') }}</p>

    <section aria-labelledby="pv-store">
      <h2 id="pv-store">{{ t('privacy.storeTitle') }}</h2>
      <ul>
        <li>{{ t('privacy.storeAccount') }}</li>
        <li>{{ t('privacy.storeProgress') }}</li>
        <li>{{ t('privacy.storeSocial') }}</li>
        <li>{{ t('privacy.storeSettings') }}</li>
      </ul>
    </section>

    <section aria-labelledby="pv-not">
      <h2 id="pv-not">{{ t('privacy.notTitle') }}</h2>
      <ul>
        <li>{{ t('privacy.noAds') }}</li>
        <li>{{ t('privacy.noTracking') }}</li>
        <li>{{ t('privacy.noChat') }}</li>
        <li>{{ t('privacy.noEmail') }}</li>
      </ul>
    </section>

    <section aria-labelledby="pv-see">
      <h2 id="pv-see">{{ t('privacy.seeTitle') }}</h2>
      <ul>
        <li>{{ t('privacy.seeBoard') }}</li>
        <li>{{ t('privacy.seeFriends') }}</li>
        <li>{{ t('privacy.seeTeam') }}</li>
      </ul>
    </section>

    <section aria-labelledby="pv-device">
      <h2 id="pv-device">{{ t('privacy.deviceTitle') }}</h2>
      <ul>
        <li>{{ t('privacy.cookie') }}</li>
        <li>{{ t('privacy.local') }}</li>
        <li data-testid="privacy-sw">{{ t('privacy.swCache') }}</li>
        <li>{{ t('privacy.server') }}</li>
      </ul>
    </section>

    <section aria-labelledby="pv-control">
      <h2 id="pv-control">{{ t('privacy.controlTitle') }}</h2>
      <p>{{ t('privacy.controlText') }}</p>
      <p class="go">
        <RouterLink v-if="auth.isLoggedIn && !auth.isAdmin" to="/profile#your-data" class="btn btn-ghost" data-testid="privacy-profile-link">
          {{ t('privacy.toProfile') }}
        </RouterLink>
        <RouterLink v-else-if="!auth.isLoggedIn" to="/login" class="btn btn-ghost" data-testid="privacy-login-link">
          {{ t('nav.login') }}
        </RouterLink>
      </p>
    </section>
  </article>
</template>

<style scoped>
.privacy-page {
  max-width: 720px;
  margin: 0 auto;
  overflow-wrap: anywhere;
}
h1 {
  margin-top: 0;
}
h2 {
  font-size: 1.2rem;
  margin: 1.4rem 0 0.4rem;
}
.lead {
  font-size: 1.08rem;
  font-weight: 700;
}
ul {
  margin: 0;
  padding-left: 1.3rem;
  display: grid;
  gap: 0.35rem;
}
.go:empty {
  display: none;
}
</style>
