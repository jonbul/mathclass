/** Cycle 41: a logout made with no connection is finished later and never signs the player back in. */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { api, ApiError } from '@/api/client'
import { memoryKv, setOfflineKv } from '@/offline/db'
import { LOGOUT_PENDING_KEY, useAuthStore } from '@/stores/auth'
import type { User } from '@/api/types'
import { user } from './helpers'

const player = () => user() as unknown as User
const offline = () => new ApiError('network', 0, 'offline')
const pending = () => localStorage.getItem(LOGOUT_PENDING_KEY)
/** A fresh start of the app on the same device. */
const reopen = () => {
  setActivePinia(createPinia())
  return useAuthStore()
}

beforeEach(() => {
  localStorage.clear()
  setOfflineKv(memoryKv())
  setActivePinia(createPinia())
})
afterEach(() => {
  vi.restoreAllMocks()
  localStorage.clear()
})

describe('logout with no connection', () => {
  it('is remembered, and the next start ends the session instead of restoring it', async () => {
    const me = vi.spyOn(api, 'me').mockResolvedValue(player())
    const out = vi.spyOn(api, 'logout').mockRejectedValue(offline())
    const auth = useAuthStore()
    auth.setUser(player())
    await auth.logout()
    expect(auth.isLoggedIn).toBe(false)
    expect(pending()).toBe('1')

    // still no connection: stays logged out, still pending
    let next = reopen()
    await next.init()
    expect(next.ready).toBe(true)
    expect(next.isLoggedIn).toBe(false)
    expect(pending()).toBe('1')

    // back online: the server ends the session
    out.mockResolvedValue(undefined)
    next = reopen()
    await next.init()
    expect(next.isLoggedIn).toBe(false)
    expect(pending()).toBeNull()
    expect(me).not.toHaveBeenCalled()
  })

  it('refresh does not sign the player back in either', async () => {
    const me = vi.spyOn(api, 'me').mockResolvedValue(player())
    const out = vi.spyOn(api, 'logout').mockRejectedValue(offline())
    const auth = useAuthStore()
    await auth.logout()
    out.mockResolvedValue(undefined)
    await auth.refresh()
    expect(me).not.toHaveBeenCalled()
    expect(auth.isLoggedIn).toBe(false)
    expect(pending()).toBeNull()
  })

  it('a session already gone (401) needs nothing more; logging in clears the mark', async () => {
    const out = vi.spyOn(api, 'logout').mockRejectedValue(new ApiError('unauthorized', 401))
    const auth = useAuthStore()
    await auth.logout()
    expect(pending()).toBeNull()

    out.mockRejectedValue(offline())
    await auth.logout()
    expect(pending()).toBe('1')
    vi.spyOn(api, 'login').mockResolvedValue(player())
    await auth.login('a', 'b')
    expect(pending()).toBeNull()
    expect(auth.isLoggedIn).toBe(true)
  })

  it('a normal start still restores the session', async () => {
    vi.spyOn(api, 'me').mockResolvedValue(player())
    const auth = useAuthStore()
    await auth.init()
    expect(auth.isLoggedIn).toBe(true)
  })
})
