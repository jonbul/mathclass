import { ApiError } from '@/api/client'
import { USERNAME_RE } from '@/api/types'
import type { ErrorOverrides } from '@/utils/errors'

/** Trimmed username, or null when it can't be a username (3–24 chars [A-Za-z0-9_], see docs/API.md). */
export function normalizeUsername(raw: string): string | null {
  const u = raw.trim()
  return USERNAME_RE.test(u) ? u : null
}

/** i18n key for an error of POST /friends/requests (friends-page wording). */
export function addFriendErrorKey(e: unknown): string {
  if (!(e instanceof ApiError)) return 'errors.network'
  switch (e.code) {
    case 'not_found':
      return 'friends.notFound'
    case 'cannot_friend_self':
      return 'errors.cannot_friend_self'
    case 'already_friends':
      return 'errors.already_friends'
    case 'request_pending':
      return 'errors.request_pending'
    case 'too_many_pending':
      return 'errors.too_many_pending'
    case 'rate_limited':
      return 'friends.tooMany'
    case 'validation_error':
      return 'friends.invalidUsername'
    default:
      return `errors.${e.code}`
  }
}

/**
 * Wording for errors of accept / decline / cancel: a 404 means the request was answered or
 * cancelled elsewhere meanwhile ("This request is no longer available").
 */
export const REQUEST_ACTION_OVERRIDES: ErrorOverrides = { not_found: 'friends.requestGone' }

/** `last_active_date` is a plain UTC date (`YYYY-MM-DD`): pin it to midday so no time zone shifts the day. */
export function activeDateIso(d: string | null | undefined): string | null {
  return d && /^\d{4}-\d{2}-\d{2}$/.test(d) ? `${d}T12:00:00Z` : null
}
