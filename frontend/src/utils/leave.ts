/** Routes that must never be blocked by the "leave practice?" confirmation (session expired, forced password change). */
const ALWAYS_ALLOWED = new Set(['login', 'change-password'])

/** Leaving is never held for these pages, nor once the session is over. */
export const leavesFreely = (loggedIn: boolean, toName?: string | symbol | null): boolean =>
  !loggedIn || (typeof toName === 'string' && ALWAYS_ALLOWED.has(toName))

/** Should leaving the practice page (any navigation) ask for confirmation first? */
export function needsLeaveConfirm(s: {
  phase: string
  answered: number
  hasFeedback: boolean
  loggedIn: boolean
  toName?: string | symbol | null
}): boolean {
  if (leavesFreely(s.loggedIn, s.toName)) return false
  if (s.phase !== 'question' && s.phase !== 'finishing') return false
  return s.answered > 0 || s.hasFeedback
}
