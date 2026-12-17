import { watch } from 'vue'
import type { Pinia } from 'pinia'
import { useAuthStore } from '@/stores/auth'
import { DAILY_CHECK_MS, useOfflineStore } from '@/stores/offline'
import { useCurriculumStore } from '@/stores/curriculum'
import { installConnectivity, isOffline, onReconnect } from './connectivity'

/**
 * Wire offline practice into the app (cycle 41, called once from main.ts):
 * - the signed-in user's offline data is loaded (and another account's removed);
 * - online: queued results sync, then the pack is refreshed when due (none, a day old, …);
 * - back online: sync at once (every queued result, whatever its backoff), re-read the account
 *   when the app was opened offline, refresh the map;
 * - an app left open checks the pack's age every hour and when it comes back to the foreground.
 */
export function installOffline(pinia: Pinia, env: { setInterval?: typeof setInterval; doc?: Document } = {}) {
  installConnectivity()
  const auth = useAuthStore(pinia)
  const offline = useOfflineStore(pinia)
  const curriculum = useCurriculumStore(pinia)

  async function online() {
    if (!auth.user || isOffline.value) return
    await offline.ready()
    await offline.sync({ force: true })
    await offline.refreshPack()
  }

  watch(
    () => auth.user?.id ?? null,
    async (id) => {
      if (id == null || !auth.user) return
      await offline.start(auth.user)
      await online()
    },
    { immediate: true },
  )
  // keep the saved user (XP, level, theme…) current for the next offline start
  let saveTimer: ReturnType<typeof setTimeout> | undefined
  watch(
    () => auth.user,
    (u) => {
      if (!u || auth.offlineSession) return
      clearTimeout(saveTimer)
      saveTimer = setTimeout(() => void offline.rememberUser(u), 1000)
    },
  )

  onReconnect(async () => {
    if (!auth.user) return
    if (auth.offlineSession) await auth.refresh()
    if (!auth.user) return
    await online()
    if (!curriculum.loading) void curriculum.load(true)
  })

  ;(env.setInterval ?? setInterval)(() => {
    offline.tick()
    void offline.refreshPack()
  }, DAILY_CHECK_MS)
  const doc = env.doc ?? document
  doc.addEventListener('visibilitychange', () => {
    if (doc.visibilityState !== 'visible') return
    offline.tick()
    void online()
  })
}
