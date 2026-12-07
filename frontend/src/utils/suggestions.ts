import { APPLIED_VERSION_MAX, SUGGESTION_MAX, SUGGESTION_MIN, type Suggestion, type SuggestionStatus } from '@/api/types'

/** Length as the server counts it: characters (code points) after trimming. */
export function suggestionLength(text: string): number {
  return [...text.trim()].length
}

export type SuggestionProblem = 'tooShort' | 'tooLong' | null

/** Client-side check mirroring the API rule (10–1000 characters after trim). */
export function suggestionProblem(text: string): SuggestionProblem {
  const n = suggestionLength(text)
  if (n < SUGGESTION_MIN) return 'tooShort'
  if (n > SUGGESTION_MAX) return 'tooLong'
  return null
}

/** Known status for chips/labels; anything unexpected is treated as pending. */
export function suggestionStatus(s: Pick<Suggestion, 'status'>): SuggestionStatus {
  return s.status === 'accepted' || s.status === 'rejected' || s.status === 'applied' ? s.status : 'pending'
}

/** Newest first (by created_at, then id). */
export function sortSuggestions<T extends Pick<Suggestion, 'id' | 'created_at'>>(list: T[]): T[] {
  return [...list].sort((a, b) => String(b.created_at).localeCompare(String(a.created_at)) || b.id - a.id)
}

/** Counts per status (unknown statuses count as pending). */
export function countByStatus(list: Pick<Suggestion, 'status'>[]): Record<SuggestionStatus, number> {
  const out = { pending: 0, accepted: 0, rejected: 0, applied: 0 }
  for (const s of list) out[suggestionStatus(s)]++
  return out
}

/** A review can be sent: rejecting needs a non-empty reason; accepting does not. */
export function canSubmitReview(status: 'accepted' | 'rejected', reason: string): boolean {
  return status === 'accepted' || reason.trim().length > 0
}

/**
 * Counts for the admin filter chips: the server's `counts` (they cover ALL suggestions, while the
 * list is capped at 500); a status missing from them (or no counts at all, older API) falls back
 * to counting the list.
 */
export function effectiveCounts(
  server: Partial<Record<SuggestionStatus, unknown>> | null | undefined,
  list: Pick<Suggestion, 'status'>[],
): Record<SuggestionStatus | 'all', number> {
  const local = countByStatus(list)
  const pick = (k: SuggestionStatus) => {
    const v = server?.[k]
    return typeof v === 'number' && Number.isFinite(v) && v >= 0 ? v : local[k]
  }
  const out = { pending: pick('pending'), accepted: pick('accepted'), rejected: pick('rejected'), applied: pick('applied') }
  return { ...out, all: out.pending + out.accepted + out.rejected + out.applied }
}

// ---- cycle 19: "applied" ----

/** Only an accepted suggestion can be marked applied (applied is final). */
export function canMarkApplied(s: Pick<Suggestion, 'status'>): boolean {
  return suggestionStatus(s) === 'accepted'
}

/** Accept/reject buttons: never for an applied suggestion (the API answers 409). */
export function canReview(s: Pick<Suggestion, 'status'>, to: 'accepted' | 'rejected'): boolean {
  const st = suggestionStatus(s)
  return st !== 'applied' && st !== to
}

/** Client check of the optional version (API: trimmed, ≤ 40 characters, no control characters). */
export function appliedVersionProblem(v: string): 'tooLong' | 'invalid' | null {
  const t = v.trim()
  if (/[\u0000-\u001f\u007f]/.test(t)) return 'invalid'
  if ([...t].length > APPLIED_VERSION_MAX) return 'tooLong'
  return null
}

export type NoticeKind = 'applied' | 'accepted' | 'rejected'
const NOTICE_ORDER: NoticeKind[] = ['applied', 'accepted', 'rejected']

/**
 * The notice for the unseen status changes: the most exciting kind wins (applied > accepted >
 * rejected); `more` = how many other changes the same notice covers. Pending (or unknown)
 * entries are ignored; null when there is nothing to tell.
 */
export function suggestionNotice<T extends Pick<Suggestion, 'id' | 'status'>>(
  unseen: T[],
): { kind: NoticeKind; first: T; ids: number[]; more: number } | null {
  const relevant = unseen.filter((s) => suggestionStatus(s) !== 'pending')
  for (const kind of NOTICE_ORDER) {
    const first = relevant.find((s) => suggestionStatus(s) === kind)
    if (first) return { kind, first, ids: relevant.map((s) => s.id), more: relevant.length - 1 }
  }
  return null
}

/**
 * Status changes dismissed in this page session (`id:status`): never shown twice even if the
 * "seen" call failed; a later change of the same suggestion (accepted → applied) still shows.
 */
export const dismissedNotices = new Set<string>()
export const noticeKey = (s: Pick<Suggestion, 'id' | 'status'>) => `${s.id}:${s.status}`
