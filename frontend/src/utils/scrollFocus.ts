import type { Directive } from 'vue'

/**
 * `v-scroll-focus="label"`: a box that scrolls sideways becomes keyboard-focusable (WCAG 2.1.1,
 * axe scrollable-region-focusable) only while it really overflows; otherwise it has no Tab stop.
 */
type El = HTMLElement & { __sf?: ResizeObserver | null; __sfOff?: () => void; __sfLabel?: string }

function apply(el: El) {
  if (el.scrollWidth > el.clientWidth + 1) {
    el.setAttribute('tabindex', '0')
    el.setAttribute('role', 'group')
    if (el.__sfLabel) el.setAttribute('aria-label', el.__sfLabel)
  } else {
    el.removeAttribute('tabindex')
    el.removeAttribute('role')
    el.removeAttribute('aria-label')
  }
}

export const vScrollFocus: Directive<El, string> = {
  mounted(el, b) {
    el.__sfLabel = b.value
    apply(el)
    if (typeof ResizeObserver !== 'undefined') {
      el.__sf = new ResizeObserver(() => apply(el))
      el.__sf.observe(el)
    }
    const on = () => apply(el)
    window.addEventListener('resize', on)
    el.__sfOff = () => window.removeEventListener('resize', on)
  },
  updated(el, b) {
    el.__sfLabel = b.value
    apply(el)
  },
  unmounted(el) {
    el.__sf?.disconnect()
    el.__sfOff?.()
  },
}
