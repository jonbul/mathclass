import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import PracticeView from '@/views/PracticeView.vue'
import { editAnswer, sanitizeWithCaret } from '@/utils/answer'
import { mockMatchMedia, routeFetch, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const Dummy = defineComponent({ template: '<div />' })
const App = defineComponent({ template: '<RouterView />' })

async function mountPractice(coarse: boolean) {
  mockMatchMedia(coarse)
  routeFetch([
    { path: '/curriculum', body: { worlds: [{ id: 1, key: 'numbers', order: 1, title: L('W'), description: L(''), unlocked: true,
      skills: [{ id: 7, key: 's', order: 1, title: L('S'), description: L(''), unlocked: true, stars: 0, best_score: 0 }] }] } },
    { method: 'POST', path: '/skills/7/sessions', body: { session_id: 's1', skill_id: 7, total: 1,
      questions: [{ id: 'q0', index: 0, kind: 'numeric', prompt: L('Solve'), expression: '1 + 1 = ?', choices: null }] } },
  ])
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', component: Dummy },
      { path: '/lesson/:skillId', name: 'lesson', component: { template: '<div />' } },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: PracticeView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
    ],
  })
  router.push('/practice/7')
  await router.isReady()
  useAuthStore().setUser(user() as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  const el = wrapper.find('input#answer').element as HTMLInputElement
  return { wrapper, el }
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
})
afterEach(() => {
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

describe('editAnswer (keypad at the caret)', () => {
  it('inserts at the caret, not at the end', () => {
    expect(editAnswer('25', 1, 1, '3')).toEqual({ value: '235', caret: 2 })
    expect(editAnswer('25', 0, 0, '1')).toEqual({ value: '125', caret: 1 })
  })
  it('replaces the selection', () => {
    expect(editAnswer('12345', 1, 4, '9')).toEqual({ value: '195', caret: 2 })
  })
  it('backspace deletes the character before the caret, or the selection', () => {
    expect(editAnswer('123', 2, 2, 'back')).toEqual({ value: '13', caret: 1 })
    expect(editAnswer('123', 0, 0, 'back')).toEqual({ value: '123', caret: 0 })
    expect(editAnswer('12345', 1, 3, 'back')).toEqual({ value: '145', caret: 1 })
  })
  it('without a known caret it appends', () => {
    expect(editAnswer('12', null, null, '3')).toEqual({ value: '123', caret: 3 })
  })
  it('sanitising keeps the caret after the same characters', () => {
    expect(sanitizeWithCaret('1a2', 2)).toEqual({ value: '12', caret: 1 })
    expect(sanitizeWithCaret('3−4', 2)).toEqual({ value: '3-4', caret: 2 })
    expect(sanitizeWithCaret('1x23', 2)).toEqual({ value: '123', caret: 1 })
  })
})

describe('answer box editing in PracticeView', () => {
  it('keypad inserts in the middle and keeps the caret after it (touch)', async () => {
    const { wrapper, el } = await mountPractice(true)
    expect(el.getAttribute('inputmode')).toBe('none')
    await wrapper.find('.key[data-key="2"]').trigger('click')
    await wrapper.find('.key[data-key="5"]').trigger('click')
    expect(el.value).toBe('25')
    el.setSelectionRange(1, 1)
    await wrapper.find('.key[data-key="3"]').trigger('click')
    expect(el.value).toBe('235')
    expect(el.selectionStart).toBe(2)
    expect(document.activeElement).toBe(el)
    await wrapper.find('.key[data-key="4"]').trigger('click')
    expect(el.value).toBe('2345')
    wrapper.unmount()
  })

  it('keypad backspace deletes before the caret', async () => {
    const { wrapper, el } = await mountPractice(true)
    for (const k of ['1', '2', '3']) await wrapper.find(`.key[data-key="${k}"]`).trigger('click')
    el.setSelectionRange(2, 2)
    await wrapper.find('.key-back').trigger('click')
    expect(el.value).toBe('13')
    expect(el.selectionStart).toBe(1)
    wrapper.unmount()
  })

  it('keypad replaces a selection', async () => {
    const { wrapper, el } = await mountPractice(true)
    for (const k of ['1', '2', '3', '4']) await wrapper.find(`.key[data-key="${k}"]`).trigger('click')
    el.setSelectionRange(1, 3)
    await wrapper.find('.key[data-key="9"]').trigger('click')
    expect(el.value).toBe('194')
    expect(el.selectionStart).toBe(2)
    wrapper.unmount()
  })

  it('physical typing in the middle with an invalid character: sanitised, caret stays', async () => {
    const { wrapper, el } = await mountPractice(false)
    // the browser inserted "x7" after "1" in "12" → "1x72", caret after the 7
    el.value = '1x72'
    el.setSelectionRange(3, 3)
    await wrapper.find('input#answer').trigger('input')
    expect(el.value).toBe('172')
    expect(el.selectionStart).toBe(2)
    // a typographic minus in the middle becomes "-" without jumping to the end
    el.value = '1−72'
    el.setSelectionRange(2, 2)
    await wrapper.find('input#answer').trigger('input')
    expect(el.value).toBe('1-72')
    expect(el.selectionStart).toBe(2)
    wrapper.unmount()
  })

  it('a digit typed while focus is elsewhere goes to the remembered caret', async () => {
    const { wrapper, el } = await mountPractice(false)
    el.value = '15'
    await wrapper.find('input#answer').trigger('input')
    el.setSelectionRange(1, 1)
    el.blur()
    window.dispatchEvent(new KeyboardEvent('keydown', { key: '0' }))
    await flushPromises()
    expect(el.value).toBe('105')
    expect(el.selectionStart).toBe(2)
    wrapper.unmount()
  })
})
