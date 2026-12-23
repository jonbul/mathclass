// Release guard: the suite creates users and writes data, so it must never run against the
// release stack. Plain ESM (no TS) so ops/e2e.sh, the seed planner and the Playwright config can
// all share it. Unit tests: tests/unit/guard.spec.ts.

/** Public release hostnames: only allowed with the QA port (:10010) spelled out. */
export const RELEASE_HOSTS = ['jonbul.ddns.net', 'jaes.app']
export const RELEASE_PORTS = ['10000']
export const QA_PORT = '10010'

/**
 * Returns null when `baseUrl` is a safe target, or the reason it is refused.
 * Refused: unparsable URLs, non-http(s), any host on a release port (10000), and a public release
 * host without the explicit QA port.
 */
export function releaseGuardReason(baseUrl) {
  let u
  try {
    u = new URL(baseUrl)
  } catch {
    return `BASE_URL is not a valid URL: ${JSON.stringify(baseUrl)}`
  }
  if (u.protocol !== 'https:' && u.protocol !== 'http:') return `BASE_URL must be http(s): ${baseUrl}`
  const port = u.port || (u.protocol === 'https:' ? '443' : '80')
  if (RELEASE_PORTS.includes(port)) return `refusing to run against the release port ${port} (${baseUrl})`
  const host = u.hostname.toLowerCase()
  if (RELEASE_HOSTS.some((h) => host === h || host.endsWith('.' + h)) && port !== QA_PORT) {
    return `refusing to run against the public release host without :${QA_PORT} (${baseUrl})`
  }
  return null
}

/** Throws when the target is not safe. */
export function assertSafeTarget(baseUrl) {
  const reason = releaseGuardReason(baseUrl)
  if (reason) throw new Error(`[release guard] ${reason}`)
  return baseUrl
}

export const DEFAULT_BASE_URL = 'https://localhost:10010'

export function baseUrlFromEnv(env = process.env) {
  return (env.BASE_URL || DEFAULT_BASE_URL).replace(/\/+$/, '')
}
