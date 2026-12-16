import { vi } from 'vitest'

export type Route = { method?: string; path: string | RegExp; status?: number; body?: unknown }
export type Call = { method: string; path: string; body: unknown }

/** Stub global fetch with a tiny router over `/api` paths; returns the recorded calls. */
export function routeFetch(routes: Route[]): Call[] {
  const calls: Call[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init: RequestInit = {}) => {
      const method = (init.method ?? 'GET').toUpperCase()
      const path = url.replace(/^\/api/, '')
      calls.push({ method, path, body: init.body ? JSON.parse(String(init.body)) : undefined })
      const r = routes.find(
        (x) => (x.method ?? 'GET') === method && (typeof x.path === 'string' ? x.path === path : x.path.test(path)),
      )
      if (!r) return new Response(JSON.stringify({ error: 'not_found', message: 'no route' }), { status: 404 })
      const status = r.status ?? 200
      return new Response(status === 204 ? null : JSON.stringify(r.body ?? {}), { status })
    }),
  )
  return calls
}

/** Mock window.matchMedia; `coarse` controls `(pointer: coarse)`. */
export function mockMatchMedia(coarse: boolean) {
  vi.stubGlobal(
    'matchMedia',
    vi.fn((q: string) => ({
      matches: q.includes('pointer: coarse') ? coarse : false,
      media: q,
      onchange: null,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
      addListener: () => undefined,
      removeListener: () => undefined,
      dispatchEvent: () => false,
    })),
  )
}

export const flush = () => new Promise((r) => setTimeout(r, 0))

export function user(over: Record<string, unknown> = {}) {
  return {
    id: 1,
    username: 'ana',
    email: 'ana@example.com',
    is_admin: false,
    must_change_password: false,
    locale: 'en',
    xp: 0,
    level: 1,
    streak_days: 0,
    created_at: '2026-01-01T00:00:00Z',
    // cycle 34: Learn opens the planet overview unless the account picked the long map; the tests
    // written before it are about the long map (cycle34.spec.ts sets its own)
    learn_view: 'map',
    ...over,
  }
}
