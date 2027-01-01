import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api, ApiError } from '@/api/client'
import type { AgeAnswer, LearnViewPref, Locale, User, WeeklyFinishFields, WeeklyGoal } from '@/api/types'
import { celebrationFor, weeklyPatch, type GoalCelebration } from '@/utils/weeklyGoal'
import { forgetAllExams } from '@/utils/exam'
import { applyTheme, isThemePref, themePref, type ThemePref } from '@/utils/theme'
import { readUserSnapshot } from '@/offline/snapshot'
import { useOfflineStore } from './offline'
import {
  applyLocale,
  clearExplicitLocale,
  currentLocale,
  hasExplicitLocale,
  isLocale,
  isLocaleLoaded,
  markExplicitLocale,
  switchLocale,
} from '@/i18n'

/** A login never waits longer than this for the account's language file (cycle 42); it applies when it arrives. */
const LANGUAGE_WAIT_MS = 5000

/**
 * Cycle 41: a logout the server never heard about (no connection). The session cookie is HttpOnly, so
 * only the server can end it: until it has, this device must not sign the old player back in.
 */
export const LOGOUT_PENDING_KEY = 'mc_logout_pending'

function logoutPending(): boolean {
  try {
    return localStorage.getItem(LOGOUT_PENDING_KEY) === '1'
  } catch {
    return false
  }
}

function setLogoutPending(on: boolean) {
  try {
    if (on) localStorage.setItem(LOGOUT_PENDING_KEY, '1')
    else localStorage.removeItem(LOGOUT_PENDING_KEY)
  } catch {
    /* storage blocked: nothing to remember it with */
  }
}

