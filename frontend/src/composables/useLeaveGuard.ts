import { ref } from 'vue'
import { onBeforeRouteLeave, onBeforeRouteUpdate, useRouter, type RouteLocationNormalized, type RouteLocationRaw } from 'vue-router'

/**
 * "Leave?" while questions are being played (practice, exam, daily, duel, offline): any navigation
 * away (quit button, header links, browser back) is held while `ask(to)` says so, and the screen's
 * ConfirmDialog (`quitOpen`) decides. "Leave" goes on to where the player was heading, or `home`.
 * `sameScreen`: also ask when the same screen opens for something else (/practice/2 → /practice/1:
 * the route record is the same, so vue-router calls the *update* guard instead of the leave guard).
 */
export function useLeaveGuard(o: {
  ask: (to: RouteLocationNormalized) => boolean
  home: () => RouteLocationRaw
  sameScreen?: boolean
}) {
  const router = useRouter()
  const quitOpen = ref(false)
  let confirmed = false
  let heading: RouteLocationRaw | null = null

  function guard(to: RouteLocationNormalized) {
    if (confirmed || !o.ask(to)) return true
    heading = to.fullPath
    quitOpen.value = true
    return false
  }
  onBeforeRouteLeave(guard)
  if (o.sameScreen) onBeforeRouteUpdate((to, from) => (to.path === from.path ? true : guard(to)))

  function confirmQuit() {
    quitOpen.value = false
    confirmed = true
    router.push(heading ?? o.home()).finally(() => {
      confirmed = false
    })
    heading = null
  }
  function cancelQuit() {
    quitOpen.value = false
    heading = null
  }
  return { quitOpen, confirmQuit, cancelQuit }
}
