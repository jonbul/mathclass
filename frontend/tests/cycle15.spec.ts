/// <reference types="node" />
/// Cycle 15: "Your data" (download / delete my account), privacy note, goodbye page, flame number.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { join } from 'node:path'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { api, ApiError, dispositionFilename } from '@/api/client'
import { router as appRouter, guardDecision } from '@/router'
import { flameDigitsClass } from '@/utils/daily'
import { forgetAllExams } from '@/utils/exam'
import { THEME_STORAGE_KEY } from '@/utils/theme'
import YourDataCard from '@/components/YourDataCard.vue'
import StreakFlame from '@/components/StreakFlame.vue'
import AppFooter from '@/components/AppFooter.vue'
import ProfileView from '@/views/ProfileView.vue'
import PrivacyView from '@/views/PrivacyView.vue'
import GoodbyeView from '@/views/GoodbyeView.vue'
import RegisterView from '@/views/RegisterView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { mockMatchMedia, user } from './helpers'

const Dummy = defineComponent({ template: '<div class="dummy" />' })
const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')

type Reply = { status?: number; body?: unknown; headers?: Record<string, string>; raw?: string }
type Call = { method: string; path: string; body: unknown }

/** fetch stub: `METHOD /path` → reply (or a function of the call). Records every call. */
function stubFetch(table: Record<string, Reply | ((c: Call) => Reply)>): Call[] {
  const calls: Call[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init: RequestInit = {}) => {
      const method = (init.method ?? 'GET').toUpperCase()
      const path = url.replace(/^\/api/, '')
      const c = { method, path, body: init.body ? JSON.parse(String(init.body)) : undefined }
      calls.push(c)
      const entry = table[`${method} ${path}`]
      const r = typeof entry === 'function' ? entry(c) : entry
      if (!r) return new Response(JSON.stringify({ error: 'not_found', message: 'no route' }), { status: 404 })
      const status = r.status ?? 200
      const text = r.raw ?? (status === 204 ? null : JSON.stringify(r.body ?? {}))
      return new Response(text, { status, headers: r.headers })
    }),
  )
  return calls
}

function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/profile', component: Dummy },
      { path: '/privacy', name: 'privacy', component: PrivacyView },
      { path: '/goodbye', name: 'goodbye', component: GoodbyeView },
      { path: '/login', name: 'login', component: Dummy },
      { path: '/register', name: 'register', component: Dummy },
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/badges', component: Dummy },
      { path: '/suggestions', component: Dummy },
      { path: '/change-password', component: Dummy },
    ],
  })
}

async function mountAt(component: unknown, path: string, u: Record<string, unknown> | null = {}) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = makeRouter()
  router.push(path)
  await router.isReady()
  const auth = useAuthStore()
  if (u) auth.setUser(user(u) as never)
  const wrapper = mount(component as never, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, auth, router }
}

beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '')
  }
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.removeAttribute('open')
  }
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  localStorage.clear()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- delete my account
describe('Delete my account', () => {
  async function openForm(table: Record<string, Reply | ((c: Call) => Reply)> = {}) {
    const calls = stubFetch(table)
    const r = await mountAt(YourDataCard, '/profile', { username: 'Ana' })
    await r.wrapper.get('[data-testid="delete-start"]').trigger('click')
    await flushPromises()
    return { ...r, calls }
  }
  const pw = (w: ReturnType<typeof mount>) => w.get('[data-testid="delete-form"] input[autocomplete="current-password"]')
  const dialogOpen = (w: ReturnType<typeof mount>) => w.find('dialog').attributes('open') !== undefined

  it('explains what is deleted; the form only opens on purpose', async () => {
    stubFetch({})
    const { wrapper } = await mountAt(YourDataCard, '/profile', { username: 'Ana' })
    const zone = wrapper.get('[data-testid="delete-zone"]')
    expect(zone.text()).toContain("It can't be undone")
    expect(zone.findAll('li').map((l) => l.text())).toEqual([
      'Your account: email, username and password',
      'All your progress: answers, stars, XP, level, streaks and badges',
      'Your exams, daily challenges and duels',
      'Your friends and friend requests',
      'The suggestions you sent',
    ])
    expect(wrapper.find('[data-testid="delete-form"]').exists()).toBe(false)
    const start = wrapper.get('[data-testid="delete-start"]')
    expect(start.attributes('aria-expanded')).toBe('false')
    expect(start.attributes('aria-controls')).toBe('yd-del-form')
    await start.trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="delete-form"]').exists()).toBe(true)
    // the password field gets the focus, labels are real labels
    expect(document.activeElement).toBe(pw(wrapper).element)
    expect(wrapper.get('label[for="yd-confirm"]').text()).toBe('To confirm, type your username: Ana')
    wrapper.unmount()
  })

  it('validates: password required, username must match; no request, focus on the first error', async () => {
    const { wrapper, calls } = await openForm()
    await wrapper.get('[data-testid="delete-form"]').trigger('submit')
    await flushPromises()
    expect(wrapper.text()).toContain('Enter your password.')
    expect(wrapper.text()).toContain("That doesn't match. Type your username: Ana")
    expect(pw(wrapper).attributes('aria-invalid')).toBe('true')
    expect(document.activeElement).toBe(pw(wrapper).element)

    await pw(wrapper).setValue('secret123')
    await wrapper.get('[data-testid="delete-confirm"]').setValue('Anna')
    await wrapper.get('[data-testid="delete-form"]').trigger('submit')
    await flushPromises()
    expect(wrapper.text()).not.toContain('Enter your password.')
    const confirm = wrapper.get('[data-testid="delete-confirm"]')
    expect(confirm.attributes('aria-invalid')).toBe('true')
    expect(confirm.attributes('aria-describedby')).toBe('yd-confirm-err')
    expect(document.activeElement).toBe(confirm.element)
    expect(dialogOpen(wrapper)).toBe(false)
    expect(calls.filter((c) => c.method === 'DELETE')).toHaveLength(0)
    wrapper.unmount()
  })

  it('asks a final confirmation (Cancel focused); cancelling sends nothing', async () => {
    const { wrapper, calls } = await openForm()
    await pw(wrapper).setValue('secret123')
    await wrapper.get('[data-testid="delete-confirm"]').setValue('ana') // case-insensitive, like the API
    await wrapper.get('[data-testid="delete-form"]').trigger('submit')
    await flushPromises()
    expect(dialogOpen(wrapper)).toBe(true)
    const dlg = wrapper.get('dialog')
    expect(dlg.text()).toContain('Delete your account for ever?')
    expect(dlg.text()).toContain('Ana, this is the last step.')
    expect(document.activeElement?.textContent?.trim()).toBe('Cancel')
    await dlg.findAll('button')[0].trigger('click')
    await flushPromises()
    expect(dialogOpen(wrapper)).toBe(false)
    expect(calls.filter((c) => c.method === 'DELETE')).toHaveLength(0)
    wrapper.unmount()
  })

  it('on success: DELETE /api/me {password, confirm}, logs out locally, forgets exams, goes to goodbye', async () => {
    localStorage.setItem('mathclass.exam.e1', '{}')
    localStorage.setItem(THEME_STORAGE_KEY, 'dark')
    const { wrapper, calls, auth, router } = await openForm({ 'DELETE /me': { status: 204 } })
    await pw(wrapper).setValue('secret123')
    await wrapper.get('[data-testid="delete-confirm"]').setValue('Ana')
    await wrapper.get('[data-testid="delete-form"]').trigger('submit')
    await flushPromises()
    await wrapper.get('dialog').findAll('button')[1].trigger('click')
    await flushPromises()
    const del = calls.filter((c) => c.method === 'DELETE')
    expect(del).toEqual([{ method: 'DELETE', path: '/me', body: { password: 'secret123', confirm: 'Ana' } }])
    expect(auth.user).toBeNull()
    expect(auth.isLoggedIn).toBe(false)
    expect(router.currentRoute.value.name).toBe('goodbye')
    expect(localStorage.getItem('mathclass.exam.e1')).toBeNull()
    expect(localStorage.getItem(THEME_STORAGE_KEY)).toBe('dark')
    wrapper.unmount()
  })

  it('wrong password → error on the password field, still logged in', async () => {
    const { wrapper, auth, router } = await openForm({
      'DELETE /me': { status: 401, body: { error: 'invalid_credentials', message: 'x' } },
    })
    await pw(wrapper).setValue('nope-nope')
    await wrapper.get('[data-testid="delete-confirm"]').setValue('Ana')
    await wrapper.get('[data-testid="delete-form"]').trigger('submit')
    await flushPromises()
    await wrapper.get('dialog').findAll('button')[1].trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('That password is not right.')
    expect(pw(wrapper).attributes('aria-invalid')).toBe('true')
    expect(auth.user?.username).toBe('Ana')
    expect(router.currentRoute.value.path).toBe('/profile')
    wrapper.unmount()
  })

  it.each([
    ['confirm_mismatch', 400, "That doesn't match. Type your username: Ana"],
    ['rate_limited', 429, 'Too many attempts. Wait a moment and try again.'],
    ['admin_cannot_delete', 403, "The administrator account can't be deleted."],
    ['internal', 500, 'The server had a problem. Please try again later.'],
  ])('server error %s is shown and nothing is lost', async (code, status, msg) => {
    const { wrapper, auth } = await openForm({ 'DELETE /me': { status, body: { error: code, message: 'x' } } })
    await pw(wrapper).setValue('secret123')
    await wrapper.get('[data-testid="delete-confirm"]').setValue('Ana')
    await wrapper.get('[data-testid="delete-form"]').trigger('submit')
    await flushPromises()
    await wrapper.get('dialog').findAll('button')[1].trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain(msg)
    expect(auth.user).not.toBeNull()
    expect((wrapper.get('[data-testid="delete-submit"]').element as HTMLButtonElement).disabled).toBe(false)
    wrapper.unmount()
  })

  it('Cancel closes the form, clears the password and returns the focus', async () => {
    const { wrapper } = await openForm()
    await pw(wrapper).setValue('secret123')
    await wrapper.get('[data-testid="delete-form"] .form-actions button').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="delete-form"]').exists()).toBe(false)
    expect(document.activeElement).toBe(wrapper.get('[data-testid="delete-start"]').element)
    await wrapper.get('[data-testid="delete-start"]').trigger('click')
    await flushPromises()
    expect((pw(wrapper).element as HTMLInputElement).value).toBe('')
    wrapper.unmount()
  })

  it('api.deleteMe sends a JSON DELETE', async () => {
    const calls = stubFetch({ 'DELETE /me': { status: 204 } })
    await expect(api.deleteMe({ password: 'p', confirm: 'u' })).resolves.toBeUndefined()
    expect(calls[0]).toEqual({ method: 'DELETE', path: '/me', body: { password: 'p', confirm: 'u' } })
  })
})

