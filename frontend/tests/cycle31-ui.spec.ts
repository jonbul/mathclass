/**
 * Cycle 31 — slider value above the thumb (item 4), low-resolution layout and units that stay with
 * their number (item 3), the exam wording "Skipped by exam" in five languages (item 6), the Infra agent (item 7).
 */
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { applyLocale, i18n } from '@/i18n'
import { AGENT_NAMES } from '@/api/types'
import { bindUnits } from '@/utils/math'
import MathText from '@/components/MathText.vue'
import NumberLineInput from '@/components/NumberLineInput.vue'
import MatchInput from '@/components/MatchInput.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'

const src = (p: string) => readFileSync(resolve(process.cwd(), 'src', p), 'utf8')
const LOCALES = { en, es, eu, ca, gl }
beforeEach(() => applyLocale('en'))
afterEach(() => (document.body.innerHTML = ''))

describe('number line: value above the thumb (item 4)', () => {
  const mountLine = (extra: Record<string, unknown> = {}) =>
    mount(NumberLineInput, {
      props: { data: { min: '0', max: '10', step: '1', labels: ['0', '10'] }, feedback: null, submitting: false, ...extra },
      global: { plugins: [i18n] },
      attachTo: document.body,
    })

  it('shows no bubble until the marker is placed, then the value in a bubble inside the thumb', async () => {
    const w = mountLine()
    expect(w.find('[data-testid="nl-bubble"]').exists()).toBe(false)
    await w.get('[role="slider"]').trigger('keydown', { key: 'End' })
    const b = w.get('[data-testid="nl-bubble"]')
    expect(b.text()).toBe('10')
    expect(b.classes()).toContain('edge-r')
    await w.get('[role="slider"]').trigger('keydown', { key: 'Home' })
    expect(w.get('[data-testid="nl-bubble"]').text()).toBe('0')
    expect(w.get('[data-testid="nl-bubble"]').classes()).toContain('edge-l')
    await w.get('[role="slider"]').trigger('keydown', { key: 'ArrowRight' })
    await w.get('[role="slider"]').trigger('keydown', { key: 'PageUp' })
    expect(w.get('[data-testid="nl-bubble"]').classes()).not.toContain('edge-l')
    w.unmount()
  })

  it('stays announced for screen readers through the slider (the bubble itself is aria-hidden)', async () => {
    const w = mountLine()
    await w.get('[role="slider"]').trigger('keydown', { key: 'End' })
    expect(w.get('[data-testid="nl-bubble"]').attributes('aria-hidden')).toBe('true')
    expect(w.get('[role="slider"]').attributes('aria-valuetext')).toBe('10')
    expect(w.get('[data-testid="nl-value"]').text()).toContain('10')
    w.unmount()
  })

  it('the bubble sits above the thumb and leaves room above the line', () => {
    const css = src('components/NumberLineInput.vue')
    expect(/\.nl-bubble \{[^}]*bottom: calc\(100% \+ 8px\)/.test(css)).toBe(true)
    expect(/\.nl-area \{[^}]*padding: 3rem 0/.test(css)).toBe(true)
  })
})

describe('units stay with their number (item 3)', () => {
  it('binds a number to its unit with a no-break space, nothing else', () => {
    expect(bindUnits('8:05 + 30 min')).toBe('8:05 + 30 min')
    expect(bindUnits('5 cm, 3 kg and 20 €')).toBe('5 cm, 3 kg and 20 €')
    expect(bindUnits('3 x 4 = 12')).toBe('3 x 4 = 12')
    expect(bindUnits('2 minutes')).toBe('2 minutes')
    expect(bindUnits('30 minutos')).toBe('30 minutos')
  })

  it('MathText and a match item never break between "30" and "min"', () => {
    const t = mount(MathText, { props: { text: '8:05 + 30 min' }, global: { plugins: [i18n] } })
    expect(t.text()).toBe('8:05 + 30 min')
    const m = mount(MatchInput, {
      props: { data: { left: ['12:55 + 10 min', '8:05 + 30 min'], right: ['1:05', '8:35'] }, feedback: null, submitting: false },
      global: { plugins: [i18n] },
    })
    const items = m.findAll('.mt-left .mt-val').map((e) => e.text())
    expect(items).toEqual(['12:55 + 10 min', '8:05 + 30 min'])
  })
})

