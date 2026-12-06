import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api, ApiError } from '@/api/client'
import type { Locale, User } from '@/api/types'
import { applyLocale, clearExplicitLocale, currentLocale, hasExplicitLocale, isLocale, markExplicitLocale } from '@/i18n'

export const useAuthStore = defineStore('auth', () => {
  const user = ref<User | null>(null)
  const ready = ref(false)
  let initPromise: Promise<void> | null = null

  const isLoggedIn = computed(() => user.value !== null)
  const isAdmin = computed(() => !!user.value?.is_admin)
  const mustChangePassword = computed(() => !!user.value?.must_change_password)

  function setUser(u: User | null, adoptLocale = false) {
    user.value = u
    if (u && adoptLocale && isLocale(u.locale) && u.locale !== currentLocale()) applyLocale(u.locale)
  }

  /** Load the current session once (route guards await this). */
  function init(): Promise<void> {
    if (!initPromise) {
      initPromise = api
        .me()
        .then((u) => setUser(u, true))
        .catch(() => setUser(null))
        .finally(() => {
          ready.value = true
        })
    }
    return initPromise
  }

  async function refresh() {
    try {
      setUser(await api.me())
    } catch (e) {
      if (e instanceof ApiError && e.status === 401) setUser(null)
    }
  }

  /**
   * After logging in: a language picked by hand on this device before login is kept and saved to the
   * account (best effort); otherwise the account's language is adopted.
   */
  async function syncLocaleAfterLogin(u: User) {
    if (!hasExplicitLocale()) {
      setUser(u, true)
      return
    }
    setUser(u)
    // The API refuses PATCH /me until the password is changed; keep the flag and retry after that.
    if (u.must_change_password) return
    const l = currentLocale()
    if (u.locale !== l) {
      try {
        setUser(await api.updateMe({ locale: l }))
      } catch {
        return // keep the flag: retried on the next login
      }
    }
    clearExplicitLocale()
  }

  async function login(login: string, password: string) {
    await syncLocaleAfterLogin(await api.login({ login, password }))
  }

  async function register(email: string, username: string, password: string) {
    setUser(await api.register({ email, username, password, locale: currentLocale() }))
    clearExplicitLocale()
  }

  async function changePassword(current_password: string, new_password: string) {
    const u = await api.changePassword({ current_password, new_password })
    if (hasExplicitLocale()) await syncLocaleAfterLogin(u)
    else setUser(u)
  }

  async function logout() {
    try {
      await api.logout()
    } catch {
      /* clear locally anyway */
    }
    setUser(null)
  }

  /** Switch UI language; persist on the server when logged in (best effort). */
  async function setLocale(l: Locale) {
    applyLocale(l)
    if (!user.value || user.value.must_change_password) markExplicitLocale()
    if (user.value && !user.value.must_change_password && user.value.locale !== l) {
      try {
        setUser(await api.updateMe({ locale: l }))
      } catch {
        /* keep UI locale even if the server call fails */
      }
    }
  }

  /** Apply fresh XP/level numbers after a session without a round-trip. */
  function patchProgress(p: Partial<Pick<User, 'xp' | 'level' | 'streak_days'>>) {
    if (user.value) user.value = { ...user.value, ...p }
  }

  /** Keep the nav's incoming friend-request badge in sync after loading/answering requests. */
  function setIncomingFriendRequests(n: number) {
    if (user.value && user.value.incoming_friend_requests !== n) {
      user.value = { ...user.value, incoming_friend_requests: Math.max(0, n) }
    }
  }

  function markPasswordChangeRequired() {
    if (user.value) user.value = { ...user.value, must_change_password: true }
  }

  return {
    user,
    ready,
    isLoggedIn,
    isAdmin,
    mustChangePassword,
    init,
    refresh,
    login,
    register,
    changePassword,
    logout,
    setLocale,
    setUser,
    patchProgress,
    setIncomingFriendRequests,
    markPasswordChangeRequired,
  }
})
