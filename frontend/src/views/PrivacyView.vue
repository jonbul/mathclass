<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useAuthStore } from '@/stores/auth'

/**
 * Privacy note (cycle 15): short, friendly and true to what the app really does. Public page.
 * Keep it in sync with the code: the only cookies are the API's `mc_session` and, for who plays a
 * live match without an account (cycle 52), `mc_guest` (4 hours, one per room, sent only to it); a guest
 * leaves nothing else, neither here nor in the database. (sessionStorage, gone with the tab, only has
 * vue-router's scroll positions and the time of an automatic reload, pwa/recovery.ts.) The localStorage keys
 * are `mc_locale`, `mc_locale_explicit` (src/i18n), `mc_theme` (utils/theme, public/theme-init.js)
 * and `mathclass.exam.<id>` (utils/exam). The service worker cache (cycle 18, pwa/sw.js) holds only
 * the app's own files ("mathclass-<version>"), never /api answers. Cycle 41 (offline practice):
 * IndexedDB `mathclass-offline` (src/offline/db.ts: the pack, queued answers, saved lessons and a
 * small user snapshot, wiped on logout) and localStorage `mc_offline_pack` (the switch) and
 * `mc_offline_sync_lease` (the cross-tab sync lock, offline/queue.ts) and `mc_logout_pending`
 * (a logout made with no connection, stores/auth.ts).
 */
const { t } = useI18n()
const auth = useAuthStore()

/** Who answers for the data (cycle 57, GDPR article 13). */
const OWNER = 'Jon Ander Echeverría'
const CONTACT = 'jonander.echeverria@gmail.com'
</script>

<template>
  <article class="privacy-page card" aria-labelledby="pv-title">
    <h1 id="pv-title">{{ t('privacy.title') }}</h1>
    <p class="lead">{{ t('privacy.intro') }}</p>

    <section aria-labelledby="pv-who" data-testid="privacy-who">
      <h2 id="pv-who">{{ t('gdpr.whoTitle') }}</h2>
      <p>{{ t('gdpr.who', { name: OWNER }) }}</p>
      <p>{{ t('gdpr.write') }} <a :href="`mailto:${CONTACT}`">{{ CONTACT }}</a></p>
    </section>

    <section aria-labelledby="pv-store">
      <h2 id="pv-store">{{ t('privacy.storeTitle') }}</h2>
      <ul>
        <li>{{ t('privacy.storeAccount') }}</li>
        <li data-testid="privacy-age-store">{{ t('gdpr.storeAge') }}</li>
        <li>{{ t('privacy.storeProgress') }}</li>
        <li>{{ t('privacy.storeSocial') }}</li>
        <li data-testid="privacy-classes-store">{{ t('classes.privacyStore') }}</li>
        <li>{{ t('privacy.storeSettings') }}</li>
        <li data-testid="privacy-guest-store">{{ t('privacy.storeGuests') }}</li>
      </ul>
    </section>

    <section aria-labelledby="pv-why" data-testid="privacy-why">
      <h2 id="pv-why">{{ t('gdpr.whyTitle') }}</h2>
      <ul>
        <li>{{ t('gdpr.whyAccount') }}</li>
        <li>{{ t('gdpr.whyParent') }}</li>
        <li>{{ t('gdpr.whySafety') }}</li>
      </ul>
      <p>{{ t('gdpr.whyNeeded') }}</p>
    </section>

    <section aria-labelledby="pv-keep" data-testid="privacy-keep">
      <h2 id="pv-keep">{{ t('gdpr.keepTitle') }}</h2>
      <ul>
        <li>{{ t('gdpr.keepAccount') }}</li>
        <li>{{ t('gdpr.keepBackups') }}</li>
        <li>{{ t('gdpr.keepLogs') }}</li>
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
        <li data-testid="privacy-live-see">{{ t('privacy.seeLive') }}</li>
        <li data-testid="privacy-guest-see">{{ t('privacy.seeLiveGuests') }}</li>
        <li data-testid="privacy-classes-see">{{ t('classes.privacySee') }}</li>
        <li>{{ t('privacy.seeTeam') }}</li>
      </ul>
    </section>

    <section aria-labelledby="pv-share">
      <h2 id="pv-share">{{ t('gdpr.shareTitle') }}</h2>
      <p>{{ t('gdpr.share') }}</p>
    </section>

    <section aria-labelledby="pv-device">
      <h2 id="pv-device">{{ t('privacy.deviceTitle') }}</h2>
      <ul>
        <li>{{ t('privacy.cookie') }}</li>
        <li data-testid="privacy-guest-cookie">{{ t('privacy.cookieGuest') }}</li>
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

    <section aria-labelledby="pv-rights" data-testid="privacy-rights">
      <h2 id="pv-rights">{{ t('gdpr.rightsTitle') }}</h2>
      <p>{{ t('gdpr.rights') }}</p>
      <p>{{ t('gdpr.parents') }}</p>
      <p>{{ t('gdpr.complain') }} <a href="https://www.aepd.es" target="_blank" rel="noopener noreferrer">www.aepd.es</a></p>
    </section>

    <!-- Accessibility statement (cycle 20): short, true to what the app does. -->
    <section id="accessibility" aria-labelledby="pv-a11y" data-testid="a11y-statement">
      <h2 id="pv-a11y">{{ t('privacy.a11yTitle') }}</h2>
      <p>{{ t('privacy.a11yIntro') }}</p>
      <ul>
        <li>{{ t('privacy.a11yKeyboard') }}</li>
        <li>{{ t('privacy.a11yReader') }}</li>
        <li>{{ t('privacy.a11yMotion') }}</li>
        <li>{{ t('privacy.a11yZoom') }}</li>
      </ul>
      <p class="a11y-contact">
        <template v-if="auth.isLoggedIn"><RouterLink to="/suggestions">{{ t('privacy.a11yContact') }}</RouterLink></template>
        <template v-else>{{ t('privacy.a11yContact') }}</template>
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
.a11y-contact {
  margin-top: 0.75rem;
}
.go:empty {
  display: none;
}
</style>
