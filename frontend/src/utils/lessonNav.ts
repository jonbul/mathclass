import type { Curriculum, Lesson, LessonNeighbour } from '@/api/types'

/**
 * "← Previous lesson" / "Next lesson →" at the end of a lesson (cycle 17, suggestion #7).
 * The lesson response carries `next` / `prev` (docs/API.md); an older API without them falls back
 * to the curriculum the app already has (same order, same `unlocked` flags).
 */
export type LockReason = 'stars' | 'world'

export interface LessonNavLink extends LessonNeighbour {
  /** Why a locked next lesson is locked: 2 stars here (same world) or the whole world / its exam. */
  reason?: LockReason
}

export interface LessonNav {
  prev: LessonNavLink | null
  next: LessonNavLink | null
}

function flatSkills(c: Curriculum | null | undefined) {
  const out: { id: number; worldId: number; title: LessonNeighbour['title']; unlocked: boolean }[] = []
  const worlds = [...(c?.worlds ?? [])].sort((a, b) => a.order - b.order)
  for (const w of worlds)
    for (const s of [...w.skills].sort((a, b) => a.order - b.order))
      out.push({ id: s.id, worldId: w.id, title: s.title, unlocked: s.unlocked })
  return out
}

export function lessonNav(skillId: number, lesson: Pick<Lesson, 'next' | 'prev'> | null, curriculum: Curriculum | null | undefined): LessonNav {
  const skills = flatSkills(curriculum)
  const at = skills.findIndex((s) => s.id === skillId)
  const derived = (d: -1 | 1): LessonNeighbour | null | undefined => {
    if (at < 0) return undefined // unknown here: show nothing rather than guess
    const s = skills[at + d]
    return s ? { skill_id: s.id, title: s.title, world_id: s.worldId, unlocked: s.unlocked } : null
  }
  const pick = (v: LessonNeighbour | null | undefined, d: -1 | 1) => (v === undefined ? derived(d) : v) ?? null
  const prev = pick(lesson?.prev, -1)
  const next = pick(lesson?.next, 1)
  let nextLink: LessonNavLink | null = next
  if (next && !next.unlocked) {
    const here = at >= 0 ? skills[at].worldId : undefined
    const there = next.world_id ?? skills.find((s) => s.id === next.skill_id)?.worldId
    nextLink = { ...next, reason: here !== undefined && there !== undefined && here !== there ? 'world' : 'stars' }
  }
  return { prev, next: nextLink }
}
