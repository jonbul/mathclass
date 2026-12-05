import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { applyLocale, currentLocale, hasExplicitLocale } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { routeFetch, user } from './helpers'

beforeEach(() => {
  localStorage.clear()
  applyLocale('eu')
  setActivePinia(createPinia())
})
afterEach(() => vi.unstubAllGlobals())

describe('language chosen before login', () => {
  it('keeps a language picked by hand before login and saves it to the account', async () => {
    const calls = routeFetch([
      { method: 'POST', path: '/auth/login', body: { user: user({ locale: 'en' }) } },
      { method: 'PATCH', path: '/me', body: { user: user({ locale: 'es' }) } },
    ])
    const auth = useAuthStore()
    await auth.setLocale('es') // logged out: UI only, remembered as explicit
    expect(calls).toHaveLength(0)
    await auth.login('ana', 'secret123')
    expect(currentLocale()).toBe('es')
    expect(calls.find((c) => c.method === 'PATCH')).toMatchObject({ path: '/me', body: { locale: 'es' } })
    expect(auth.user?.locale).toBe('es')
    expect(hasExplicitLocale()).toBe(false)
  })

  it('adopts the account language when nothing was picked on this device', async () => {
    const calls = routeFetch([{ method: 'POST', path: '/auth/login', body: { user: user({ locale: 'en' }) } }])
    const auth = useAuthStore()
    await auth.login('ana', 'secret123')
    expect(currentLocale()).toBe('en')
    expect(calls.some((c) => c.method === 'PATCH')).toBe(false)
  })

  it('does not PATCH when the explicit choice already matches the account', async () => {
    const calls = routeFetch([{ method: 'POST', path: '/auth/login', body: { user: user({ locale: 'es' }) } }])
    const auth = useAuthStore()
    await auth.setLocale('es')
    await auth.login('ana', 'secret123')
    expect(currentLocale()).toBe('es')
    expect(calls.some((c) => c.method === 'PATCH')).toBe(false)
    expect(hasExplicitLocale()).toBe(false)
  })

  it('waits for the forced password change before saving the language', async () => {
    const calls = routeFetch([
      { method: 'POST', path: '/auth/login', body: { user: user({ locale: 'en', must_change_password: true }) } },
      { method: 'POST', path: '/auth/change-password', body: { user: user({ locale: 'en' }) } },
      { method: 'PATCH', path: '/me', body: { user: user({ locale: 'es' }) } },
    ])
    const auth = useAuthStore()
    await auth.setLocale('es')
    await auth.login('ana', 'secret123')
    expect(currentLocale()).toBe('es')
    expect(calls.some((c) => c.method === 'PATCH')).toBe(false)
    await auth.changePassword('secret123', 'newsecret1')
    expect(calls.find((c) => c.method === 'PATCH')).toMatchObject({ body: { locale: 'es' } })
    expect(currentLocale()).toBe('es')
  })

  it('switching language while logged in saves it directly (no explicit flag)', async () => {
    const calls = routeFetch([{ method: 'PATCH', path: '/me', body: { user: user({ locale: 'es' }) } }])
    const auth = useAuthStore()
    auth.setUser(user({ locale: 'en' }) as never)
    await auth.setLocale('es')
    expect(calls.find((c) => c.method === 'PATCH')).toMatchObject({ body: { locale: 'es' } })
    expect(hasExplicitLocale()).toBe(false)
  })
})
