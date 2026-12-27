// Shared test fixtures: run users, logged-in pages, an API client and a console/CSP guard.
import { test as base, expect, type Browser, type BrowserContext, type Page } from '@playwright/test'
import { Api, BASE_URL } from './api'
import { runUser, type RunUser } from './users'

/** Console messages that are expected and harmless (anything else fails the test). */
const CONSOLE_ALLOW: RegExp[] = [
  /Failed to load resource/i, // expected 401/404/409 API answers (logged-out probes, error states)
  /status of (401|403|404|409|429)/i,
]

export async function addSession(ctx: BrowserContext, user: Pick<RunUser, 'token'>) {
  if (!user.token) throw new Error('this role has no seeded session (noSession)')
  const u = new URL(BASE_URL)
  await ctx.addCookies([
    { name: 'mc_session', value: user.token, domain: u.hostname, path: '/', httpOnly: true, secure: true, sameSite: 'Lax' },
  ])
}

/** Watch a page for uncaught errors, console errors and CSP violations. */
export function watchConsole(page: Page, sink: string[]) {
  page.on('pageerror', (e) => sink.push(`pageerror: ${e.message}`))
  page.on('console', (m) => {
    if (m.type() !== 'error' && !(m.type() === 'warning' && /\[intlify\]|vue-i18n|Not found '.*' key/i.test(m.text()))) return
    const text = m.text()
    if (CONSOLE_ALLOW.some((re) => re.test(text))) return
    sink.push(`console.${m.type()}: ${text}`)
  })
}

type Fixtures = {
  /** Collected console problems; checked after each test unless `allowConsoleErrors()` was called. */
  consoleProblems: string[]
  allowConsoleErrors: () => void
  /** Log the current page in as a run role (seeded session cookie). */
  loginAs: (role: string) => Promise<RunUser>
  /** An extra browser page logged in as another role (second player etc.); null = a clean browser, no session. */
  pageAs: (role: string | null) => Promise<Page>
  /** API client for a role (or anonymous with null). */
  apiAs: (role: string | null) => Promise<Api>
}

export const test = base.extend<Fixtures>({
  consoleProblems: [async ({ page }, use, testInfo) => {
    const sink: string[] = []
    let allowed = false
    ;(testInfo as any)._allowConsole = () => (allowed = true)
    watchConsole(page, sink)
    await use(sink)
    if (sink.length) await testInfo.attach('console-problems.txt', { body: sink.join('\n'), contentType: 'text/plain' })
    if (!allowed && testInfo.status === testInfo.expectedStatus) {
      expect(sink, 'console errors / CSP violations / i18n warnings on the page').toEqual([])
    }
  }, { auto: true }],

  allowConsoleErrors: async ({}, use, testInfo) => {
    await use(() => (testInfo as any)._allowConsole?.())
  },

  loginAs: async ({ page }, use) => {
    await use(async (role) => {
      const u = runUser(role)
      await addSession(page.context(), u)
      return u
    })
  },

  pageAs: async ({ browser, consoleProblems }, use, testInfo) => {
    const ctxs: BrowserContext[] = []
    await use(async (role) => {
      const ctx = await newCtx(browser, testInfo.project.use)
      ctxs.push(ctx)
      if (role) await addSession(ctx, runUser(role))
      const p = await ctx.newPage()
      watchConsole(p, consoleProblems)
      return p
    })
    for (const c of ctxs) await c.close()
  },

  apiAs: async ({}, use) => {
    const apis: Api[] = []
    await use(async (role) => {
      const a = await Api.as(role ? runUser(role) : null)
      apis.push(a)
      return a
    })
    for (const a of apis) await a.dispose()
  },
})

async function newCtx(browser: Browser, use: any) {
  return browser.newContext({
    baseURL: BASE_URL,
    ignoreHTTPSErrors: true,
    viewport: use.viewport,
    ...(use.hasTouch ? { hasTouch: true } : {}),
    ...(use.isMobile ? { isMobile: true } : {}),
    locale: use.locale ?? 'en-US',
    colorScheme: use.colorScheme,
  })
}

export { expect }
