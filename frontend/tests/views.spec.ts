import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { i18n, applyLocale } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import ChangePasswordView from '@/views/ChangePasswordView.vue'
import PracticeView from '@/views/PracticeView.vue'
import { mockMatchMedia, routeFetch, user, type Route } from './helpers'
import type { Locale } from '@/api/types'

const Dummy = defineComponent({ template: '<div class="dummy" />' })

function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/profile', name: 'profile', component: Dummy },
      { path: '/login', name: 'login', component: Dummy },
      { path: '/change-password', name: 'change-password', component: ChangePasswordView },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: { template: '<div class="lesson-stub" />' } },
      {
        path: '/practice/:skillId(\\d+)',
        name: 'practice',
        component: PracticeView,
        props: (r) => ({ skillId: Number(r.params.skillId) }),
      },
    ],
  })
}

const App = defineComponent({ template: '<RouterView />' })

async function mountAt(path: string) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = makeRouter()
  router.push(path)
  await router.isReady()
  const auth = useAuthStore()
  auth.setUser(user() as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, router, auth }
}

function curriculum(stars: number, worldKey = 'w') {
  return {
    worlds: [
      {
        id: 1,
        key: worldKey,
        order: 1,
        title: { en: 'W', es: 'W', eu: 'W' },
        description: { en: '', es: '', eu: '' },
        unlocked: true,
        skills: [
          {
            id: 7,
            key: 's',
            order: 1,
            title: { en: 'Skill', es: 'Skill', eu: 'Skill' },
            description: { en: '', es: '', eu: '' },
            unlocked: true,
            stars,
            best_score: 10,
          },
        ],
      },
    ],
  }
}

const q = (i: number, kind: 'input' | 'choice' = 'input') => ({
  id: `q${i}`,
  index: i,
  kind,
  prompt: { en: 'Solve', es: 'Resuelve', eu: 'Ebatzi' },
  expression: `${i} + 1 = ?`,
  choices: kind === 'choice' ? ['1', '2', '3', '4'] : null,
})

function practiceRoutes(stars: number, kind: 'input' | 'choice' = 'input'): Route[] {
  return [
    { path: '/curriculum', body: curriculum(stars) },
    {
      method: 'POST',
      path: '/skills/7/sessions',
      body: { session_id: 's1', skill_id: 7, total: 2, questions: [q(0, kind), q(1, kind)] },
    },
    {
      method: 'POST',
      path: '/sessions/s1/answer',
      body: { correct: true, correct_answer: '1', explanation: null, answered: 1, correct_count: 1 },
    },
  ]
}

async function answerFirst(wrapper: ReturnType<typeof mount>) {
  await wrapper.find('input#answer').setValue('1')
  await wrapper.find('form.answer-form').trigger('submit')
  await flushPromises()
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
  // jsdom has no <dialog> API
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '')
  }
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.removeAttribute('open')
  }
})
afterEach(() => {
  vi.unstubAllGlobals()
  document.body.innerHTML = ''
})

describe('ChangePasswordView', () => {
  it.each<[Locale, string]>([
    ['en', 'Current password is incorrect.'],
    ['es', 'La contraseña actual no es correcta.'],
    ['eu', 'Oraingo pasahitza ez da zuzena.'],
    ['ca', 'La contrasenya actual no és correcta.'],
    ['gl', 'O contrasinal actual non é correcto.'],
  ])('shows the current-password message on invalid_credentials (%s)', async (loc, msg) => {
    applyLocale(loc)
    routeFetch([
      { method: 'POST', path: '/auth/change-password', status: 401, body: { error: 'invalid_credentials', message: 'x' } },
    ])
    const { wrapper } = await mountAt('/change-password')
    const inputs = wrapper.findAll('input[type="password"]')
    await inputs[0]!.setValue('wrongpass1')
    await inputs[1]!.setValue('newpass123')
    await inputs[2]!.setValue('newpass123')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    const alert = wrapper.find('[role="alert"]')
    expect(alert.text()).toContain(msg)
    expect(alert.text()).not.toContain(i18n.global.t('errors.invalid_credentials'))
    wrapper.unmount()
  })
})

