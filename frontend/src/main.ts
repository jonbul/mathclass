import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import { router } from './router'
import { i18n, currentLocale, loadStartLocale } from './i18n'
import { onApiError } from './api/client'
import { useAuthStore } from './stores/auth'
import { initTheme } from './utils/theme'
import { watchReducedMotion } from './utils/motion'
import { initServiceWorker } from './pwa/register'
import { installRecovery, recoveryWanted } from './pwa/recovery'
import { listenForInstall } from './pwa/install'
import { installOffline } from './offline/boot'
import { listenForAppLinks } from './utils/appLinks'
import './styles/main.css'

// Only the language in use is downloaded (cycle 42); it is asked for first and mounting waits for it.
const texts = loadStartLocale()

initTheme()
watchReducedMotion()
// Before mounting: the browser may offer installation right away.
listenForInstall()

const app = createApp(App)
const pinia = createPinia()
app.use(pinia)
app.use(i18n)
app.use(router)
// Links tapped outside while the Android app is open (cycle 52).
listenForAppLinks(router)

// Global reactions to session problems reported by any API call.
onApiError((err, path) => {
  const auth = useAuthStore(pinia)
  if (err.code === 'unauthorized' && !path.startsWith('/auth/')) {
    if (auth.user) {
      auth.setUser(null)
      const current = router.currentRoute.value
      // (a Live Match room is also for guests, but this player had an account)
      if (current.meta.auth || current.name === 'live-room') router.replace({ name: 'login', query: { redirect: current.fullPath, expired: '1' } })
    }
  } else if (err.code === 'password_change_required') {
    auth.markPasswordChangeRequired()
    router.replace({ name: 'change-password' })
  }
})

texts.then(
  () => {
    document.documentElement.lang = currentLocale()
    app.mount('#app')
  },
  // No language file at all (connection lost, or a deploy, right after the page): get the page again.
  () => setTimeout(() => window.location.reload(), 5000),
)

// Offline practice (cycle 41): the pack, offline detection and the sync queue.
installOffline(pinia)

// Installable web app (cycle 18): cache the app files, offline page, update toast. Never /api.
void initServiceWorker()

// Deploys (cycle 31): chunk-load errors and version changes reload safely, never mid-answer.
if (recoveryWanted()) installRecovery(router, undefined, { watchVersion: import.meta.env.PROD })
