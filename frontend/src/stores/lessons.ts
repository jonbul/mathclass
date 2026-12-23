import { defineStore } from 'pinia'
import { ref } from 'vue'
import { api, ApiError } from '@/api/client'
import type { Lesson, LessonNeighbour, RealLifeEntry } from '@/api/types'
import { useCurriculumStore } from './curriculum'
import { useOfflineStore } from './offline'

/** Lessons are static content: fetch each once per page load. */
export const useLessonsStore = defineStore('lessons', () => {
  const cache = ref<Record<number, Lesson>>({})
  const inflight = new Map<number, Promise<Lesson>>()
  /** Skills whose lesson was opened in this page load (survives curriculum reloads). */
  const seenLocally = new Set<number>()

  function load(skillId: number): Promise<Lesson> {
    const hit = cache.value[skillId]
    if (hit) return Promise.resolve(hit)
    let p = inflight.get(skillId)
    if (!p) {
      p = api
        .lesson(skillId)
        .catch(async (e) => {
          // cycle 41: with no connection, the copy saved with the offline pack
          if (e instanceof ApiError && e.code === 'network') {
            const saved = await useOfflineStore().cachedLesson(skillId)
            if (saved) return saved
          }
          throw e
        })
        .then((l) => {
          cache.value = { ...cache.value, [skillId]: normalizeLesson(l, skillId) }
          return cache.value[skillId]
        })
        .finally(() => inflight.delete(skillId))
      inflight.set(skillId, p)
    }
    return p
  }

  /**
   * Remember that the lesson was seen: locally right away (so practice never bounces back to the
   * lesson, even if the request fails) and on the server (best effort).
   */
  async function markSeen(skillId: number) {
    const curriculum = useCurriculumStore()
    const found = curriculum.findSkill(skillId)
    const already = found?.skill.lesson_seen === true
    if (found) found.skill.lesson_seen = true
    seenLocally.add(skillId)
    if (already) return
    try {
      await api.lessonSeen(skillId)
    } catch {
      /* best effort: the local flag already prevents a loop */
    }
  }

  const wasSeen = (skillId: number) => seenLocally.has(skillId)

  return { cache, load, markSeen, wasSeen }
})

/** Fill missing arrays so the view never crashes on partial content. */
export function normalizeLesson(l: Partial<Lesson> | null | undefined, skillId: number): Lesson {
  const ex = l?.example
  return {
    skill_id: l?.skill_id ?? skillId,
    title: l?.title ?? ({} as Lesson['title']),
    intro: l?.intro ?? ({} as Lesson['intro']),
    steps: Array.isArray(l?.steps) ? l.steps : [],
    example: {
      prompt: ex?.prompt ?? null,
      expression: ex?.expression ?? '',
      figure: ex?.figure ?? null,
      steps: Array.isArray(ex?.steps) ? ex.steps : [],
      answer: ex?.answer ?? '',
    },
    tips: Array.isArray(l?.tips) ? l.tips : [],
    common_mistakes: Array.isArray(l?.common_mistakes) ? l.common_mistakes : [],
    next: neighbour(l?.next),
    prev: neighbour(l?.prev),
    related: Array.isArray(l?.related) ? l.related.map(neighbour).filter((n): n is LessonNeighbour => !!n) : [],
    real_life: realLife(l?.real_life),
    real_life_icon: typeof l?.real_life_icon === 'string' && l.real_life_icon.trim() ? l.real_life_icon.trim() : null,
  }
}

const hasText = (v: unknown): boolean =>
  typeof v === 'string' ? !!v.trim() : !!v && typeof v === 'object' && Object.values(v).some((x) => typeof x === 'string' && !!x.trim())

/** Entries with a text only; an example needs both a question and an answer (older lessons: `[]`). */
function realLife(raw: unknown): RealLifeEntry[] {
  if (!Array.isArray(raw)) return []
  const out: RealLifeEntry[] = []
  for (const e of raw as Partial<RealLifeEntry>[]) {
    if (!e || typeof e !== 'object' || !hasText(e.text)) continue
    const ex = e.example
    const ok = !!ex && typeof ex === 'object' && hasText(ex.question) && hasText(ex.answer)
    out.push({ text: e.text!, example: ok ? { question: ex!.question, answer: ex!.answer } : null })
  }
  return out
}

/** A well-formed neighbour, `null` (none), or `undefined` (absent or broken: older API → derive it). */
function neighbour(n: unknown): LessonNeighbour | null | undefined {
  if (n === null) return null
  if (!n || typeof n !== 'object') return undefined
  const o = n as Partial<LessonNeighbour>
  if (typeof o.skill_id !== 'number') return undefined
  return {
    skill_id: o.skill_id,
    title: o.title ?? ({} as LessonNeighbour['title']),
    ...(typeof o.world_id === 'number' ? { world_id: o.world_id } : {}),
    unlocked: o.unlocked === true,
  }
}

/**
 * Open the lesson before practising? Only when the server says explicitly that it was never seen
 * (older APIs without `lesson_seen` never redirect) and it wasn't opened in this page load.
 */
export function shouldAutoOpenLesson(skill: { lesson_seen?: boolean } | null | undefined, seenLocally: boolean): boolean {
  return !!skill && skill.lesson_seen === false && !seenLocally
}
