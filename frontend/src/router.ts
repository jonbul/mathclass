import { createRouter, createWebHistory, type RouteLocationNormalized } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import HomeView from '@/views/HomeView.vue'

declare module 'vue-router' {
  interface RouteMeta {
    /** Must be logged in. */
    auth?: boolean
    /** Only for logged-out visitors (login/register). */
    guest?: boolean
    /** Admin only. */
    admin?: boolean
    /** Teachers only (cycle 33, `is_teacher`). */
    teacher?: boolean
    /** The hash selects a tab on this page (`/claude#roadmap`): never scroll for it. */
    hashTabs?: boolean
  }
}

export const router = createRouter({
  history: createWebHistory(),
  scrollBehavior: (to, from, saved) => {
    if (saved) return saved
    if (to.meta.hashTabs) return to.path === from.path ? false : { top: 0 }
    if (!to.hash) return { top: 0 }
    // `/profile#your-data`: wait for the out-in page transition to mount the target.
    return new Promise((resolve) =>
      setTimeout(() => {
        let found = false
        try {
          found = !!document.querySelector(to.hash)
        } catch {
          /* not a valid selector */
        }
        resolve(found ? { el: to.hash, top: 16 } : { top: 0 })
      }, 350),
    )
  },
  routes: [
    { path: '/', name: 'home', component: HomeView },
    { path: '/login', name: 'login', component: () => import('@/views/LoginView.vue'), meta: { guest: true } },
    { path: '/register', name: 'register', component: () => import('@/views/RegisterView.vue'), meta: { guest: true } },
    {
      path: '/change-password',
      name: 'change-password',
      component: () => import('@/views/ChangePasswordView.vue'),
      meta: { auth: true },
    },
    { path: '/learn', name: 'learn', component: () => import('@/views/LearnView.vue'), meta: { auth: true } },
    // cycle 34: one world's map, opened from its planet on the overview
    {
      path: '/learn/world/:worldKey([a-z0-9_]+)',
      name: 'learn-world',
      component: () => import('@/views/LearnView.vue'),
      meta: { auth: true },
      props: (r) => ({ worldKey: String(r.params.worldKey) }),
    },
    {
      path: '/practice/:skillId(\\d+)',
      name: 'practice',
      component: () => import('@/views/PracticeView.vue'),
      meta: { auth: true },
      props: (r) => ({ skillId: Number(r.params.skillId) }),
    },
    // cycle 41: a session from the offline pack (graded when it syncs) and the review after sync
    {
      path: '/practice/:skillId(\\d+)/offline',
      name: 'offline-practice',
      component: () => import('@/views/OfflinePracticeView.vue'),
      meta: { auth: true },
      props: (r) => ({ skillId: Number(r.params.skillId) }),
    },
    { path: '/offline/review', name: 'offline-review', component: () => import('@/views/OfflineReviewView.vue'), meta: { auth: true } },
    {
      path: '/lesson/:skillId(\\d+)',
      name: 'lesson',
      component: () => import('@/views/LessonView.vue'),
      meta: { auth: true },
      props: (r) => ({ skillId: Number(r.params.skillId) }),
    },
    // cycle 38: a printable worksheet (?count=10|20&seed=&lang=)
    {
      path: '/worksheet/:skillId(\\d+)',
      name: 'worksheet',
      component: () => import('@/views/WorksheetView.vue'),
      meta: { auth: true },
      props: (r) => ({ skillId: Number(r.params.skillId) }),
    },
    {
      path: '/exam/:worldKey([a-z0-9_]+)',
      name: 'exam',
      component: () => import('@/views/ExamView.vue'),
      meta: { auth: true },
      props: (r) => ({ worldKey: String(r.params.worldKey) }),
    },
    { path: '/mistakes', name: 'mistakes', component: () => import('@/views/MistakesView.vue'), meta: { auth: true } },
    {
      path: '/mistakes/play',
      name: 'mistakes-play',
      component: () => import('@/views/PracticeView.vue'),
      meta: { auth: true },
      props: { skillId: 0, mode: 'mistakes' },
    },
    { path: '/daily', name: 'daily', component: () => import('@/views/DailyView.vue'), meta: { auth: true } },
    { path: '/badges', name: 'badges', component: () => import('@/views/BadgesView.vue'), meta: { auth: true } },
    {
      path: '/leaderboard',
      name: 'leaderboard',
      component: () => import('@/views/LeaderboardView.vue'),
      meta: { auth: true },
    },
    { path: '/friends', name: 'friends', component: () => import('@/views/FriendsView.vue'), meta: { auth: true } },
    { path: '/duels', name: 'duels', component: () => import('@/views/DuelsView.vue'), meta: { auth: true } },
    {
      path: '/duels/:id([0-9a-fA-F-]{1,64})',
      name: 'duel',
      component: () => import('@/views/DuelView.vue'),
      meta: { auth: true },
      props: (r) => ({ id: String(r.params.id) }),
    },
    // cycle 51: Live Match, a room is shared as /live/<CODE>; cycle 52: some rooms need no account,
    // so the room's own page asks to log in when the server says so
    { path: '/live', name: 'live', component: () => import('@/views/LiveView.vue'), meta: { auth: true } },
    {
      path: '/live/:code([A-Za-z0-9]{1,24})',
      name: 'live-room',
      component: () => import('@/views/LiveRoomView.vue'),
      props: (r) => ({ code: String(r.params.code) }),
    },
    {
      path: '/suggestions',
      name: 'suggestions',
      component: () => import('@/views/SuggestionsView.vue'),
      meta: { auth: true },
    },
    { path: '/profile', name: 'profile', component: () => import('@/views/ProfileView.vue'), meta: { auth: true } },
    {
      path: '/claude',
      name: 'claude',
      component: () => import('@/views/ClaudeView.vue'),
      meta: { auth: true, admin: true, hashTabs: true },
    },
    {
      path: '/classes',
      name: 'classes',
      component: () => import('@/views/ClassesView.vue'),
      meta: { auth: true, teacher: true },
    },
    {
      path: '/classes/:classId(\\d+)',
      name: 'class',
      component: () => import('@/views/ClassView.vue'),
      meta: { auth: true, teacher: true },
      props: (r) => ({ classId: Number(r.params.classId) }),
    },
    // cycle 57: 14 or older? (and, if not, a parent's permission)
    { path: '/age', name: 'age', component: () => import('@/views/AgeView.vue'), meta: { auth: true } },
    { path: '/privacy', name: 'privacy', component: () => import('@/views/PrivacyView.vue') },
    { path: '/goodbye', name: 'goodbye', component: () => import('@/views/GoodbyeView.vue') },
    { path: '/:pathMatch(.*)*', name: 'not-found', component: () => import('@/views/NotFoundView.vue') },
  ],
})

