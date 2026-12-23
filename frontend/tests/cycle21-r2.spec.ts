/// Cycle 21 QA round 1: no spoken answer in exam / daily / duel; counting objects wrap in groups.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { announcement, clearAnnouncement, feedbackAnnouncement } from '@/composables/useAnnouncer'
import { countingRows, layoutExpression } from '@/utils/math'
import ExamView from '@/views/ExamView.vue'
import MathText from '@/components/MathText.vue'
import { mockMatchMedia, routeFetch, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const t = (k: string, p?: Record<string, unknown>) => String(i18n.global.t(k, p ?? {}))
const src = (f: string) => readFileSync(resolve(__dirname, '../src', f), 'utf8')

beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  clearAnnouncement()
})
afterEach(() => vi.unstubAllGlobals())

describe('feedbackAnnouncement hideAnswer', () => {
  it('says only "not quite" with hideAnswer, still the answer without it', () => {
    const r = { correct: false, correct_answer: '1/6' }
    expect(feedbackAnnouncement(t, 'en', r, { hideAnswer: true })).toBe('Not quite.')
    expect(feedbackAnnouncement(t, 'en', r, { hideAnswer: true, spokenAnswer: 'x' })).not.toContain('x')
    expect(feedbackAnnouncement(t, 'en', r)).toContain('1 over 6')
    expect(feedbackAnnouncement(t, 'en', { correct: true, correct_answer: null }, { hideAnswer: true })).toBe(t('practice.correct'))
  })
  it('exam, daily and duel all pass hideAnswer', () => {
    for (const v of ['Exam', 'Daily', 'Duel']) {
      // cycle 42: all three answer through useTimedPlay
      expect(src(`views/${v}View.vue`)).toMatch(/useTimedPlay</)
      const s = src(`views/${v}View.vue`) + src('composables/useTimedPlay.ts')
      expect(s).toMatch(/hideAnswer: true/)
      expect(s).not.toMatch(/speakInteractiveAnswer\(/)
    }
  })
})

describe('exam: wrong answer announcement and null correct_answer', () => {
  let w: VueWrapper | null = null
  afterEach(() => w?.unmount())
  for (const kind of ['choice', 'numeric']) {
    it(`${kind}: announces only "Not quite." and shows no "null"`, async () => {
      routeFetch([
        { path: '/curriculum', body: { worlds: [] } },
        { path: '/worlds/addition_subtraction/exam', body: { world_id: 2, world_key: 'addition_subtraction', has_exam: true, available: true, reason: null, passed: false, passed_at: null, retry_at: null, active_exam: null, total: 1, time_limit_minutes: 30, cooldown_hours: 24 } },
        { method: 'POST', path: '/worlds/addition_subtraction/exam/start', body: { exam_id: 'ex1', world_id: 2, world_key: 'addition_subtraction', total: 1, started_at: new Date().toISOString(), expires_at: new Date(Date.now() + 1800_000).toISOString(),
          questions: [{ id: 'q0', index: 0, skill_id: 6, kind, input: 'integer', prompt: L('Solve'), expression: '1/2 + 1/3 = ?', choices: kind === 'choice' ? ['1/6', '5/6'] : null, figure: null }] } },
        { method: 'POST', path: '/exams/ex1/answer', body: { correct: false, correct_answer: null, explanation: null, diagnosis: null, answered: 1, correct_count: 0 } },
      ])
      const pinia = createPinia()
      setActivePinia(pinia)
      const D = defineComponent({ template: '<div />' })
      const router = createRouter({ history: createMemoryHistory(), routes: [
        { path: '/learn', name: 'learn', component: D }, { path: '/badges', name: 'badges', component: D },
        { path: '/exam/:worldKey', name: 'exam', component: ExamView, props: (r) => ({ worldKey: String(r.params.worldKey) }) },
      ] })
      router.push('/exam/addition_subtraction')
      await router.isReady()
      useAuthStore().setUser(user() as never)
      w = mount(defineComponent({ template: '<RouterView />' }), { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
      await flushPromises()
      await w.get('[data-testid="exam-start"]').trigger('click')
      await flushPromises()
      if (kind === 'choice') await w.findAll('.choice')[0].trigger('click')
      else {
        await w.get('input.answer-input').setValue('7')
        await w.get('form.answer-form').trigger('submit')
      }
      await flushPromises()
      expect(announcement.value).toBe('Not quite.')
      expect(w.text()).not.toContain('null')
    })
  }
})

describe('counting objects wrap in groups', () => {
  it('detects repeated glyphs, groups of 5, two groups per row; maths untouched', () => {
    expect(countingRows('★★★★★ ★★★★★ ★★★')).toEqual([['★★★★★', '★★★★★'], ['★★★']])
    expect(countingRows('★★★★★★★★★★★★')).toEqual([['★★★★★', '★★★★★'], ['★★']])
    expect(countingRows('🍎🍎🍎🍎🍎🍎🍎')).toEqual([['🍎🍎🍎🍎🍎', '🍎🍎']])
    for (const x of ['★★★', '3 + 4 = ?', '1/2 + 1/3', '★ + ★★★★★★', '★★★★★★ = ?']) expect(countingRows(x)).toBeNull()
    expect(layoutExpression('3 + 4 = ?').counting).toBeUndefined()
  })
  it('renders rows of nowrap groups instead of one scrolling line', () => {
    const w = mount(MathText, { props: { text: '★★★★★ ★★★★★ ★★★★', display: true }, global: { plugins: [i18n] } })
    expect(w.findAll('.m-count-row')).toHaveLength(2)
    expect(w.findAll('.m-count-group').map((g) => g.text())).toEqual(['★★★★★', '★★★★★', '★★★★'])
    expect(w.find('.m-expr').exists()).toBe(false)
    const n = mount(MathText, { props: { text: '3 + 4 = ?', display: true }, global: { plugins: [i18n] } })
    expect(n.find('.m-count').exists()).toBe(false)
    expect(n.find('.m-expr').exists()).toBe(true)
    expect(src('components/MathText.vue')).toMatch(/\.m-count-row \{[^}]*flex-wrap: wrap/)
  })
})
