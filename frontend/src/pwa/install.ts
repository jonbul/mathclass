import { ref, shallowRef } from 'vue'
import { isNativeApp } from '@/utils/native'

/**
 * "Install app" (cycle 18). Chrome/Edge/Android fire `beforeinstallprompt`: we keep the event and
 * show a discreet button in the profile. iOS Safari has no prompt: we show the "Share → Add to Home
 * Screen" hint there only. Nothing at all inside the Android app or when already installed.
 */
export interface BeforeInstallPromptEvent extends Event {
  prompt(): Promise<void>
  readonly userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>
}

export type InstallMode = 'prompt' | 'ios' | 'none'

export const installEvent = shallowRef<BeforeInstallPromptEvent | null>(null)
export const installed = ref(false)

/** iPhone/iPad/iPod Safari (iPadOS reports a Mac UA: told apart by touch). Other iOS browsers are excluded. */
export function isIosSafari(ua: string, maxTouchPoints = 0): boolean {
  const ios = /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && maxTouchPoints > 1)
  if (!ios) return false
  return /Safari\//.test(ua) && !/CriOS|FxiOS|EdgiOS|OPiOS|OPT\/|YaBrowser|GSA\/|DuckDuckGo|Instagram|FBAN|FBAV/.test(ua)
}

export function isStandalone(win: Pick<Window, 'matchMedia'> & { navigator: Navigator }): boolean {
  try {
    if (win.matchMedia?.('(display-mode: standalone)').matches) return true
    if (win.matchMedia?.('(display-mode: fullscreen)').matches) return true
  } catch {
    /* ignore */
  }
  return (win.navigator as Navigator & { standalone?: boolean }).standalone === true
}

export function installMode(s: { native: boolean; standalone: boolean; installed: boolean; canPrompt: boolean; iosSafari: boolean }): InstallMode {
  if (s.native || s.standalone || s.installed) return 'none'
  if (s.canPrompt) return 'prompt'
  if (s.iosSafari) return 'ios'
  return 'none'
}

/** Current mode for this browser (reactive through installEvent / installed). */
export function currentInstallMode(win: Window = window): InstallMode {
  return installMode({
    native: isNativeApp(win),
    standalone: isStandalone(win),
    installed: installed.value,
    canPrompt: !!installEvent.value,
    iosSafari: isIosSafari(win.navigator.userAgent, win.navigator.maxTouchPoints),
  })
}

/** Call once at startup, before mounting (the event can fire early). */
export function listenForInstall(win: Window = window) {
  win.addEventListener('beforeinstallprompt', (e) => {
    e.preventDefault() // no browser mini-bar: our own discreet button instead
    installEvent.value = e as BeforeInstallPromptEvent
  })
  win.addEventListener('appinstalled', () => {
    installed.value = true
    installEvent.value = null
  })
}

/** Show the browser's install dialog (once per event). */
export async function promptInstall(): Promise<'accepted' | 'dismissed' | 'unavailable'> {
  const e = installEvent.value
  if (!e) return 'unavailable'
  installEvent.value = null
  try {
    await e.prompt()
    const { outcome } = await e.userChoice
    if (outcome === 'accepted') installed.value = true
    return outcome
  } catch {
    return 'unavailable'
  }
}
