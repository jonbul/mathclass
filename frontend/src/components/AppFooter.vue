<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import { useAuthStore } from '@/stores/auth'
import AndroidAppLink from './AndroidAppLink.vue'
import { isNativeApp } from '@/utils/native'

const { t } = useI18n()
const version = ref<string | null>(null)
const auth = useAuthStore()
const inApp = isNativeApp()

onMounted(async () => {
  try {
    version.value = (await api.health()).version
  } catch {
    version.value = null
  }
})
</script>

<template>
  <footer class="footer">
    <p>{{ t('footer.tagline') }}</p>
    <p v-if="auth.isLoggedIn && !auth.mustChangePassword">
      <RouterLink to="/suggestions" class="suggest">{{ t('footer.suggestions') }}</RouterLink>
    </p>
    <p><RouterLink to="/privacy" class="suggest" data-testid="footer-privacy">{{ t('footer.privacy') }}</RouterLink></p>
    <p v-if="!inApp"><AndroidAppLink variant="footer" /></p>
    <p class="ver">{{ version ? t('footer.version', { version }) : ' ' }}</p>
  </footer>
</template>

<style scoped>
.footer {
  text-align: center;
  padding: 1.25rem 1rem calc(1.25rem + env(safe-area-inset-bottom));
  color: var(--c-ink-soft);
  font-size: 0.9rem;
  border-top: 2px solid var(--c-line);
  background: color-mix(in srgb, var(--c-card) 70%, transparent);
}
/* Leave room for the fixed bottom tab bar (AppHeader) on small screens. */
@media (max-width: 759px) {
  .footer.with-tabbar {
    padding-bottom: calc(1.25rem + 64px + env(safe-area-inset-bottom));
  }
}
.footer p {
  margin: 0.15rem 0;
}
.suggest {
  display: inline-flex;
  align-items: center;
  min-height: 44px;
  padding: 0 0.5rem;
  font-weight: 800;
  color: var(--c-primary-dark);
}
.ver {
  font-weight: 800;
  font-family: var(--font-num);
}
</style>
