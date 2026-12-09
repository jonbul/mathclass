import { onBeforeUnmount, type Ref } from 'vue'

/**
 * Modal `<dialog>` behaviour shared by every dialog (cycle 20, WCAG 2.1.2 / 2.4.3):
 *  - opens with `showModal()` (falls back to the `open` attribute where it is missing);
 *  - remembers the element that had focus and gives focus back to it on close (or to
 *    `fallbackFocus` when the opener left the page, e.g. a "Next" button replaced by results);
 *  - keeps Tab / Shift+Tab inside the dialog while it is open (also without native modal support);
 *  - Esc calls `onEscape` (the parent decides whether to close).
 */
const FOCUSABLE = [
  'a[href]',
  'button:not([disabled])',
  'input:not([disabled]):not([type="hidden"])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  'summary',
  '[tabindex]:not([tabindex="-1"])',
].join(',')

/** Keyboard-reachable elements inside `root`, in DOM order (hidden ones skipped). */
export function focusableIn(root: HTMLElement | null | undefined): HTMLElement[] {
  if (!root) return []
  return Array.from(root.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(
    (el) => !el.hasAttribute('inert') && !el.closest('[hidden],[inert]') && el.getAttribute('aria-hidden') !== 'true',
  )
}

/**
 * Wrap Tab at the edges of `root`. Returns true when it moved focus itself. Focus outside the
 * dialog (should not happen with a native modal) is pulled back to the first element.
 */
export function trapTab(root: HTMLElement | null | undefined, e: KeyboardEvent): boolean {
  if (!root || e.key !== 'Tab') return false
  const items = focusableIn(root)
  if (!items.length) {
    e.preventDefault()
    return true
  }
  const first = items[0]
  const last = items[items.length - 1]
  const active = document.activeElement as HTMLElement | null
  const inside = !!active && root.contains(active)
  if (!inside) {
    e.preventDefault()
    ;(e.shiftKey ? last : first).focus()
    return true
  }
  if (!items.includes(active!)) {
    // Focus sits on something that is not in the Tab order (a title with tabindex="-1", the
    // dialog itself): move to the next / previous item in document order, wrapping at the ends,
    // so Shift+Tab right after opening never leaves the dialog.
    const after = (el: HTMLElement) => !!(active!.compareDocumentPosition(el) & Node.DOCUMENT_POSITION_FOLLOWING)
    const target = e.shiftKey ? [...items].reverse().find((el) => !after(el)) ?? last : items.find(after) ?? first
    e.preventDefault()
    target.focus()
    return true
  }
  if (e.shiftKey && active === first) {
    e.preventDefault()
    last.focus()
    return true
  }
  if (!e.shiftKey && active === last) {
    e.preventDefault()
    first.focus()
    return true
  }
  return false
}

export interface ModalDialogOptions {
  /** Where focus goes on close when the opener is gone. */
  fallbackFocus?: () => HTMLElement | null | undefined
  /** Esc pressed inside the dialog. */
  onEscape?: () => void
}

export function useModalDialog(dlg: Ref<HTMLDialogElement | null>, opts: ModalDialogOptions = {}) {
  let opener: HTMLElement | null = null
  let bound: HTMLDialogElement | null = null

  function onKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault()
      e.stopPropagation()
      opts.onEscape?.()
      return
    }
    trapTab(bound, e)
  }

  /** Show the dialog modally; returns false when there is no dialog or it is already open. */
  function open(): boolean {
    const d = dlg.value
    if (!d || d.open) return false
    const active = typeof document !== 'undefined' ? document.activeElement : null
    opener = active instanceof HTMLElement && active !== document.body ? active : null
    if (typeof d.showModal === 'function') {
      try {
        d.showModal()
      } catch {
        d.setAttribute('open', '')
      }
    } else d.setAttribute('open', '')
    d.addEventListener('keydown', onKeydown)
    bound = d
    return true
  }

  function restoreFocus() {
    const target = opener && opener.isConnected ? opener : opts.fallbackFocus?.()
    opener = null
    target?.focus?.({ preventScroll: true })
  }

  /** Close the dialog and give focus back to its opener. */
  function close(): boolean {
    const d = dlg.value ?? bound
    if (bound) bound.removeEventListener('keydown', onKeydown)
    bound = null
    if (!d || !d.open) {
      return false
    }
    if (typeof d.close === 'function') d.close()
    else d.removeAttribute('open')
    restoreFocus()
    return true
  }

  onBeforeUnmount(() => {
    if (bound) bound.removeEventListener('keydown', onKeydown)
    bound = null
  })

  return { open, close, isOpen: () => !!dlg.value?.open }
}
