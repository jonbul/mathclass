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

describe('an expression never needs sideways scrolling (general fit rule)', () => {
  const real = {
    sw: Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'scrollWidth'),
    cw: Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'clientWidth'),
  }
  afterEach(() => {
    for (const [k, d] of [['scrollWidth', real.sw], ['clientWidth', real.cw]] as const) {
      if (d) Object.defineProperty(HTMLElement.prototype, k, d)
      else delete (HTMLElement.prototype as unknown as Record<string, unknown>)[k]
    }
  })
  /** The box is 258 wide; its content is `base` wide at full size, scales with --m-fit, and wrapped pieces are `wrappedW`. */
  function measure(base: number, wrappedW: number) {
    Object.defineProperty(HTMLElement.prototype, 'clientWidth', { configurable: true, get() { return this.classList.contains('m-expr-box') ? 258 : 0 } })
    Object.defineProperty(HTMLElement.prototype, 'scrollWidth', {
      configurable: true,
      get() {
        if (!this.classList.contains('m-expr-box')) return 0
        const e = this.querySelector('.m-expr') as HTMLElement | null
        const fit = Number(e?.style.getPropertyValue('--m-fit') || 1)
        const pieces = this.querySelectorAll(':scope > .m-expr > .m-line').length
        return (pieces > 1 ? wrappedW : base) * fit
      },
    })
  }
  const settle = async () => { for (let i = 0; i < 6; i++) await new Promise((r) => setTimeout(r, 0)) }
  const show = async (text: string) => {
    const w = mount(MathText, { props: { text, display: true }, global: { plugins: [i18n] }, attachTo: document.body })
    await settle()
    return w
  }

  it('nothing overflows: untouched', async () => {
    measure(200, 100)
    const w = await show('4:25 + 30 min = ?')
    expect(w.get('.m-expr').attributes('style') ?? '').not.toContain('--m-fit')
    w.unmount()
  })
  it('overflows a little: the font steps down until it fits (never below 70%)', async () => {
    measure(282, 150)
    const w = await show('7:30 + 2 h 40 min = ?')
    const fit = Number((w.get('.m-expr').element as HTMLElement).style.getPropertyValue('--m-fit'))
    expect(fit).toBeLessThan(1)
    expect(fit).toBeGreaterThanOrEqual(0.7)
    expect(fit * 282).toBeLessThanOrEqual(258)
    expect(w.findAll('.m-expr > .m-line')).toHaveLength(1)
    w.unmount()
  })
  it('still too wide at the floor: breaks at top-level operators, never inside a number and its unit', async () => {
    measure(500, 200)
    const w = await show('3,61 € + 6,28 € + 7,46 € = ?')
    const lines = w.findAll('.m-expr > .m-line').map((l) => l.text())
    expect(lines.length).toBeGreaterThan(1)
    expect(lines.join('|')).toContain('+ 6,28 €')
    // every piece after the first starts with its operator; no piece is a bare unit
    for (const l of lines.slice(1)) expect(l).toMatch(/^[+=−×÷→]/)
    w.unmount()
  })
  it('splitAtOperators: operators start the next piece, commas end a piece, bars / units / brackets stay whole', async () => {
    const { splitAtOperators } = await import('@/utils/math')
    expect(splitAtOperators('a(n) = 7n − 6 = 92 → n = ?')).toEqual(['a(n)', '= 7n', '− 6', '= 92', '→ n', '= ?'])
    expect(splitAtOperators('19, 25, 31, ?')).toEqual(['19,', '25,', '31,', '?'])
    expect(splitAtOperators('■■■■■■□□□□□□')).toEqual(['■■■■■■□□□□□□'])
    expect(splitAtOperators('f(2 + 3) = 5')).toEqual(['f(2 + 3)', '= 5'])
    expect(splitAtOperators('8:05 + 30 min')).toEqual(['8:05', '+ 30 min'])
  })
  it('both question screens use this one component for the expression', () => {
    for (const f of ['views/PracticeView.vue', 'components/QuestionCard.vue']) expect(src(f)).toMatch(/<MathText :text="question\.expression"[^>]*display/)
  })
})