describe('low-resolution layout rules (item 3)', () => {
  const files = ['views/PracticeView.vue', 'components/QuestionCard.vue']
  it.each(files)('%s shrinks at <=380px and on short screens', (f) => {
    const css = src(f)
    expect(css).toMatch(/@media \(max-width: 380px\)/)
    expect(css).toMatch(/@media \(max-height: 640px\)/)
    expect(css).toMatch(/\.expression \{\s*font-size: clamp\(1\.7rem/)
    expect(css).toMatch(/min\(100%, 96px\)/)
  })
  it('match items get smaller on narrow screens and keep wrapping inside their box', () => {
    const css = src('components/MatchInput.vue')
    expect(css).toMatch(/@media \(max-width: 380px\)[\s\S]*\.mt-item \{[^}]*font-size: 1rem/)
    expect(css).toMatch(/\.mt-val \{[^}]*overflow-wrap: anywhere/)
  })
  it('the sticky header scrolls away on short screens so the buttons stay reachable', () => {
    expect(src('components/AppHeader.vue')).toMatch(/@media \(max-height: 640px\)\s*\{\s*\.header \{\s*position: static/)
  })
})

describe('exam wording (item 6)', () => {
  it('"Skipped by exam" in five languages (Catalan with the typographic apostrophe)', () => {
    expect(en.exam.unlockedPill).toBe('Skipped by exam')
    expect(es.exam.unlockedPill).toBe('Saltado por examen')
    expect(ca.exam.unlockedPill).toBe('Saltat per examen')
    expect(eu.exam.unlockedPill).toBe('Azterketaz saltatuta')
    expect(gl.exam.unlockedPill).toBe('Saltado por exame')
    for (const l of Object.values(LOCALES)) {
      expect(JSON.stringify(l.exam)).not.toMatch(/Opened by exam|Abierto por examen|Obert per examen/)
      expect('firstWorld' in l.exam).toBe(false)
    }
    expect(ca.exam.notAvailable).toContain('’')
    expect(JSON.stringify(ca.exam)).not.toContain("'")
  })
})

describe('Infra agent (item 7)', () => {
  it('five agents in team order, named in every language', () => {
    expect(AGENT_NAMES).toEqual(['manager', 'backend', 'frontend', 'tester', 'infra'])
    for (const l of Object.values(LOCALES)) for (const n of AGENT_NAMES) expect(l.claude.agent[n]).toBeTruthy()
  })
})

describe('long expressions at 320 px (QA findings)', () => {
  it('a 12-square bar is measured wide enough to be shrunk to fit (never hidden under the scroll fade)', async () => {
    const { textWidth, widthClass } = await import('@/utils/math')
    // 258 px box at 320: the font may not exceed 258 / (width * 0.64) per cell
    expect(textWidth('■■■■■■□□□□□□')).toBeGreaterThanOrEqual(16)
    expect(widthClass(textWidth('■■■■■■□□□□□□'))).toBe('m-w-18')
  })
  it('a sequence of six terms wraps after its commas, "?" stays visible as its own unit', async () => {
    const { layoutExpression } = await import('@/utils/math')
    const l = layoutExpression('19, 25, 31, 37, 43, ?')
    expect(l.lines.map((x) => x.text)).toEqual(['19,', '25,', '31,', '37,', '43,', '?'])
    // short lists and pairs stay whole
    expect(layoutExpression('1, 2, 3').lines).toHaveLength(1)
    expect(layoutExpression('(1, 3), (3, 7)').lines).toHaveLength(1)
  })
})

describe('lesson dialog (QA a11y finding)', () => {
  it('has no alert while nothing failed (closed dialog, nothing loaded)', async () => {
    const LessonDialog = (await import('@/components/LessonDialog.vue')).default
    const w = mount(LessonDialog, { props: { skillId: 1, open: false }, global: { plugins: [createPinia(), i18n] } })
    expect(w.find('[role="alert"]').exists()).toBe(false)
    expect(w.find('.ld-error').exists()).toBe(false)
  })
})
