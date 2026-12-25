import { afterEach, describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import { defineComponent, h, ref } from 'vue'
import { useFitScreen } from '@/composables/useFitScreen'
import { nameList } from '@/utils/live'

afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('nameList', () => {
  it('speaks Basque and Galician where the browser does not know them', () => {
    vi.spyOn(Intl.ListFormat, 'supportedLocalesOf').mockReturnValue([])
    expect(nameList(['ane', 'jon', 'mikel'], 'eu')).toBe('ane, jon eta mikel')
    expect(nameList(['ane', 'jon'], 'gl')).toBe('ane e jon')
    expect(nameList(['ane'], 'eu')).toBe('ane')
    expect(nameList([], 'eu')).toBe('')
  })
})

describe('useFitScreen', () => {
  /** A card of `height` px at full size, 100 px from the top. */
  function fitted(height: number, width: number, on = true) {
    vi.stubGlobal('innerWidth', width)
    vi.stubGlobal('innerHeight', 720)
    const card = ref<HTMLElement | null>(null)
    const inner = ref<HTMLElement | null>(null)
    const w = mount(
      defineComponent({
        setup() {
          useFitScreen(card, inner, () => on)
          const zoom = () => Number(inner.value?.style.getPropertyValue('zoom') || 1)
          return () =>
            h('section', { ref: (e) => {
              card.value = e as HTMLElement
              if (e) (e as HTMLElement).getBoundingClientRect = () => ({ top: 100, height: height * zoom() }) as DOMRect
            } }, [h('div', { ref: (e) => {
              const el = e as HTMLElement | null
              if (el && !(el as any).zoomed) {
                // jsdom doesn't know `zoom`
                const m = new Map<string, string>()
                Object.defineProperty(el, 'style', { value: {
                  setProperty: (k: string, v: string) => m.set(k, v),
                  getPropertyValue: (k: string) => m.get(k) ?? '',
                  removeProperty: (k: string) => m.delete(k),
                } })
                ;(el as any).zoomed = true
              }
              inner.value = el
            } })])
        },
      }),
    )
    const z = inner.value!.style.getPropertyValue('zoom')
    w.unmount()
    return z
  }
  it('shrinks only what does not fit, and never below the last step', () => {
    expect(fitted(500, 1280)).toBe('1')
    expect(fitted(800, 1280)).toBe('0.76')
    expect(fitted(5000, 1280)).toBe('0.52')
  })
  it('leaves phones and players alone', () => {
    expect(fitted(5000, 412)).toBe('')
    expect(fitted(5000, 1280, false)).toBe('')
  })
})
