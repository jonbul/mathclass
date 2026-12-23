import { ref } from 'vue'

/** Stable download URL of the Android APK (moving GitHub release `latest-apk`, see .github/workflows/android.yml). */
export const ANDROID_APK_URL = 'https://github.com/jonbul/mathclass/releases/download/latest-apk/mathclass.apk'

/** Suffix the Android shell appends to the WebView user agent (capacitor.config.json `appendUserAgent`). */
export const APP_UA_MARKER = 'MathClassApp'

type CapacitorGlobal = { isNativePlatform?: () => boolean; getPlatform?: () => string }

/**
 * Running inside the Capacitor Android app? Capacitor injects `window.Capacitor` into the pages it
 * loads; the user-agent marker is a fallback. The web build never imports Capacitor itself.
 */
export function isNativeApp(win: (Window & { Capacitor?: CapacitorGlobal }) | undefined = typeof window !== 'undefined' ? window : undefined): boolean {
  if (!win) return false
  const cap = win.Capacitor
  try {
    if (cap?.isNativePlatform?.()) return true
    const p = cap?.getPlatform?.()
    if (p === 'android' || p === 'ios') return true
  } catch {
    /* ignore a broken bridge */
  }
  return (win.navigator?.userAgent ?? '').includes(APP_UA_MARKER)
}

/** The first Android app opened this address; the new one opens mathclass.jaes.app (cycle 47). */
export const OLD_APP_HOST = 'jonbul.ddns.net'

/** Inside the old Android app (not a browser, not the new app)? */
export function isOldApp(win: (Window & { Capacitor?: CapacitorGlobal }) | undefined = typeof window !== 'undefined' ? window : undefined): boolean {
  return isNativeApp(win) && win?.location?.hostname === OLD_APP_HOST
}

/** The notice to move was closed, for this visit only (not stored). */
export const moveNoticeClosed = ref(false)
export const moveNoticeOpen = () => isOldApp() && !moveNoticeClosed.value
