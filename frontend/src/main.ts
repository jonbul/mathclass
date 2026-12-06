import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import { router } from './router'
import { i18n, currentLocale } from './i18n'
import { onApiError } from './api/client'
import { useAuthStore } from './stores/auth'
import { initTheme } from './utils/theme'
import './styles/main.css'

initTheme()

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
