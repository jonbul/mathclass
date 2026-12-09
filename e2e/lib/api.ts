// Thin JSON client for /api with a run user's session cookie.
import { request, type APIRequestContext, type APIResponse } from '@playwright/test'
import { baseUrlFromEnv } from './guard.mjs'
import type { RunUser } from './users'

export const BASE_URL: string = baseUrlFromEnv()

export class Api {
  ctx: APIRequestContext
  constructor(ctx: APIRequestContext) {
    this.ctx = ctx
  }

  static async as(user: Pick<RunUser, 'token'> | null): Promise<Api> {
    const ctx = await request.newContext({
      baseURL: BASE_URL,
      ignoreHTTPSErrors: true,
      extraHTTPHeaders: user?.token ? { cookie: `mc_session=${user.token}` } : {},
    })
    return new Api(ctx)
  }

  async raw(method: string, path: string, data?: unknown): Promise<APIResponse> {
    return this.ctx.fetch(`/api${path}`, {
      method,
      data: data === undefined ? undefined : data,
      headers: data === undefined ? {} : { 'content-type': 'application/json' },
    })
  }

  /** JSON call that throws (with the body) unless the status is in `ok` (default 2xx). */
  async json<T = any>(method: string, path: string, data?: unknown, ok?: number[]): Promise<T> {
    const r = await this.raw(method, path, data)
    const good = ok ? ok.includes(r.status()) : r.ok()
    const text = await r.text()
    if (!good) throw new Error(`${method} /api${path} → ${r.status()} ${text.slice(0, 300)}`)
    return (text ? JSON.parse(text) : null) as T
  }

  get<T = any>(path: string) {
    return this.json<T>('GET', path)
  }
  post<T = any>(path: string, data?: unknown) {
    return this.json<T>('POST', path, data ?? {})
  }

  async dispose() {
    await this.ctx.dispose()
  }
}

export type Skill = { id: number; key: string; stars: number; unlocked: boolean; title: Record<string, string> }
export type World = { id: number; key: string; order: number; unlocked: boolean; skills: Skill[]; title: Record<string, string> }

/** skill key → id, resolved from /api/curriculum (ids differ between databases). */
export async function skillIds(api: Api): Promise<Record<string, number>> {
  const cur = await api.get<{ worlds: World[] }>('/curriculum')
  const out: Record<string, number> = {}
  for (const w of cur.worlds) for (const s of w.skills) out[s.key] = s.id
  return out
}
