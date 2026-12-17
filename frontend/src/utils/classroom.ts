import { ApiError } from '@/api/client'
import type { AssignmentStatus, Pupil, PupilAssignment, TeacherAssignment } from '@/api/types'

/**
 * Classroom mode (cycle 33, docs/API.md → Classroom): pure helpers for the teacher pages, the
 * pupil's Profile → Classes card and the Learn page's "Assigned" strip.
 */

/** The server's join-code alphabet (no I L O 0 1). */
export const CODE_ALPHABET = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789'
export const CODE_LENGTH = 8
export const NAME_MAX = 40

/** What the server does with a typed code: trim, drop spaces and dashes, uppercase. */
export function normalizeCode(raw: string): string {
  return String(raw ?? '')
    .replace(/[\s-]+/g, '')
    .toUpperCase()
}

/** 8 characters of the alphabet after normalising. */
export function isValidCode(raw: string): boolean {
  const c = normalizeCode(raw)
  return c.length === CODE_LENGTH && [...c].every((ch) => CODE_ALPHABET.includes(ch))
}

/** "K7QX2MPA" → "K7QX-2MPA" (easier to read aloud and copy). */
export function formatCode(code: string | null | undefined): string {
  const c = normalizeCode(code ?? '')
  return c.length === CODE_LENGTH ? `${c.slice(0, 4)}-${c.slice(4)}` : c
}