/** Pages open before saying the age (cycle 57): one's own data can always be read or deleted. */
const BEFORE_AGE = ['age', 'change-password', 'privacy', 'profile', 'goodbye']

/** Pure guard decision, exported for unit tests. Returns a redirect target or `true`. */
export function guardDecision(
  to: Pick<RouteLocationNormalized, 'name' | 'meta' | 'fullPath'>,
  state: { loggedIn: boolean; admin: boolean; mustChange: boolean; teacher?: boolean; needsAge?: boolean },
): true | { name: string; query?: Record<string, string> } {
  if (to.meta.auth && !state.loggedIn) {
    return { name: 'login', query: { redirect: to.fullPath } }
  }
  if (state.loggedIn && state.mustChange && to.name !== 'change-password') {
    return { name: 'change-password' }
  }
  if (state.loggedIn && !state.mustChange && state.needsAge && !BEFORE_AGE.includes(String(to.name))) {
    return { name: 'age', query: to.meta.guest ? undefined : { redirect: to.fullPath } }
  }
  if (to.meta.guest && state.loggedIn) return { name: 'learn' }
  if (to.meta.admin && !state.admin) return { name: 'learn' }
  if (to.meta.teacher && !state.teacher) return { name: 'learn' }
  return true
}

router.beforeEach(async (to) => {
  const auth = useAuthStore()
  await auth.init()
  return guardDecision(to, { loggedIn: auth.isLoggedIn, admin: auth.isAdmin, mustChange: auth.mustChangePassword, teacher: auth.isTeacher, needsAge: auth.needsAge })
})
