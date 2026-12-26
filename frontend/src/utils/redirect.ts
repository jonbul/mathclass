import type { LocationQuery } from 'vue-router'

/** `?redirect=` of the login / registration / new password screens: only a path of this site, or null. */
export function redirectOf(query: LocationQuery): string | null {
  const r = query.redirect
  return typeof r === 'string' && r.startsWith('/') && !r.startsWith('//') && !r.startsWith('/\\') ? r : null
}
/** The query that carries it on to the next of those screens. */
export const keepRedirect = (query: LocationQuery): Record<string, string> => {
  const redirect = redirectOf(query)
  return redirect ? { redirect } : {}
}
