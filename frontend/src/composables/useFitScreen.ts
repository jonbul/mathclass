import { onBeforeUnmount, onMounted, type Ref } from 'vue'

const STEPS = [1, 0.92, 0.84, 0.76, 0.68, 0.6, 0.52]
const MARGIN = 12

/**
 * The class's big screen: makes `inner` smaller, step by step, until `card` ends inside the window,
 * so a table or a long question is seen whole from the start. Small windows scroll as usual.
 */
export function useFitScreen(card: Ref<HTMLElement | null>, inner: Ref<HTMLElement | null>, on: () => boolean) {
  function fit() {
    const [c, i] = [card.value, inner.value]
    if (!c || !i) return
    i.style.removeProperty('zoom')
    if (!on() || window.innerWidth < 1000) return
    const top = c.getBoundingClientRect().top + window.scrollY
    for (const z of STEPS) {
      i.style.setProperty('zoom', String(z))
      if (top + c.getBoundingClientRect().height + MARGIN <= window.innerHeight) return
    }
  }
  onMounted(() => {
    fit()
    window.addEventListener('resize', fit)
    void document.fonts?.ready.then(fit)
  })
  onBeforeUnmount(() => window.removeEventListener('resize', fit))
  return { fit }
}