const NAME_RE = /^[\p{L}\p{M}\p{N} \-_.'’()ºª#]+$/u
/**
 * Client-side check of a class name (the server also blocks rude words): trimmed, 1–40
 * characters, letters / digits / single spaces / `- _ . ' ’ ( ) º ª #`.
 */
export function isValidClassName(raw: string): boolean {
  const n = String(raw ?? '').trim()
  const len = [...n].length
  return len >= 1 && len <= NAME_MAX && !/ {2}/.test(n) && NAME_RE.test(n)
}

// ---- pupils table ----
export type PupilSort = 'username' | 'level' | 'stars' | 'last_active' | 'world' | 'sessions'
export const PUPIL_SORTS: PupilSort[] = ['username', 'level', 'stars', 'last_active', 'world', 'sessions']
export type SortDir = 'asc' | 'desc'
/** Numbers and dates read best biggest / newest first. */
export const DEFAULT_DIR: Record<PupilSort, SortDir> = {
  username: 'asc',
  level: 'desc',
  stars: 'desc',
  last_active: 'desc',
  world: 'desc',
  sessions: 'desc',
}

const byName = (a: Pupil, b: Pupil) => a.username.toLowerCase().localeCompare(b.username.toLowerCase())

/**
 * Sort a copy of the pupils. `worldOrder` maps a world key to its curriculum position (unknown
 * worlds and "none" sort first in ascending order). Ties fall back to the username (A→Z).
 */
export function sortPupils(list: Pupil[], key: PupilSort, dir: SortDir, worldOrder: Record<string, number> = {}): Pupil[] {
  const val = (p: Pupil): number | string => {
    switch (key) {
      case 'level':
        return p.level
      case 'stars':
        return p.stars_total
      case 'last_active':
        return p.last_active_date ?? ''
      case 'world':
        return p.current_world ? (worldOrder[p.current_world] ?? 0) : -1
      case 'sessions':
        return p.sessions_this_week
      default:
        return p.username.toLowerCase()
    }
  }
  const sign = dir === 'asc' ? 1 : -1
  return [...list].sort((a, b) => {
    const x = val(a)
    const y = val(b)
    const c = typeof x === 'number' && typeof y === 'number' ? x - y : String(x).localeCompare(String(y))
    return c !== 0 ? c * sign : byName(a, b)
  })
}

// ---- dates ----
/** Today as YYYY-MM-DD in the device's time zone. */
export function todayIso(now: Date = new Date()): string {
  const p = (n: number) => String(n).padStart(2, '0')
  return `${now.getFullYear()}-${p(now.getMonth() + 1)}-${p(now.getDate())}`
}
/** A YYYY-MM-DD date as a noon timestamp, so formatting never shifts it to the day before. */
export function dayAsIso(day: string | null | undefined): string | null {
  return day && /^\d{4}-\d{2}-\d{2}$/.test(day) ? `${day}T12:00:00` : day ?? null
}
/** An open assignment past its due date. */
export function isOverdue(due: string | null | undefined, today = todayIso()): boolean {
  return !!due && due < today
}
/** Latest due date the server accepts (today + 365 days). */
export function maxDueDate(now: Date = new Date()): string {
  const d = new Date(now.getTime())
  d.setDate(d.getDate() + 365)
  return todayIso(d)
}

// ---- assignments ----
/** Where tapping a pupil's assignment goes: the skill (map rules apply) or the world's exam. */
export function assignmentTarget(a: Pick<PupilAssignment, 'kind' | 'skill_id' | 'world_key'>):
  | { name: 'practice'; params: { skillId: string } }
  | { name: 'exam'; params: { worldKey: string } }
  | null {
  if (a.kind === 'exam') return a.world_key ? { name: 'exam', params: { worldKey: a.world_key } } : null
  return a.skill_id != null ? { name: 'practice', params: { skillId: String(a.skill_id) } } : null
}

/** Open first, then done; the server's order (due date, created) is kept within each group. */
export function stripOrder(list: PupilAssignment[]): PupilAssignment[] {
  return [...list.filter((a) => a.status !== 'done'), ...list.filter((a) => a.status === 'done')]
}

export function openCount(list: Pick<PupilAssignment, 'status'>[]): number {
  return list.filter((a) => a.status !== 'done').length
}

export function totalPupils(a: Pick<TeacherAssignment, 'counts'>): number {
  const c = a.counts ?? { not_started: 0, in_progress: 0, done: 0 }
  return (c.not_started ?? 0) + (c.in_progress ?? 0) + (c.done ?? 0)
}

export const STATUS_KEY: Record<AssignmentStatus, string> = {
  not_started: 'classes.statusNotStarted',
  in_progress: 'classes.statusInProgress',
  done: 'classes.statusDone',
}

// ---- what the teacher sees (join confirm) ----
/** `shared` keys of POST /classes/preview → the fixed text of each (5 languages). */
export const SHARED_TEXT: Record<string, string> = {
  username: 'classes.seeUsername',
  // cycle 40: the avatar is named together with the username (one line)
  avatar: 'classes.seeUsername',
  level: 'classes.seeLevel',
  stars_total: 'classes.seeStars',
  last_active_date: 'classes.seeActive',
  current_world: 'classes.seeWorld',
  sessions_this_week: 'classes.seeSessions',
  weak_skills: 'classes.seeWeak',
  skill_stars: 'classes.seeSkillStars',
  skill_accuracy: 'classes.seeSkillAccuracy',
  assignment_status: 'classes.seeAssignments',
}
/** The text keys to list, in the server's order; the full list when the server sends none. */
export function sharedTextKeys(shared: string[] | null | undefined): string[] {
  const keys = (Array.isArray(shared) && shared.length ? shared : Object.keys(SHARED_TEXT))
    .map((k) => SHARED_TEXT[k])
    .filter((k): k is string => !!k)
  return [...new Set(keys)]
}

// ---- errors ----
/**
 * i18n key + params for a classroom error: the `limit_reached` limits get their own wording with
 * the server's `max`; anything else → null (the generic `errors.<code>` text is used).
 */
export function classroomErrorText(e: unknown): { key: string; params: Record<string, unknown> } | null {
  if (!(e instanceof ApiError) || e.code !== 'limit_reached') return null
  const max = typeof e.extra.max === 'number' ? e.extra.max : ''
  const key =
    {
      teacher_classes: 'classes.limitReached',
      joined_classes: 'classes.maxClasses',
      class_pupils: 'classes.classFull',
      open_assignments: 'classes.assignLimit',
    }[e.field('limit') ?? ''] ?? 'errors.limit_reached'
  return { key, params: { max } }
}
