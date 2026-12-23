import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import { router } from './router'
import { i18n, currentLocale } from './i18n'
import { onApiError } from './api/client'
import { useAuthStore } from './stores/auth'
import { initTheme } from './utils/theme'
import { watchReducedMotion } from './utils/motion'
import { initServiceWorker } from './pwa/register'
import { installRecovery, recoveryWanted } from './pwa/recovery'
import { listenForInstall } from './pwa/install'
import { installOffline } from './offline/boot'
import './styles/main.css'

initTheme()
watchReducedMotion()
// Before mounting: the browser may offer installation right away.
listenForInstall()

const app = createApp(App)
const pinia = createPinia()
app.use(pinia)
app.use(i18n)
app.use(router)

document.documentElement.lang = currentLocale()

// Global reactions to session problems reported by any API call.
onApiError((err, path) => {
  const auth = useAuthStore(pinia)
  if (err.code === 'unauthorized' && !path.startsWith('/auth/')) {
    if (auth.user) {
      auth.setUser(null)
      const current = router.currentRoute.value
      if (current.meta.auth) router.replace({ name: 'login', query: { redirect: current.fullPath, expired: '1' } })
    }
  } else if (err.code === 'password_change_required') {
    auth.markPasswordChangeRequired()
    router.replace({ name: 'change-password' })
  }
})

app.mount('#app')

// Offline practice (cycle 41): the pack, offline detection and the sync queue.
installOffline(pinia)

// Installable web app (cycle 18): cache the app files, offline page, update toast. Never /api.
void initServiceWorker()

// Deploys (cycle 31): chunk-load errors and version changes reload safely, never mid-answer.
if (recoveryWanted()) installRecovery(router, undefined, { watchVersion: import.meta.env.PROD })