export const useAuthStore = defineStore('auth', () => {
  const user = ref<User | null>(null)
  const ready = ref(false)
  /** Cycle 41: the app opened with no connection and uses the user saved on this device. */
  const offlineSession = ref(false)
  let initPromise: Promise<void> | null = null

  const isLoggedIn = computed(() => user.value !== null)
  const isAdmin = computed(() => !!user.value?.is_admin)
  const isTeacher = computed(() => !!user.value?.is_teacher)
  const mustChangePassword = computed(() => !!user.value?.must_change_password)
  /** Still to say whether they are 14 or older (cycle 57): the app asks before anything else. */
  const needsAge = computed(() => !!user.value?.needs_age)

  function setUser(u: User | null, adoptTheme = false) {
    user.value = u
    if (u && adoptTheme && isThemePref(u.theme) && u.theme !== themePref.value) applyTheme(u.theme)
  }

  /**
   * Session restore and login: take the account's language and colour theme. The theme always comes
   * from the account when it has one (account wins on login); the language follows the cycle-5 rule
   * below (a language picked by hand before logging in is kept). The language comes first (its file
   * may have to be downloaded), so the next screen opens in it.
   */
  async function adoptUser(u: User, adoptTheme = true) {
    if (isLocale(u.locale) && u.locale !== currentLocale()) {
      if (isLocaleLoaded(u.locale)) applyLocale(u.locale)
      else await Promise.race([switchLocale(u.locale), new Promise((r) => setTimeout(r, LANGUAGE_WAIT_MS))])
    }
    setUser(u, adoptTheme)
  }

  /** End the session on the server; if that fails, remember it so it is finished later. */
  async function endServerSession() {
    try {
      await api.logout()
      setLogoutPending(false)
    } catch (e) {
      // 401: there is no session left to end
      setLogoutPending(!(e instanceof ApiError && e.status === 401))
    }
  }

  /** Load the current session once (route guards await this). */
  function init(): Promise<void> {
    if (!initPromise && logoutPending()) {
      // finish the offline logout instead of restoring that session
      initPromise = endServerSession().finally(() => {
        ready.value = true
      })
    }
    if (!initPromise) {
      initPromise = api
        .me()
        .then((u) => adoptUser(u))
        .catch(async (e) => {
          // no connection at all (not a 401): open with the saved user for offline practice
          const snap = e instanceof ApiError && e.code === 'network' ? await readUserSnapshot() : null
          offlineSession.value = !!snap
          setUser(snap)
        })
        .finally(() => {
          ready.value = true
        })
    }
    return initPromise
  }

  async function refresh() {
    if (logoutPending()) {
      await endServerSession()
      return
    }
    try {
      setUser(await api.me())
      offlineSession.value = false
    } catch (e) {
      if (e instanceof ApiError && e.status === 401) setUser(null)
    }
  }

  /**
   * After logging in: a language picked by hand on this device before login is kept and saved to the
   * account (best effort); otherwise the account's language is adopted.
   */
  async function syncLocaleAfterLogin(u: User, adoptTheme = true) {
    if (!hasExplicitLocale()) {
      await adoptUser(u, adoptTheme)
      return
    }
    setUser(u, adoptTheme)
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
    const u = await api.login({ login, password })
    setLogoutPending(false) // the new session replaced the old cookie
    await syncLocaleAfterLogin(u)
  }

  async function register(email: string, username: string, password: string, age: AgeAnswer) {
    setUser(await api.register({ email, username, password, age, locale: currentLocale() }))
    setLogoutPending(false)
    clearExplicitLocale()
    // A new account starts at `system`: keep the theme already chosen on this device.
    const t = themePref.value
    if (user.value && t !== 'system' && user.value.theme !== t) {
      try {
        setUser(await api.updateMe({ theme: t }))
      } catch {
        /* best effort */
      }
    }
  }

  async function changePassword(current_password: string, new_password: string) {
    const u = await api.changePassword({ current_password, new_password })
    if (hasExplicitLocale()) await syncLocaleAfterLogin(u, false)
    else setUser(u)
  }

  async function logout() {
    // cycle 41: send unsynced offline results first, then wipe the pack from this device
    try {
      await useOfflineStore().forget({ trySync: true })
    } catch {
      /* never blocks the logout */
    }
    await endServerSession() // cleared locally either way
    setUser(null)
  }

  /**
   * After DELETE /me (cycle 15): the server already removed every session and cleared the cookie,
   * so only forget the user here, plus any exam kept on this device. Language/theme stay.
   */
  function forgetDeletedAccount() {
    setUser(null)
    void useOfflineStore().forget()
    forgetAllExams()
  }

  /** Switch UI language (nothing changes when its file cannot be downloaded); persist on the server when logged in (best effort). */
  async function setLocale(l: Locale) {
    if (isLocaleLoaded(l)) applyLocale(l)
    else if (!(await switchLocale(l))) return
    if (!user.value || user.value.must_change_password) markExplicitLocale()
    if (user.value && !user.value.must_change_password && user.value.locale !== l) {
      try {
        setUser(await api.updateMe({ locale: l }))
      } catch {
        /* keep UI locale even if the server call fails */
      }
    }
  }

  /** Switch colour theme; persist on the account when logged in (best effort). */
  async function setTheme(t: ThemePref) {
    applyTheme(t)
    const u = user.value
    if (u && !u.must_change_password && u.theme !== t) {
      try {
        const fresh = await api.updateMe({ theme: t })
        // Only take the answer if nothing changed meanwhile (fast double switch).
        if (themePref.value === t) setUser(fresh)
      } catch {
        /* keep the theme on this device even if the server call fails */
      }
    }
  }

  /**
   * Learn page view (cycle 34): "Planets" or "Map", remembered on the account (PATCH /me
   * `learn_view`) so it follows the player to other devices. Applied at once; a failed save keeps
   * the choice for this visit. Only the latest answer is taken (fast double switch).
   */
  async function setLearnView(v: LearnViewPref | null) {
    const u = user.value
    if (!u || (u.learn_view ?? null) === v) return
    user.value = { ...u, learn_view: v }
    if (u.must_change_password) return
    try {
      const fresh = await api.updateMe({ learn_view: v })
      // an older API without the field answers without it: keep the choice for this visit
      if ((user.value?.learn_view ?? null) === v) setUser(fresh.learn_view === undefined ? { ...fresh, learn_view: v } : fresh)
    } catch {
      /* keep the view for this visit even if the server call fails */
    }
  }

  /**
   * Weekly goal (cycle 36): PATCH /me `weekly_goal` (null = no goal). Throws on failure so the
   * sheet can show the error; the account keeps its old goal then. Returns the celebration when
   * the new goal is already met by this week's progress (once per week), else null.
   */
  async function setWeeklyGoal(goal: WeeklyGoal | null): Promise<GoalCelebration | null> {
    if (!user.value) return null
    const r = await api.setWeeklyGoal(goal)
    const fresh = r?.user
    if (!fresh) return null
    // an API without the field answers without it: keep the choice for this visit
    setUser(fresh.weekly_goal === undefined ? { ...fresh, weekly_goal: goal } : fresh)
    return celebrationFor(fresh.id, { ...r, weekly_progress: fresh.weekly_progress })
  }

  /**
   * After a finish: this week's progress, the goal and the shields from the response. When shields
   * were spent the server set `shield_used_notice`: re-read the session so the notice shows.
   */
  function patchWeekly(r: WeeklyFinishFields | null | undefined) {
    const p = weeklyPatch(r)
    if (user.value && Object.keys(p).length) user.value = { ...user.value, ...p }
    if (user.value && (r?.shields_spent ?? 0) > 0) refresh()
  }

  /**
   * The "your shield saved your streak" notice was shown (cycle 36): hide it at once and tell the
   * server (best effort: a failed call shows it again on the next visit, never twice now).
   */
  async function ackShieldNotice() {
    if (!user.value || !user.value.shield_used_notice) return
    user.value = { ...user.value, shield_used_notice: null }
    try {
      await api.ackShieldNotice()
    } catch {
      /* shown again next time */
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

  /** Keep the nav's duels-waiting badge in sync after loading/acting on duels (cycle 12). */
  function setDuelsWaiting(n: number) {
    if (user.value && user.value.duels_waiting !== n) {
      user.value = { ...user.value, duels_waiting: Math.max(0, n) }
    }
  }

  function markPasswordChangeRequired() {
    if (user.value) user.value = { ...user.value, must_change_password: true }
  }

  return {
    user,
    ready,
    offlineSession,
    isLoggedIn,
    isAdmin,
    isTeacher,
    mustChangePassword,
    needsAge,
    init,
    refresh,
    login,
    register,
    changePassword,
    logout,
    forgetDeletedAccount,
    setLocale,
    setTheme,
    setLearnView,
    setWeeklyGoal,
    patchWeekly,
    ackShieldNotice,
    setUser,
    patchProgress,
    setIncomingFriendRequests,
    setDuelsWaiting,
    markPasswordChangeRequired,
  }
})
