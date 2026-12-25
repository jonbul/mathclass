import { nextTick, onMounted, useTemplateRef } from 'vue'
import { scrollToTop } from './useTimedPlay'

/** A new screen of a match starts at the top with focus on its heading (`ref="titleEl"`, tabindex -1). */
export function useScreenTitle() {
  const titleEl = useTemplateRef<HTMLElement>('titleEl')
  onMounted(() =>
    nextTick(() => {
      scrollToTop()
      titleEl.value?.focus({ preventScroll: true })
    }),
  )
}
