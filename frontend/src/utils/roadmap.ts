/**
 * /claude page (cycle 23): the tab menu and the roadmap built from plans.json.
 * plans.json order is meaningful (the Manager orders the file), so nothing here sorts by priority.
 */
import type { Plan } from '@/api/types'

export const CLAUDE_TABS = ['status', 'roadmap', 'suggestions', 'history', 'teachers'] as const
export type ClaudeTab = (typeof CLAUDE_TABS)[number]

/** `#roadmap` → 'roadmap'; empty or unknown hash → 'status' (the default tab). */
export function tabFromHash(hash: string | null | undefined): ClaudeTab {
  const h = String(hash ?? '').replace(/^#/, '').trim().toLowerCase()
  return (CLAUDE_TABS as readonly string[]).includes(h) ? (h as ClaudeTab) : 'status'
}

export type RoadmapGroup = 'now' | 'next' | 'ideas' | 'done'

/** in_progress → now, planned → next, done → done; `idea` and anything unknown → ideas. */
export function planGroup(status: unknown): RoadmapGroup {
  const s = String(status ?? '')
    .trim()
    .toLowerCase()
    .replace(/[\s-]+/g, '_')
  if (s === 'in_progress') return 'now'
  if (s === 'planned') return 'next'
  if (s === 'done') return 'done'
  return 'ideas'
}

export interface NextItem {
  plan: Plan
  /** Tentative cycle number, null when the current cycle is unknown. */
  cycle: number | null
}

export interface Roadmap {
  now: Plan[]
  next: NextItem[]
  ideas: Plan[]
  /** Newest first (the file lists them oldest first). */
  done: Plan[]
}

/**
 * Group plans in file order. Next items get "≈ cycle N": current cycle + 1 + their position (0-based).
 * status.cycle is the cycle in progress, or the last one finished while idle — taken either way.
 */
export function buildRoadmap(plans: readonly Plan[] | null | undefined, cycle: number | null | undefined): Roadmap {
  const out: Roadmap = { now: [], next: [], ideas: [], done: [] }
  const planned: Plan[] = []
  for (const p of Array.isArray(plans) ? plans : []) {
    if (!p || typeof p !== 'object') continue
    const g = planGroup(p.status)
    if (g === 'next') planned.push(p)
    else out[g].push(p)
  }
  const base = typeof cycle === 'number' && Number.isFinite(cycle) && cycle > 0 ? Math.floor(cycle) : null
  out.next = planned.map((plan, i) => ({ plan, cycle: base === null ? null : base + 1 + i }))
  out.done.reverse()
  return out
}
