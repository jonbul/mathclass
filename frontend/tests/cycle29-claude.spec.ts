/**
 * Cycle 29 (owner request): done items in the /claude Roadmap show when they were deployed and in
 * which cycle; items without a date (older files) show nothing extra.
 */
import { afterEach, describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { applyLocale, i18n } from '@/i18n'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import ClaudeRoadmap from '@/components/claude/ClaudeRoadmap.vue'
import type { Plan } from '@/api/types'

const done = (id: string, extra: Partial<Plan> = {}): Plan => ({ id, title: id, description: '', priority: 'low', status: 'done', ...extra })

afterEach(() => applyLocale('en'))

describe('done plans show their deployment date', () => {
  it('shows date and cycle, or the date alone, and nothing without a date', () => {
    applyLocale('en')
    const plans = [
      done('w14', { done_at: '2026-12-10T11:24:00+00:00', cycle: 28, commit: '3a2aea7' }),
      done('nocycle', { done_at: '2026-12-09T20:40:00+00:00' }),
      done('old'),
    ]
    const w = mount(ClaudeRoadmap, { props: { plans, cycle: 29 }, global: { plugins: [i18n] } })
    const line = (id: string) => w.find(`[data-plan-id="${id}"] [data-testid="plan-deployed"]`)
    expect(line('w14').text()).toMatch(/^Deployed .*2026.* · cycle 28$/)
    expect(line('w14').find('time').attributes('datetime')).toBe('2026-12-10T11:24:00+00:00')
    expect(line('nocycle').text()).toMatch(/^Deployed .*2026/)
    expect(line('nocycle').text()).not.toContain('cycle')
    expect(line('old').exists()).toBe(false)
    w.unmount()
  })

  it('is translated in all 5 languages', () => {
    for (const l of [en, es, eu, ca, gl]) {
      const r = (l as any).claude.roadmap
      expect(r.deployed).toContain('{date}')
      expect(r.deployed).toContain('{n}')
      expect(r.deployedOn).toContain('{date}')
    }
    applyLocale('es')
    const w = mount(ClaudeRoadmap, { props: { plans: [done('a', { done_at: '2026-12-10T11:24:00+00:00', cycle: 28 })], cycle: 29 }, global: { plugins: [i18n] } })
    expect(w.find('[data-testid="plan-deployed"]').text()).toMatch(/^Desplegado el .* · ciclo 28$/)
    w.unmount()
  })
})
