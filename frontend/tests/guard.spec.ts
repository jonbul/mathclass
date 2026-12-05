import { describe, expect, it } from 'vitest'
import { guardDecision } from '@/router'

const route = (name: string, meta: Record<string, boolean> = {}) => ({ name, meta, fullPath: `/${name}` })
const anon = { loggedIn: false, admin: false, mustChange: false }
const user = { loggedIn: true, admin: false, mustChange: false }
const admin = { loggedIn: true, admin: true, mustChange: false }

describe('route guards', () => {
  it('requires auth', () => {
    expect(guardDecision(route('learn', { auth: true }), anon)).toEqual({ name: 'login', query: { redirect: '/learn' } })
    expect(guardDecision(route('learn', { auth: true }), user)).toBe(true)
  })
  it('forces password change', () => {
    const forced = { ...admin, mustChange: true }
    expect(guardDecision(route('learn', { auth: true }), forced)).toEqual({ name: 'change-password' })
    expect(guardDecision(route('home'), forced)).toEqual({ name: 'change-password' })
    expect(guardDecision(route('change-password', { auth: true }), forced)).toBe(true)
  })
  it('restricts /claude to admins', () => {
    expect(guardDecision(route('claude', { auth: true, admin: true }), user)).toEqual({ name: 'learn' })
    expect(guardDecision(route('claude', { auth: true, admin: true }), admin)).toBe(true)
    expect(guardDecision(route('claude', { auth: true, admin: true }), anon)).toMatchObject({ name: 'login' })
  })
  it('sends logged-in users away from guest pages', () => {
    expect(guardDecision(route('login', { guest: true }), user)).toEqual({ name: 'learn' })
  })
})