describe('PracticeView', () => {
  it('shows +10 XP per correct answer on a skill not yet mastered', async () => {
    routeFetch(practiceRoutes(1))
    const { wrapper } = await mountAt('/practice/7')
    await answerFirst(wrapper)
    const badge = wrapper.find('.xp-float')
    expect(badge.text()).toBe('+10 XP')
    wrapper.unmount()
  })

  it('shows +2 XP when the skill already had 3 stars', async () => {
    routeFetch(practiceRoutes(3))
    const { wrapper } = await mountAt('/practice/7')
    await answerFirst(wrapper)
    expect(wrapper.find('.xp-float').text()).toBe('+2 XP')
    wrapper.unmount()
  })

  it('hides the keyboard hints on coarse-pointer devices', async () => {
    mockMatchMedia(true)
    routeFetch(practiceRoutes(0, 'choice'))
    const { wrapper } = await mountAt('/practice/7')
    expect(wrapper.find('.choice').exists()).toBe(true)
    expect(wrapper.find('.kbd-hint').exists()).toBe(false)
    expect(wrapper.find('.kbd').exists()).toBe(false)
    wrapper.unmount()
  })

  it('shows the keyboard hint with a fine pointer', async () => {
    routeFetch(practiceRoutes(0, 'choice'))
    const { wrapper } = await mountAt('/practice/7')
    expect(wrapper.find('.kbd-hint').exists()).toBe(true)
    wrapper.unmount()
  })

  it.each<[Locale, string]>([
    ['en', '.'],
    ['es', ','],
    ['eu', ','],
    ['ca', ','],
    ['gl', ','],
  ])('answer hint and keypad use the same decimal separator (%s)', async (loc, sep) => {
    applyLocale(loc)
    mockMatchMedia(true)
    routeFetch(practiceRoutes(0))
    const { wrapper } = await mountAt('/practice/7')
    expect(wrapper.find('#answer-hint').text()).toContain(`3${sep}5`)
    const keys = wrapper.findAll('.keypad .key').map((k) => k.text())
    expect(keys).toContain(sep)
    expect(keys).not.toContain(sep === '.' ? ',' : '.')
    wrapper.unmount()
  })

  it('asks before leaving mid-session through other navigation (router guard)', async () => {
    routeFetch(practiceRoutes(0))
    const { wrapper, router } = await mountAt('/practice/7')
    await answerFirst(wrapper)
    await router.push('/profile')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('practice')
    const dlg = wrapper.find('dialog')
    expect(dlg.attributes('open')).toBeDefined()
    // confirm → navigation goes to the originally requested page
    await dlg.findAll('button')[1]!.trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('profile')
    wrapper.unmount()
  })

  it('cancelling the leave dialog stays on the question', async () => {
    routeFetch(practiceRoutes(0))
    const { wrapper, router } = await mountAt('/practice/7')
    await answerFirst(wrapper)
    await router.push('/learn')
    await flushPromises()
    await wrapper.find('dialog').findAll('button')[0]!.trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('practice')
    expect(wrapper.find('dialog').attributes('open')).toBeUndefined()
    wrapper.unmount()
  })

  describe('between two practice pages (same route, different skill)', () => {
    function multiSkillRoutes(): Route[] {
      return [
        { path: '/curriculum', body: curriculum(0) },
        {
          method: 'POST',
          path: /^\/skills\/\d+\/sessions$/,
          body: { session_id: 's1', skill_id: 7, total: 2, questions: [q(0), q(1)] },
        },
        {
          method: 'POST',
          path: '/sessions/s1/answer',
          body: { correct: true, correct_answer: '1', explanation: null, answered: 1, correct_count: 1 },
        },
      ]
    }
    const starts = (calls: { method: string; path: string }[]) =>
      calls.filter((c) => c.method === 'POST' && /\/sessions$/.test(c.path)).map((c) => c.path)

    it('browser back /practice/2 → /practice/1 mid-session asks for confirmation', async () => {
      routeFetch(multiSkillRoutes())
      const { wrapper, router } = await mountAt('/practice/1')
      await router.push('/practice/2') // nothing answered yet: no question asked
      await flushPromises()
      expect(router.currentRoute.value.fullPath).toBe('/practice/2')
      await answerFirst(wrapper)
      router.back()
      await flushPromises()
      expect(router.currentRoute.value.fullPath).toBe('/practice/2')
      expect(wrapper.find('dialog').attributes('open')).toBeDefined()
      wrapper.unmount()
    })

    it('cancel stays on the current session; confirm goes to the other skill and starts it', async () => {
      const calls = routeFetch(multiSkillRoutes())
      const { wrapper, router } = await mountAt('/practice/2')
      await answerFirst(wrapper)
      await router.push('/practice/1')
      await flushPromises()
      expect(router.currentRoute.value.fullPath).toBe('/practice/2')
      const dlg = wrapper.find('dialog')
      expect(dlg.attributes('open')).toBeDefined()

      await dlg.findAll('button')[0]!.trigger('click') // cancel
      await flushPromises()
      expect(router.currentRoute.value.fullPath).toBe('/practice/2')
      expect(wrapper.find('.xp-float').exists()).toBe(true) // still on the answered question

      await router.push('/practice/1')
      await flushPromises()
      await wrapper.find('dialog').findAll('button')[1]!.trigger('click') // confirm
      await flushPromises()
      expect(router.currentRoute.value.fullPath).toBe('/practice/1')
      expect(starts(calls)).toEqual(['/skills/2/sessions', '/skills/1/sessions'])
      expect(wrapper.find('.xp-float').exists()).toBe(false) // fresh session
      wrapper.unmount()
    })
  })

  it('leaves without asking before the first answer', async () => {
    routeFetch(practiceRoutes(0))
    const { wrapper, router } = await mountAt('/practice/7')
    await router.push('/profile')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('profile')
    wrapper.unmount()
  })
})

