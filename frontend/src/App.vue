<script setup lang="ts">
import { computed } from 'vue'
import { useAuthStore } from '@/stores/auth'
import AppHeader from '@/components/AppHeader.vue'
import AppFooter from '@/components/AppFooter.vue'
import MoveAppNotice from '@/components/MoveAppNotice.vue'
import UpdateToast from '@/components/UpdateToast.vue'
import CosmeticToast from '@/components/CosmeticToast.vue'
import OfflineSyncToast from '@/components/OfflineSyncToast.vue'
import LangToast from '@/components/LangToast.vue'
import LiveAnnouncer from '@/components/LiveAnnouncer.vue'

const auth = useAuthStore()
/** Room for the bottom tab bar (shown on small screens when logged in). */
const tabbar = computed(() => auth.isLoggedIn && !auth.mustChangePassword && !auth.needsAge)
</script>

<template>
  <a class="skip-link" href="#main">{{ $t('nav.skip') }}</a>
  <AppHeader />
  <main id="main" class="app-main" tabindex="-1">
    <MoveAppNotice />
    <RouterView v-slot="{ Component, route }">
      <Transition name="page" mode="out-in">
        <component :is="Component" :key="route.path" />
      </Transition>
    </RouterView>
  </main>
  <AppFooter :class="{ 'with-tabbar': tabbar }" />
  <UpdateToast />
  <CosmeticToast />
  <OfflineSyncToast />
  <LangToast />
  <LiveAnnouncer />
</template>