// ---------------------------------------------------------------- download my data
describe('Download my data', () => {
  it('saves the JSON file with the server file name', async () => {
    const payload = { format: 'mathclass-export', version: 1, profile: { username: 'ana' } }
    stubFetch({
      'GET /me/export': {
        raw: JSON.stringify(payload),
        headers: {
          'Content-Type': 'application/json',
          'Content-Disposition': 'attachment; filename="mathclass-ana-2026-12-07.json"',
        },
      },
    })
    let saved: Blob | null = null
    URL.createObjectURL = vi.fn((b: Blob) => {
      saved = b
      return 'blob:mock'
    })
    URL.revokeObjectURL = vi.fn()
    const clicked: HTMLAnchorElement[] = []
    vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
      clicked.push(this)
    })
    const { wrapper } = await mountAt(YourDataCard, '/profile')
    await wrapper.get('[data-testid="export-btn"]').trigger('click')
    await flushPromises()
    expect(clicked).toHaveLength(1)
    expect(clicked[0].download).toBe('mathclass-ana-2026-12-07.json')
    expect(clicked[0].getAttribute('href')).toBe('blob:mock')
    expect(clicked[0].isConnected).toBe(false) // temporary link removed
    expect(saved!.type).toBe('application/json')
    expect(JSON.parse(await saved!.text())).toEqual(payload)
    expect(wrapper.get('[role="status"]').text()).toBe('Done! Your file has been saved.')
    wrapper.unmount()
  })

  it('shows API errors (rate limit) and saves nothing', async () => {
    stubFetch({ 'GET /me/export': { status: 429, body: { error: 'rate_limited', message: 'x' } } })
    const click = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => undefined)
    const { wrapper } = await mountAt(YourDataCard, '/profile')
    await wrapper.get('[data-testid="export-btn"]').trigger('click')
    await flushPromises()
    expect(click).not.toHaveBeenCalled()
    expect(wrapper.get('[role="alert"]').text()).toContain('Too many attempts')
    wrapper.unmount()
  })

  it('api.exportMe throws ApiError on failure and falls back to a dated name', async () => {
    stubFetch({ 'GET /me/export': { raw: '{}', headers: {} } })
    const r = await api.exportMe()
    expect(r.filename).toMatch(/^mathclass-\d{4}-\d{2}-\d{2}\.json$/)
    stubFetch({ 'GET /me/export': { status: 401, body: { error: 'unauthorized' } } })
    await expect(api.exportMe()).rejects.toBeInstanceOf(ApiError)
  })

  it('file names from Content-Disposition are made safe', () => {
    expect(dispositionFilename('attachment; filename="mathclass-ana-2026-12-07.json"', 'x.json')).toBe('mathclass-ana-2026-12-07.json')
    expect(dispositionFilename('attachment; filename="../../etc/passwd"', 'x.json')).toBe('_.._etc_passwd')
    expect(dispositionFilename(null, 'x.json')).toBe('x.json')
    expect(dispositionFilename('attachment', 'x.json')).toBe('x.json')
  })

  it('in the Android app the button is replaced by a hint', async () => {
    stubFetch({})
    vi.stubGlobal('Capacitor', { isNativePlatform: () => true })
    const { wrapper } = await mountAt(YourDataCard, '/profile')
    expect(wrapper.find('[data-testid="export-btn"]').exists()).toBe(false)
    expect(wrapper.text()).toContain('open MathClass in a web browser')
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- admin
describe('Your data on the profile', () => {
  const table = {
    'GET /me/stats': { body: { xp: 0, level: 1, streak_days: 0, stars_total: 0, skills_completed: 0, sessions_played: 0, accuracy: 0 } },
    'GET /badges': { body: { badges: [] } },
  }
  it('is shown to players, with a privacy link', async () => {
    stubFetch(table)
    const { wrapper } = await mountAt(ProfileView, '/profile')
    expect(wrapper.find('[data-testid="your-data"]').exists()).toBe(true)
    expect(wrapper.find('#your-data').exists()).toBe(true)
    expect(wrapper.get('[data-testid="profile-privacy"]').attributes('href')).toBe('/privacy')
    wrapper.unmount()
  })
  it('is never shown to the admin (no delete button, no form)', async () => {
    stubFetch(table)
    const { wrapper } = await mountAt(ProfileView, '/profile', { is_admin: true })
    expect(wrapper.find('[data-testid="your-data"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="delete-start"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="delete-form"]').exists()).toBe(false)
    expect(wrapper.get('[data-testid="profile-privacy"]').attributes('href')).toBe('/privacy')
    wrapper.unmount()
  })
})

// ---------------------------------------------------------------- privacy & goodbye
describe('Privacy note', () => {
  it('is a public route', () => {
    const r = appRouter.resolve('/privacy')
    expect(r.name).toBe('privacy')
    expect(r.meta.auth).toBeFalsy()
    expect(guardDecision(r as never, { loggedIn: false, admin: false, mustChange: false })).toBe(true)
    expect(guardDecision(r as never, { loggedIn: true, admin: false, mustChange: false })).toBe(true)
    const g = appRouter.resolve('/goodbye')
    expect(g.name).toBe('goodbye')
    expect(guardDecision(g as never, { loggedIn: false, admin: false, mustChange: false })).toBe(true)
  })

  it('logged out: all sections, link to log in', async () => {
    const { wrapper } = await mountAt(PrivacyView, '/privacy', null)
    expect(wrapper.get('h1').text()).toBe('Privacy note')
    expect(wrapper.findAll('h2').map((h) => h.text())).toEqual([
      'Who is responsible',
      'What we store',
      'Why we may use your data',
      'How long we keep it',
      "What we don't do",
      'Who sees what',
      'Who else gets it',
      'Cookies and your device',
      'Your data, your choice',
      'Your rights',
      'Accessibility',
    ])
    expect(wrapper.text()).toContain('No ads.')
    expect(wrapper.text()).toContain('No chat')
    expect(wrapper.get('[data-testid="privacy-login-link"]').attributes('href')).toBe('/login')
    expect(wrapper.find('[data-testid="privacy-profile-link"]').exists()).toBe(false)
    wrapper.unmount()
  })

  it('player: links to "Your data" in the profile; admin: no such link', async () => {
    let r = await mountAt(PrivacyView, '/privacy')
    expect(r.wrapper.get('[data-testid="privacy-profile-link"]').attributes('href')).toBe('/profile#your-data')
    r.wrapper.unmount()
    r = await mountAt(PrivacyView, '/privacy', { is_admin: true })
    expect(r.wrapper.find('[data-testid="privacy-profile-link"]').exists()).toBe(false)
    expect(r.wrapper.find('[data-testid="privacy-login-link"]').exists()).toBe(false)
    r.wrapper.unmount()
  })

  it('is linked from the footer (logged in or not) and from the sign-up form', async () => {
    stubFetch({ 'GET /health': { body: { ok: true, version: 'v' } } })
    let r = await mountAt(AppFooter, '/learn', null)
    expect(r.wrapper.get('[data-testid="footer-privacy"]').attributes('href')).toBe('/privacy')
    r.wrapper.unmount()
    r = await mountAt(AppFooter, '/learn')
    expect(r.wrapper.get('[data-testid="footer-privacy"]').attributes('href')).toBe('/privacy')
    r.wrapper.unmount()
    r = await mountAt(RegisterView, '/register', null)
    expect(r.wrapper.get('[data-testid="register-privacy"] a').attributes('href')).toBe('/privacy')
    r.wrapper.unmount()
  })

  it('register shows a specific message when the username is blocked (USERNAME_BLOCKED)', async () => {
    stubFetch({
      'POST /auth/register': { status: 400, body: { error: 'validation_error', message: 'USERNAME_BLOCKED' } },
    })
    const r = await mountAt(RegisterView, '/register', null)
    await r.wrapper.get('[data-testid="age-14plus"]').setValue()
    await r.wrapper.get('#email').setValue('a@b.co')
    await r.wrapper.get('#username').setValue('fuck_you')
    const pw = r.wrapper.findAll('input[type="password"]')
    for (const p of pw) await p.setValue('secret123')
    await r.wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(r.wrapper.get('[role="alert"]').text()).toContain(en.auth.usernameBlocked)
    for (const loc of [en, es, eu, ca, gl]) expect(loc.auth.usernameBlocked).toBeTruthy()
    expect(ca.auth.usernameBlocked).toContain('’')
    r.wrapper.unmount()
  })

  it('names exactly the cookie and the storage keys the code uses (all languages)', () => {
    // every localStorage user in src/ — a new one must be added to the privacy note
    const files: string[] = []
    const walk = (d: string) => {
      for (const f of readdirSync(d)) {
        const p = join(d, f)
        if (statSync(p).isDirectory()) walk(p)
        else if (/\.(ts|vue)$/.test(f) && /\b(localStorage|sessionStorage|indexedDB)\.|document\.cookie/.test(readFileSync(p, 'utf8'))) files.push(p.replace(/\\/g, '/').replace(/^.*\/src\//, ''))
      }
    }
    walk(join(process.cwd(), 'src'))
    expect(files.filter((f) => !f.startsWith('i18n/locales/')).sort()).toEqual(['i18n/index.ts', 'stores/auth.ts', 'stores/offline.ts', 'utils/exam.ts', 'utils/theme.ts', 'utils/weeklyGoal.ts'])
    expect(read('../src/i18n/index.ts')).toContain("STORAGE_KEY = 'mc_locale'")
    expect(read('../src/i18n/index.ts')).toContain("EXPLICIT_KEY = 'mc_locale_explicit'")
    expect(read('../src/utils/exam.ts')).toContain("KEY = 'mathclass.exam.'")
    expect(THEME_STORAGE_KEY).toBe('mc_theme')
    expect(read('../src/utils/weeklyGoal.ts')).toContain("PROMPT_KEY = 'mc_goal_prompt.'") // cycle 36
    expect(read('../public/theme-init.js')).not.toMatch(/setItem|cookie/)
    for (const loc of [en, es, eu, ca, gl]) {
      expect(loc.privacy.cookie).toContain('mc_session')
      for (const k of ['mc_locale', 'mc_locale_explicit', 'mc_theme', 'mathclass.exam.', 'mc_goal_prompt.', 'mathclass-offline', 'mc_offline_pack', 'mc_offline_sync_lease', 'mc_logout_pending']) expect(loc.privacy.local).toContain(k)
    }
  })

  it('the site loads nothing from third parties (CSP is self-only)', () => {
    const csp = read('../security-headers.conf')
    expect(csp).toContain("default-src 'self'")
    expect(csp).toContain("connect-src 'self'")
    expect(read('../index.html')).not.toMatch(/(src|href)="https?:/)
  })

  it('is honest about leaderboards and duels (all languages)', () => {
    const board: Array<[unknown, RegExp]> = [
      [en, /friends always see you/i],
      [es, /amistades siempre te ven/i],
      [eu, /lagunek beti ikusten zaituzte/i],
      [ca, /amistats sempre et veuen/i],
      [gl, /amizades sempre te ven/i],
    ]
    const duel: Array<[unknown, RegExp]> = [
      [en, /your time and which questions you got right or wrong/i],
      [es, /tu tiempo y qué preguntas acertaste o fallaste/i],
      [eu, /zure denbora eta zein galdera asmatu edo huts egin/i],
      [ca, /el teu temps i quines preguntes has encertat o fallat/i],
      [gl, /o teu tempo e que preguntas acertaches ou fallaches/i],
    ]
    for (const [loc, re] of board) {
      const p = (loc as typeof en).privacy
      expect(p.seeBoard).toMatch(re)
    }
    for (const [loc, re] of duel) {
      const p = (loc as typeof en).privacy
      expect(p.seeFriends).toMatch(re)
      expect(p.seeFriends).toContain('✓/✗')
    }
    expect(ca.privacy.seeFriends).not.toContain("'")
    expect(ca.profile.showOnLeaderboardHint).toContain('amistats et continuaran veient')
    expect(en.profile.showOnLeaderboardHint).toMatch(/friends still see you/)
  })

  it('goodbye page: heading focused, links home and to sign up', async () => {
    const { wrapper } = await mountAt(GoodbyeView, '/goodbye', null)
    expect(wrapper.get('h1').text()).toBe('Goodbye!')
    expect(document.activeElement).toBe(wrapper.get('h1').element)
    expect(wrapper.findAll('a').map((a) => a.attributes('href'))).toEqual(['/', '/register'])
    wrapper.unmount()
  })

  it('forgetAllExams removes only exam keys', () => {
    localStorage.setItem('mathclass.exam.a', '1')
    localStorage.setItem('mathclass.exam.b', '1')
    localStorage.setItem('mc_locale', 'eu')
    forgetAllExams()
    expect(localStorage.getItem('mathclass.exam.a')).toBeNull()
    expect(localStorage.getItem('mathclass.exam.b')).toBeNull()
    expect(localStorage.getItem('mc_locale')).toBe('eu')
  })
})

// ---------------------------------------------------------------- streak flame number
describe('Streak flame number', () => {
  const sfc = read('../src/components/StreakFlame.vue')
  const css = sfc.slice(sfc.indexOf('<style'))
  const mainCss = read('../src/styles/main.css')

  function decls(src: string, selector: string): Record<string, string> {
    const re = new RegExp(`(^|\\n)${selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')} \\{([^}]*)\\}`)
    const m = src.replace(/\/\*[\s\S]*?\*\//g, '').match(re)
    if (!m) return {}
    const out: Record<string, string> = {}
    for (const d of m[2].matchAll(/([\w-]+):\s*([^;]+);/g)) out[d[1]] = d[2].trim()
    return out
  }
  const lightTokens = decls(mainCss, ':root')
  const darkTokens = { ...lightTokens, ...decls(mainCss, ":root[data-theme='dark']") }

  const hex = (v: string): [number, number, number] => {
    const h = v.replace('#', '')
    const f = h.length === 3 ? [...h].map((c) => c + c).join('') : h
    return [0, 2, 4].map((i) => parseInt(f.slice(i, i + 2), 16)) as [number, number, number]
  }
  const lum = (c: [number, number, number]) =>
    c.map((x) => x / 255).map((x) => (x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4)).reduce((a, x, i) => a + x * [0.2126, 0.7152, 0.0722][i], 0)
  const ratio = (a: string, b: string) => {
    const [x, y] = [lum(hex(a)), lum(hex(b))].sort((p, q) => q - p)
    return (x + 0.05) / (y + 0.05)
  }
  function resolve(v: string | undefined, tokens: Record<string, string>): string {
    if (!v) throw new Error('missing flame number colour')
    const m = v.match(/^var\(--([\w-]+)\)$/)
    return m ? resolve(tokens[`--${m[1]}`], tokens) : v
  }

  it('sits on an opaque pill whose colours pass WCAG AA on every tier, light and dark', () => {
    const num = decls(css, '.fl-num')
    expect(num.background).toBe('var(--fl-num-bg)')
    expect(num.color).toBe('var(--fl-num-ink)')
    const base = decls(css, '.flame')
    for (const tier of ['out', 'spark', 'flame', 'blaze', 'inferno']) {
      for (const tokens of [lightTokens, darkTokens]) {
        const vars = { ...tokens, ...base, ...decls(css, `.flame-${tier}`) }
        const bg = resolve(vars['--fl-num-bg'], vars)
        const ink = resolve(vars['--fl-num-ink'], vars)
        expect(bg, `${tier} pill must be opaque`).toMatch(/^#[0-9a-f]{3,6}$/i)
        expect(ratio(ink, bg), `${tier}: ${ink} on ${bg}`).toBeGreaterThanOrEqual(4.5)
      }
    }
  })

  it('shrinks for 3+ digits', () => {
    expect([0, 7, 10, 99, 100, 365, 999, 1000, 12345, -3, NaN].map(flameDigitsClass)).toEqual([
      'fl-d1', 'fl-d1', 'fl-d2', 'fl-d2', 'fl-d3', 'fl-d3', 'fl-d3', 'fl-d4', 'fl-d4', 'fl-d1', 'fl-d1',
    ])
    const rem = (s: string | undefined) => Number(String(s).replace('rem', ''))
    const normal = rem(decls(css, '.fl-num')['font-size'])
    const d3 = rem(decls(css, '.fl-d3')['font-size'])
    const d4 = rem(decls(css, '.fl-d4')['font-size'])
    expect(d3).toBeLessThan(normal)
    expect(d4).toBeLessThan(d3)
    expect(decls(css, '.fl-num')['white-space']).toBe('nowrap')
  })

  it.each([
    [0, 'out', 'fl-d1'],
    [2, 'spark', 'fl-d1'],
    [5, 'flame', 'fl-d1'],
    [12, 'blaze', 'fl-d2'],
    [45, 'inferno', 'fl-d2'],
    [365, 'inferno', 'fl-d3'],
  ])('streak %i: tier %s, number class %s, value shown', (n, tier, cls) => {
    const w = mount(StreakFlame, { props: { streak: n }, global: { plugins: [i18n] } })
    expect(w.get('[data-testid="streak-flame"]').attributes('data-tier')).toBe(tier)
    const num = w.get('[data-testid="flame-num"]')
    expect(num.classes()).toEqual(expect.arrayContaining(['fl-num', cls]))
    expect(num.text()).toBe(String(n))
    w.unmount()
  })
})
