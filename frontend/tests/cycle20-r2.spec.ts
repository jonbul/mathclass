/** Cycle 20 QA round 2: scrollable maths focusable only on overflow, lesson-link target size, Challenge dialog focus. */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { applyLocale, i18n } from '@/i18n'
import { LOCALES } from '@/api/types'
import { api } from '@/api/client'
import MathText from '@/components/MathText.vue'
import ChallengeDialog from '@/components/ChallengeDialog.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'

const src = (p: string) => readFileSync(resolve(process.cwd(), p), 'utf8')

beforeEach(() => {
  setActivePinia(createPinia())
  localStorage.clear()
  applyLocale('en')
})
afterEach(() => {
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

describe('scrollable maths is keyboard-focusable only when it overflows', () => {
  const widths = (scroll: number, client: number) => {
    vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockReturnValue(scroll)
    vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(client)
  }
  it('overflowing box gets tabindex, role and a localized label', () => {
    widths(600, 300)
    const w = mount(MathText, { props: { text: '12x + 7 = 3x + 100 - 5x', display: true }, global: { plugins: [i18n] } })
    const box = w.get('.m-expr-box')
    expect(box.attributes('tabindex')).toBe('0')
    expect(box.attributes('role')).toBe('group')
    expect(box.attributes('aria-label')).toBe(i18n.global.t('a11y.mathScroll'))
  })
  it('non-overflowing box has no Tab stop', () => {
    widths(300, 300)
    const w = mount(MathText, { props: { text: '1 + 2', display: true }, global: { plugins: [i18n] } })
    expect(w.get('.m-expr-box').attributes('tabindex')).toBeUndefined()
    expect(w.get('.m-expr-box').attributes('role')).toBeUndefined()
  })
  it('a long prose unit wraps at its spaces instead of scrolling (cycle 32)', () => {
    widths(600, 300)
    const w = mount(MathText, { props: { text: 'Solve 1234567 + 7654321 + 1234567 + 7654321 = x now' }, global: { plugins: [i18n] } })
    const u = w.find('.m-unit-wrap')
    expect(u.exists()).toBe(true)
    expect(w.find('.m-unit-long').exists()).toBe(false)
  })
  it('label exists in all 5 locales; Catalan uses typographic apostrophes', () => {
    for (const l of [en, es, eu, ca, gl]) expect((l as any).a11y.mathScroll).toBeTruthy()
    expect(LOCALES).toHaveLength(5)
    expect((ca as any).a11y.mathScroll).not.toContain("'")
  })
})

describe('lesson-link target size', () => {
  it('sits fully clear of the 76px node (left offset >= 38px)', () => {
    const css = src('src/views/LearnView.vue')
    const rule = css.match(/\.lesson-link \{[^}]*\}/)![0]
    const off = Number(rule.match(/left: calc\(50% \+ (\d+)px\)/)![1])
    expect(off).toBeGreaterThanOrEqual(38)
    expect(rule).toMatch(/width: 40px/)
    expect(rule).toMatch(/height: 40px/)
  })
})

describe('ChallengeDialog focus between steps', () => {
  it('moves focus to the heading on pick and back to the skill on Back', async () => {
    HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.setAttribute('open', '') }
    HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.removeAttribute('open') }
    vi.spyOn(api, 'duelSkills').mockResolvedValue([
      { id: 1, key: 's1', world_key: 'numbers', title: { en: 'Counting', es: 'a', eu: 'a', ca: 'a', gl: 'a' } },
    ] as never)
    const w = mount(ChallengeDialog, { props: { friend: 'bob' }, attachTo: document.body, global: { plugins: [i18n] } })
    await flushPromises()
    await w.get('[data-skill="1"]').trigger('click')
    await flushPromises()
    expect(document.activeElement?.id).toBe('ch-title')
    const back = w.findAll('button').find((b) => b.text() === i18n.global.t('duels.back'))!
    await back.trigger('click')
    await flushPromises()
    expect((document.activeElement as HTMLElement).dataset.skill).toBe('1')
  })
})

describe('locked world badge contrast (QA round 3)', () => {
  const lum = (hex: string) => {
    const c = hex.replace('#', '').match(/../g)!.map((h) => parseInt(h, 16) / 255)
    const l = c.map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
    return 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]
  }
  const ratio = (a: string, b: string) => {
    const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p)
    return (x + 0.05) / (y + 0.05)
  }

  it('white badge glyph on the locked badge colour is at least 4.5:1 in light and dark', () => {
    const css = src('src/styles/main.css')
    const values = [...css.matchAll(/--c-locked-badge:\s*(#[0-9a-fA-F]{6})/g)].map((m) => m[1])
    expect(values.length).toBe(2)
    for (const v of values) expect(ratio('#ffffff', v)).toBeGreaterThanOrEqual(4.5)
  })

  it('LearnView paints locked badges with the contrast-safe token', () => {
    const vue = src('src/views/LearnView.vue')
    const rule = vue.match(/\.world\.locked \.world-badge \{([^}]*)\}/)
    expect(rule).not.toBeNull()
    expect(rule![1]).toContain('var(--c-locked-badge)')
  })
})
