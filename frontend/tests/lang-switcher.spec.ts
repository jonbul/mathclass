import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { applyLocale, currentLocale, i18n } from '@/i18n'
import LangSwitcher from '@/components/LangSwitcher.vue'
import { useAuthStore } from '@/stores/auth'
import { routeFetch, user } from './helpers'

function mountSwitcher() {
  const pinia = createPinia()
  setActivePinia(pinia)
  const wrapper = mount(LangSwitcher, { global: { plugins: [pinia, i18n] }, attachTo: document.body })
  return { wrapper, auth: useAuthStore() }
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('eu')
})
afterEach(() => {
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

describe('LangSwitcher', () => {
  it('is a compact toggle showing the current code; the menu is closed', () => {
    const { wrapper } = mountSwitcher()
    const toggle = wrapper.find('.lang-toggle')
    expect(toggle.text()).toContain('EU')
    expect(toggle.text()).toContain('Euskara')
    expect(toggle.attributes('aria-expanded')).toBe('false')
    expect(wrapper.find('[role="menu"]').exists()).toBe(false)
    wrapper.unmount()
  })

  it('lists the five languages in the order EU · ES · CA · GL · EN, named in their own language', async () => {
    const { wrapper } = mountSwitcher()
    await wrapper.find('.lang-toggle').trigger('click')
    expect(wrapper.find('.lang-toggle').attributes('aria-expanded')).toBe('true')
    const items = wrapper.findAll('[role="menuitemradio"]')
    expect(items.map((i) => i.find('.item-code').text())).toEqual(['EU', 'ES', 'CA', 'GL', 'EN'])
    expect(items.map((i) => i.find('.item-name').text())).toEqual(['Euskara', 'Español', 'Català', 'Galego', 'English'])
    expect(items.map((i) => i.attributes('lang'))).toEqual(['eu', 'es', 'ca', 'gl', 'en'])
    expect(items.map((i) => i.attributes('aria-checked'))).toEqual(['true', 'false', 'false', 'false', 'false'])
    // focus lands on the current language
    expect(document.activeElement).toBe(items[0]!.element)
    wrapper.unmount()
  })

  it.each([
    ['ca', 'CA', 'ca'],
    ['gl', 'GL', 'gl'],
  ] as const)('choosing %s switches the UI and <html lang>, then closes', async (loc, code, htmlLang) => {
    const { wrapper } = mountSwitcher()
    await wrapper.find('.lang-toggle').trigger('click')
    const item = wrapper.findAll('[role="menuitemradio"]').find((i) => i.attributes('lang') === loc)!
    await item.trigger('click')
    await flushPromises()
    expect(currentLocale()).toBe(loc)
    expect(document.documentElement.lang).toBe(htmlLang)
    expect(wrapper.find('[role="menu"]').exists()).toBe(false)
    expect(wrapper.find('.lang-toggle .code').text()).toBe(code)
    expect(document.activeElement).toBe(wrapper.find('.lang-toggle').element)
    wrapper.unmount()
  })

  it('saves the choice on the account when logged in', async () => {
    const calls = routeFetch([{ method: 'PATCH', path: '/me', body: { user: user({ locale: 'gl' }) } }])
    const { wrapper, auth } = mountSwitcher()
    auth.setUser(user({ locale: 'eu' }) as never)
    await wrapper.find('.lang-toggle').trigger('click')
    await wrapper.findAll('[role="menuitemradio"]')[3]!.trigger('click')
    await flushPromises()
    expect(calls.find((c) => c.method === 'PATCH')).toMatchObject({ path: '/me', body: { locale: 'gl' } })
    wrapper.unmount()
  })

  it('supports the keyboard: arrows move, Escape closes and returns focus', async () => {
    const { wrapper } = mountSwitcher()
    const toggle = wrapper.find('.lang-toggle')
    await toggle.trigger('keydown', { key: 'ArrowDown' })
    await flushPromises()
    const items = () => wrapper.findAll('[role="menuitemradio"]').map((i) => i.element)
    expect(document.activeElement).toBe(items()[0])
    const menu = wrapper.find('[role="menu"]')
    await menu.trigger('keydown', { key: 'ArrowDown' })
    expect(document.activeElement).toBe(items()[1])
    await menu.trigger('keydown', { key: 'ArrowUp' })
    await menu.trigger('keydown', { key: 'ArrowUp' })
    expect(document.activeElement).toBe(items()[4]) // wraps around to EN
    await menu.trigger('keydown', { key: 'Home' })
    expect(document.activeElement).toBe(items()[0])
    await menu.trigger('keydown', { key: 'End' })
    expect(document.activeElement).toBe(items()[4])
    await menu.trigger('keydown', { key: 'Escape' })
    expect(wrapper.find('[role="menu"]').exists()).toBe(false)
    expect(document.activeElement).toBe(toggle.element)
    expect(currentLocale()).toBe('eu')
    wrapper.unmount()
  })

  it('closes on a click outside', async () => {
    const { wrapper } = mountSwitcher()
    await wrapper.find('.lang-toggle').trigger('click')
    expect(wrapper.find('[role="menu"]').exists()).toBe(true)
    document.body.dispatchEvent(new Event('pointerdown', { bubbles: true }))
    await flushPromises()
    expect(wrapper.find('[role="menu"]').exists()).toBe(false)
    wrapper.unmount()
  })
})
