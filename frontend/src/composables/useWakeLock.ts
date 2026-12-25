import { onBeforeUnmount, onMounted, watch, type Ref } from 'vue'

/**
 * Keep the screen awake while `wanted` (a live match: reading a long question is not "idle").
 * Browsers let go of it when the page is hidden, so it is asked for again on the way back.
 * Does nothing where it is not supported or refused (battery saver).
 */
export function useWakeLock(wanted: Ref<boolean>) {
  let lock: WakeLockSentinel | null = null
  let gone = false

  async function update() {
    const want = wanted.value && !gone && document.visibilityState === 'visible'
    if (!want) {
      const l = lock
      lock = null
      await l?.release().catch(() => undefined)
      return
    }
    if (lock && !lock.released) return
    try {
      const l = await navigator.wakeLock?.request('screen')
      if (!l) return
      lock = l
      if (gone || !wanted.value) void update()
    } catch {
      /* refused: the screen follows the device's own setting */
    }
  }
  watch(wanted, update, { immediate: true })
  onMounted(() => document.addEventListener('visibilitychange', update))
  onBeforeUnmount(() => {
    gone = true
    document.removeEventListener('visibilitychange', update)
    void update()
  })
}
