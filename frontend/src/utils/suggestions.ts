import { SUGGESTION_MAX, SUGGESTION_MIN, type Suggestion } from '@/api/types'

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
export function suggestionStatus(s: Pick<Suggestion, 'status'>): 'pending' | 'accepted' | 'rejected' {
  return s.status === 'accepted' || s.status === 'rejected' ? s.status : 'pending'
}

/** Newest first (by created_at, then id). */
export function sortSuggestions<T extends Pick<Suggestion, 'id' | 'created_at'>>(list: T[]): T[] {
  return [...list].sort((a, b) => String(b.created_at).localeCompare(String(a.created_at)) || b.id - a.id)
}

/** Counts per status (unknown statuses count as pending). */
export function countByStatus(list: Pick<Suggestion, 'status'>[]): Record<'pending' | 'accepted' | 'rejected', number> {
  const out = { pending: 0, accepted: 0, rejected: 0 }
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
  server: Partial<Record<'pending' | 'accepted' | 'rejected', unknown>> | null | undefined,
  list: Pick<Suggestion, 'status'>[],
): Record<'pending' | 'accepted' | 'rejected' | 'all', number> {
  const local = countByStatus(list)
  const pick = (k: 'pending' | 'accepted' | 'rejected') => {
    const v = server?.[k]
    return typeof v === 'number' && Number.isFinite(v) && v >= 0 ? v : local[k]
  }
  const out = { pending: pick('pending'), accepted: pick('accepted'), rejected: pick('rejected') }
  return { ...out, all: out.pending + out.accepted + out.rejected }
}
