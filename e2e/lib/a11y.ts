// Accessibility helpers: axe scans, horizontal scroll, keyboard focus ring and dialog focus audits.
import AxeBuilder from '@axe-core/playwright'
import { expect, type Page, type TestInfo } from '@playwright/test'

export const AXE_TAGS = ['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa']
const FAILING = new Set(['serious', 'critical'])

export type AxeFinding = { state: string; id: string; impact: string; help: string; nodes: string[] }

/** Collects axe results over a test; `assertClean()` fails on any serious/critical violation. */
export class AxeAudit {
  scans = 0
  failing: AxeFinding[] = []
  other: AxeFinding[] = []

  private page: Page
  private info: TestInfo
  constructor(page: Page, info: TestInfo) {
    this.page = page
    this.info = info
  }

  async scan(state: string) {
    // let transitions (page, feedback, dialogs) finish so colours are final
    await this.page.waitForTimeout(350)
    // …and the longer entrances too (a slow runner may still be half-way): endless ones never finish
    await this.page.evaluate(() =>
      Promise.race([
        Promise.allSettled(
          document
            .getAnimations()
            .filter((a) => a.playState === 'running' && Number.isFinite(a.effect?.getComputedTiming().endTime as number))
            .map((a) => a.finished),
        ),
        new Promise((done) => setTimeout(done, 4000)),
      ]).then(() => undefined),
    )
    // scan from the top: axe's target-size check counts a target "obscured" by the sticky header
    // when the page happens to be scrolled under it (scroll position, not a layout problem)
    await this.page.evaluate(() => window.scrollTo(0, 0))
    const res = await new AxeBuilder({ page: this.page }).withTags(AXE_TAGS).analyze()
    this.scans++
    for (const v of res.violations) {
      const f: AxeFinding = {
        state,
        id: v.id,
        impact: v.impact ?? 'unknown',
        help: v.help,
        nodes: v.nodes.slice(0, 4).map((n) => `${n.target.join(' ')} :: ${(n.failureSummary ?? '').split('\n').slice(1, 2).join(' ').trim()}`),
      }
      ;(FAILING.has(f.impact) ? this.failing : this.other).push(f)
    }
  }

  async assertClean() {
    this.info.annotations.push(
      { type: 'axe-scans', description: String(this.scans) },
      { type: 'axe-serious', description: String(this.failing.length) },
      { type: 'axe-other', description: String(this.other.length) },
    )
    if (this.failing.length || this.other.length) {
      await this.info.attach('axe.json', {
        body: JSON.stringify({ failing: this.failing, other: this.other }, null, 2),
        contentType: 'application/json',
      })
    }
    const lines = this.failing.map((f) => `[${f.state}] ${f.impact} ${f.id}: ${f.help}\n    ${f.nodes.join('\n    ')}`)
    expect(lines, `axe serious/critical violations (${this.scans} scans)`).toEqual([])
  }
}

/** The page must not scroll sideways (390 px phones). */
export async function horizontalOverflow(page: Page): Promise<number> {
  return page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)
}

export type FocusStop = { el: string; ring: boolean; why: string }

/**
 * Tab through the page (up to `max` stops) and check every focused element shows a visible focus
 * ring: :focus-visible with an outline ≥ 2px (not "none"), or a box-shadow that focus adds.
 * Returns the stops in order (the first is expected to be the skip link).
 */
export async function tabStops(page: Page, max = 40): Promise<FocusStop[]> {
  await page.evaluate(() => {
    ;(document.activeElement as HTMLElement | null)?.blur?.()
    window.scrollTo(0, 0)
  })
  // start from the top of the document
  await page.locator('body').evaluate((b) => {
    b.setAttribute('tabindex', '-1')
    b.focus()
    b.removeAttribute('tabindex')
  })
  // remember every element's box-shadow at rest: a shadow only counts as a focus ring when focus
  // changes it (buttons have a resting shadow that is not a focus indicator)
  await page.evaluate(() => {
    for (const e of document.querySelectorAll<HTMLElement>('a, button, input, select, textarea, summary, [tabindex]')) {
      e.dataset.e2eRestShadow = getComputedStyle(e).boxShadow
    }
  })
  const stops: FocusStop[] = []
  const seen = new Set<string>()
  for (let i = 0; i < max; i++) {
    await page.keyboard.press('Tab')
    const s = await page.evaluate(() => {
      const e = document.activeElement as HTMLElement | null
      if (!e || e === document.body) return null
      if (!e.dataset.e2eStop) e.dataset.e2eStop = String(Math.random()).slice(2, 10)
      const cs = getComputedStyle(e)
      const fv = e.matches(':focus-visible')
      const ow = parseFloat(cs.outlineWidth) || 0
      const outline = cs.outlineStyle !== 'none' && ow >= 2 && cs.outlineColor !== 'transparent' && !/rgba\(.*,\s*0\)/.test(cs.outlineColor)
      const shadow = cs.boxShadow && cs.boxShadow !== 'none' && cs.boxShadow !== e.dataset.e2eRestShadow
      const r = e.getBoundingClientRect()
      const label = `${e.tagName.toLowerCase()}${e.id ? '#' + e.id : ''}${e.className && typeof e.className === 'string' ? '.' + e.className.trim().split(/\s+/).slice(0, 2).join('.') : ''} "${(e.getAttribute('aria-label') || e.textContent || '').trim().slice(0, 30)}"`
      return {
        key: e.dataset.e2eStop,
        el: label,
        ring: fv && (outline || !!shadow) && r.width > 0 && r.height > 0,
        why: `focus-visible=${fv} outline=${cs.outlineStyle} ${cs.outlineWidth} ${cs.outlineColor} shadow=${shadow ? 'yes' : 'no'} size=${Math.round(r.width)}x${Math.round(r.height)}`,
      }
    })
    if (!s) continue
    if (seen.has(s.key)) break // wrapped around
    seen.add(s.key)
    stops.push({ el: s.el, ring: s.ring, why: s.why })
  }
  return stops
}

/**
 * Open a dialog with `open` (keyboard), check focus stays inside on Tab / Shift+Tab, Esc closes it
 * and focus returns to the element that opened it.
 */
export async function auditDialog(page: Page, trigger: ReturnType<Page['locator']>, open: () => Promise<void>) {
  await trigger.evaluate((e) => e.setAttribute('data-e2e-trigger', '1'))
  await open()
  const dlg = page.locator('dialog[open], [role=dialog][aria-modal=true]').first()
  await expect(dlg).toBeVisible()
  const inside = () => page.evaluate(() => {
    const d = document.querySelector('dialog[open], [role=dialog][aria-modal=true]')
    return !!d && d.contains(document.activeElement)
  })
  const escapes: string[] = []
  if (!(await inside())) escapes.push('initial focus outside the dialog')
  for (const k of ['Tab', 'Tab', 'Tab', 'Tab', 'Tab', 'Tab', 'Shift+Tab', 'Shift+Tab', 'Shift+Tab', 'Shift+Tab', 'Shift+Tab', 'Shift+Tab', 'Shift+Tab']) {
    await page.keyboard.press(k)
    if (!(await inside())) escapes.push(`focus left the dialog after ${k}`)
  }
  await page.keyboard.press('Escape')
  await expect(dlg).toBeHidden()
  const returned = await page.evaluate(() => document.activeElement?.getAttribute('data-e2e-trigger') === '1')
  await trigger.evaluate((e) => e.removeAttribute('data-e2e-trigger')).catch(() => undefined)
  return { escapes: [...new Set(escapes)], returned }
}
