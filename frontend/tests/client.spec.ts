import { afterEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError } from '@/api/client'

function mockFetch(status: number, body: unknown) {
  const fn = vi.fn(async () => new Response(body === null ? null : JSON.stringify(body), { status }))
  vi.stubGlobal('fetch', fn)
  return fn
}

afterEach(() => vi.unstubAllGlobals())

describe('api client', () => {
  it('sends credentials and unwraps {user}', async () => {
    const fn = mockFetch(200, { user: { id: 1, username: 'ana' } })
    const u = await api.login({ login: 'ana', password: 'secret123' })
    expect(u.username).toBe('ana')
    const [url, init] = fn.mock.calls[0] as unknown as [string, RequestInit]
    expect(url).toBe('/api/auth/login')
    expect(init.credentials).toBe('include')
    expect(init.method).toBe('POST')
  })

  it('maps contract errors to ApiError codes', async () => {
    mockFetch(409, { error: 'username_taken', message: 'taken' })
    await expect(api.register({ email: 'a@b.c', username: 'ana', password: 'x', age: { group: "14plus", parent_consent: false } })).rejects.toMatchObject({
      code: 'username_taken',
      status: 409,
    })
  })

  it('falls back to a code from the HTTP status', async () => {
    mockFetch(502, null)
    const err = await api.health().catch((e) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect(err.code).toBe('internal')
  })

  it('reports network failures', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('Failed to fetch'))))
    await expect(api.health()).rejects.toMatchObject({ code: 'network' })
  })

  it('handles 204 logout', async () => {
    mockFetch(204, null)
    await expect(api.logout()).resolves.toBeUndefined()
  })

  it('understands method_not_allowed and payload_too_large (JSON or bare status)', async () => {
    mockFetch(405, { error: 'method_not_allowed', message: 'nope' })
    await expect(api.health()).rejects.toMatchObject({ code: 'method_not_allowed', status: 405 })
    mockFetch(413, { error: 'payload_too_large', message: 'too big' })
    await expect(api.health()).rejects.toMatchObject({ code: 'payload_too_large', status: 413 })
    mockFetch(405, null)
    await expect(api.health()).rejects.toMatchObject({ code: 'method_not_allowed' })
    mockFetch(413, null)
    await expect(api.health()).rejects.toMatchObject({ code: 'payload_too_large' })
  })
})