describe('PracticeView — question input types (cycle 4)', () => {
  type Q = { input?: string; expression?: string; kind?: 'numeric' | 'choice'; choices?: string[] | null; prompt?: string }
  function routes(question: Q, worldKey = 'w', answer: Record<string, unknown> = {}): Route[] {
    const qq = {
      id: 'q0',
      index: 0,
      kind: question.kind ?? 'numeric',
      prompt: { en: question.prompt ?? 'Solve', es: 'Resuelve', eu: 'Ebatzi', ca: 'Resol', gl: 'Resolve' },
      expression: question.expression ?? '1 + 1 = ?',
      choices: question.choices ?? null,
      ...(question.input ? { input: question.input } : {}),
    }
    return [
      { path: '/curriculum', body: curriculum(0, worldKey) },
      { method: 'POST', path: '/skills/7/sessions', body: { session_id: 's1', skill_id: 7, total: 1, questions: [qq] } },
      {
        method: 'POST',
        path: '/sessions/s1/answer',
        body: { correct: false, correct_answer: '2', explanation: null, answered: 1, correct_count: 0, ...answer },
      },
    ]
  }
  const keyValues = (w: ReturnType<typeof mount>) => w.findAll('.keypad .key[data-key]').map((k) => k.attributes('data-key'))

  it.each<[string, string, string[], string[], string]>([
    ['fraction', 'fractions_decimals', ['/'], [':', '-', '.'], 'fraction'],
    ['ratio', 'percent_ratio', [':'], ['/', '-', '.'], 'ratio'],
    ['decimal', 'fractions_decimals', ['.'], ['/', ':', '-'], 'Write decimals like 3.5. Give all the decimals: only round if the question says so.'],
    ['integer', 'integers_powers', ['-'], ['/', ':', '.'], 'negatives'],
    ['integer', 'numbers', [], ['/', ':', '.', '-'], 'whole number'],
  ])('%s keypad (%s) shows the right keys and hint', async (input, world, has, hasNot, hint) => {
    mockMatchMedia(true)
    routeFetch(routes({ input }, world))
    const { wrapper } = await mountAt('/practice/7')
    const keys = keyValues(wrapper)
    for (const k of has) expect(keys).toContain(k)
    for (const k of hasNot) expect(keys).not.toContain(k)
    expect(wrapper.find('#answer-hint').text()).toContain(hint)
    wrapper.unmount()
  })

  it('typing with the keypad builds a ratio answer and sends it', async () => {
    mockMatchMedia(true)
    const calls = routeFetch(routes({ input: 'ratio', expression: '6:8' }, 'percent_ratio'))
    const { wrapper } = await mountAt('/practice/7')
    for (const k of ['3', ':', '4']) await wrapper.find(`.keypad .key[data-key="${k}"]`).trigger('click')
    expect((wrapper.find('input#answer').element as HTMLInputElement).value).toBe('3:4')
    await wrapper.find('form.answer-form').trigger('submit')
    await flushPromises()
    expect(calls.find((c) => c.path === '/sessions/s1/answer')?.body).toEqual({ question_id: 'q0', answer: '3:4', question_index: 0 })
    wrapper.unmount()
  })

  it('the minus key shows a minus sign and types a hyphen', async () => {
    mockMatchMedia(true)
    routeFetch(routes({ input: 'integer', expression: '−3 − 4 = ?' }, 'integers_powers'))
    const { wrapper } = await mountAt('/practice/7')
    const minus = wrapper.find('.keypad .key[data-key="-"]')
    expect(minus.text()).toBe('−')
    await minus.trigger('click')
    await wrapper.find('.keypad .key[data-key="7"]').trigger('click')
    expect((wrapper.find('input#answer').element as HTMLInputElement).value).toBe('-7')
    wrapper.unmount()
  })

  it('a physical ":" key types into the answer', async () => {
    routeFetch(routes({ input: 'ratio' }, 'percent_ratio'))
    const { wrapper } = await mountAt('/practice/7')
    ;(wrapper.find('.prompt').element as HTMLElement).focus()
    for (const key of ['2', ':', '5']) window.dispatchEvent(new KeyboardEvent('keydown', { key }))
    await flushPromises()
    expect((wrapper.find('input#answer').element as HTMLInputElement).value).toBe('2:5')
    wrapper.unmount()
  })

  it('without an input field falls back to the generic pad and hint', async () => {
    mockMatchMedia(true)
    routeFetch(routes({}))
    const { wrapper } = await mountAt('/practice/7')
    expect(keyValues(wrapper)).toEqual(['1', '2', '3', '4', '5', '6', '7', '8', '9', '-', '0', '.', '/'])
    expect(wrapper.find('.key-back').classes()).toContain('span-2')
    expect(wrapper.find('#answer-hint').text()).toBe('Whole numbers, decimals (3.5) or fractions (3/4)')
    wrapper.unmount()
  })

  it('renders fractions, powers and roots in the question, choices and feedback', async () => {
    routeFetch(
      routes(
        { kind: 'choice', input: 'choice', expression: '3/4 ? 2/3', prompt: 'Compare 3/4 and 2/3', choices: ['<', '=', '>'] },
        'fractions_decimals',
        { correct_answer: '>', explanation: { en: '3/4 = 9/12 and 2/3 = 8/12', es: '', eu: '', ca: '', gl: '' } },
      ),
    )
    const { wrapper } = await mountAt('/practice/7')
    expect(wrapper.find('.expression .m-frac').attributes('aria-label')).toBe('3 over 4')
    expect(wrapper.find('.prompt .m-frac').exists()).toBe(true)
    expect(wrapper.find('.expression').attributes('aria-label')).toBeUndefined()
    expect(wrapper.find('.keypad').exists()).toBe(false)
    await wrapper.findAll('.choice')[0]!.trigger('click')
    await flushPromises()
    expect(wrapper.findAll('.feedback .m-frac').map((f) => f.attributes('aria-label'))).toEqual([
      '3 over 4',
      '9 over 12',
      '2 over 3',
      '8 over 12',
    ])
    wrapper.unmount()
  })

  it('shows a fraction correct answer stacked and powers as superscripts', async () => {
    routeFetch(routes({ input: 'fraction', expression: '2^3 + √16 = ?' }, 'integers_powers', { correct_answer: '1/2' }))
    const { wrapper } = await mountAt('/practice/7')
    expect(wrapper.find('.expression sup').text()).toBe('3')
    expect(wrapper.find('.expression .m-sqrt').attributes('aria-label')).toBe('square root of 16')
    await wrapper.find('input#answer').setValue('1')
    await wrapper.find('form.answer-form').trigger('submit')
    await flushPromises()
    const ans = wrapper.find('.feedback .m-frac')
    expect(ans.attributes('aria-label')).toBe('1 over 2')
    expect(wrapper.find('.feedback').text()).toContain('The correct answer is')
    wrapper.unmount()
  })
})
