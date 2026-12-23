import { nextTick, onBeforeUnmount, ref, useTemplateRef, watch } from 'vue'

/**
 * A button that opens a menu of choices in the header (language, colour theme): arrows, Home / End,
 * Escape and Tab as in the ARIA menu pattern, focus on the current choice when it opens and back on
 * the button when it closes, and a press anywhere outside closes it. The template has
 * `ref="menuRoot"` around everything, `ref="menuButton"` on the button and role="menuitemradio" items.
 */
export function useHeaderMenu(currentIndex: () => number) {
  const open = ref(false)
  const root = useTemplateRef<HTMLElement>('menuRoot')
  const button = useTemplateRef<HTMLButtonElement>('menuButton')

  const items = () => Array.from(root.value?.querySelectorAll<HTMLButtonElement>('[role="menuitemradio"]') ?? [])
  function focusItem(i: number) {
    const list = items()
    const n = list.length
    if (n) list[((i % n) + n) % n]?.focus()
  }
  async function openMenu(focus: 'current' | 'last' = 'current') {
    open.value = true
    await nextTick()
    focusItem(focus === 'last' ? -1 : Math.max(0, currentIndex()))
  }
  function closeMenu(refocus = false) {
    if (!open.value) return
    open.value = false
    if (refocus) button.value?.focus()
  }
  function toggle() {
    if (open.value) closeMenu()
    else openMenu()
  }
  function onMenuKey(e: KeyboardEvent) {
    const i = items().indexOf(document.activeElement as HTMLButtonElement)
    const keys: Record<string, () => void> = {
      ArrowDown: () => focusItem(i + 1),
      ArrowUp: () => focusItem(i - 1),
      Home: () => focusItem(0),
      End: () => focusItem(-1),
      Escape: () => closeMenu(true),
    }
    if (e.key === 'Tab') closeMenu()
    else if (keys[e.key]) {
      e.preventDefault()
      keys[e.key]()
    }
  }
  function onToggleKey(e: KeyboardEvent) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault()
      openMenu(e.key === 'ArrowDown' ? 'current' : 'last')
    } else if (e.key === 'Escape') closeMenu()
  }
  function onDocPointer(e: Event) {
    if (root.value && !root.value.contains(e.target as Node)) closeMenu()
  }
  watch(open, (isOpen) => {
    if (isOpen) document.addEventListener('pointerdown', onDocPointer)
    else document.removeEventListener('pointerdown', onDocPointer)
  })
  onBeforeUnmount(() => document.removeEventListener('pointerdown', onDocPointer))

  return { open, closeMenu, toggle, onMenuKey, onToggleKey }
}
