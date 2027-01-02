/**
 * World skip exams (cycle 11, docs/API.md "World exams"): pure helpers for the map card and the
 * exam screen. A world's exam needs 12/12; a fail starts a 24 h cooldown per world.
 */
import type { ExamSession, ExamStatus } from '@/api/types'

/** What the map's exam card shows for a world. `hidden`: no card at all. */
export type ExamCardState =
  | 'hidden'
  | 'available'
  | 'cooldown'
  | 'passed'
  | 'review'
  | 'in_progress'
  | 'other_in_progress'
  | 'not_available'

/**
 * Card state from the world's `exam` status. Worlds without an exam (world 1, older APIs) and
 * worlds finished by stars show nothing unless the exam can be repeated (cycle 58: `review`); a passed
 * exam shows "Passed ✓".
 */
export function examCardState(exam: ExamStatus | null | undefined): ExamCardState {
  if (!exam || !exam.has_exam) return 'hidden'
  if (exam.review === 'in_progress') return 'in_progress'
  if (exam.passed || exam.reason === 'passed') return 'passed'
  if (exam.review) return 'review'
  if (exam.available || exam.reason == null) return 'available'
  switch (exam.reason) {
    case 'first_world':
    case 'already_unlocked':
      return 'hidden'
    case 'in_progress':
      return 'in_progress'
    case 'other_exam_in_progress':
      return 'other_in_progress'
    case 'cooldown':
      return exam.retry_at ? 'cooldown' : 'not_available'
    default:
      // previous_world_locked and any future reason
      return 'not_available'
  }
}

/** Milliseconds from `now` until `iso` (0 when past or invalid). */
export function msUntil(iso: string | null | undefined, now: number): number {
  if (!iso) return 0
  const t = Date.parse(iso)
  if (!Number.isFinite(t)) return 0
  return Math.max(0, t - now)
}

/** Hours / minutes / seconds of a countdown (rounded UP to whole seconds so it never shows 0 early). */
export function countdownParts(ms: number): { h: number; m: number; s: number } {
  const total = Math.max(0, Math.ceil((Number.isFinite(ms) ? ms : 0) / 1000))
  return { h: Math.floor(total / 3600), m: Math.floor((total % 3600) / 60), s: total % 60 }
}

const pad = (n: number) => String(n).padStart(2, '0')

/** Countdown clock: "23:04:05" with hours, "04:05" below an hour. */
export function formatCountdown(ms: number): string {
  const { h, m, s } = countdownParts(ms)
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${pad(m)}:${pad(s)}`
}

/** Under five minutes left on the exam clock: the timer turns urgent. */
export const URGENT_MS = 5 * 60 * 1000

// ---------------------------------------------------------------- resume
/*
 * The review endpoint used to resume a running exam does not document `kind`/`choices`/`input`,
 * so the questions as started are kept on this device until the exam ends.
 */
const KEY = 'mathclass.exam.'

export function saveExam(e: ExamSession) {
  try {
    localStorage.setItem(KEY + e.exam_id, JSON.stringify(e))
  } catch {
    /* storage full / disabled: resuming falls back to the review */
  }
}

export function loadExam(examId: string): ExamSession | null {
  try {
    const raw = localStorage.getItem(KEY + examId)
    if (!raw) return null
    const e = JSON.parse(raw) as ExamSession
    return e && e.exam_id === examId && Array.isArray(e.questions) ? e : null
  } catch {
    return null
  }
}

export function forgetExam(examId: string) {
  try {
    localStorage.removeItem(KEY + examId)
  } catch {
    /* ignore */
  }
}

/** Remove every exam kept on this device (after deleting the account, cycle 15). */
export function forgetAllExams(storage: Storage | undefined = typeof localStorage !== 'undefined' ? localStorage : undefined) {
  if (!storage) return
  try {
    const keys: string[] = []
    for (let i = 0; i < storage.length; i++) {
      const k = storage.key(i)
      if (k?.startsWith(KEY)) keys.push(k)
    }
    keys.forEach((k) => storage.removeItem(k))
  } catch {
    /* ignore */
  }
}
