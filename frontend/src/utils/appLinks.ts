import type { Router } from 'vue-router'
import { isLiveCode, liveCode } from './live'
import { isNativeApp } from './native'

declare global {
  interface Window {
    /** Called by the Android app (MainActivity.java). True: this page takes care of the link. */
    mathclassOpenLink?: (path: string) => boolean
  }
}

/**
 * Cycle 52: a Live Match link tapped while the Android app is already open. It arrives here, and not
 * as a page load, so a screen with questions asks before it is left, like with any other link.
 */
export function listenForAppLinks(router: Router, win: Window = window) {
  if (!isNativeApp(win)) return
  win.mathclassOpenLink = (path) => {
    const code = /^\/live\/([A-Z0-9]{6})$/.exec(String(path))?.[1]
    if (!code || !isLiveCode(code)) return false
    const now = router.currentRoute.value
    const here = now.name === 'live-room' && liveCode(String(now.params.code)) === code
    if (!here) void router.push({ name: 'live-room', params: { code } })
    return true
  }
}
