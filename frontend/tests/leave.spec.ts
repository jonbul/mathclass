import { describe, expect, it } from 'vitest'
import { needsLeaveConfirm } from '@/utils/leave'
import { xpPerCorrect } from '@/utils/level'
import { errorKey } from '@/utils/errors'
import { ApiError } from '@/api/client'

const base = { phase: 'question', answered: 1, hasFeedback: false, loggedIn: true, toName: 'profile' }

describe('needsLeaveConfirm', () => {
  it('asks when leaving mid-session to any page', () => {
    expect(needsLeaveConfirm(base)).toBe(true)
    expect(needsLeaveConfirm({ ...base, toName: 'learn' })).toBe(true)
    expect(needsLeaveConfirm({ ...base, answered: 0, hasFeedback: true })).toBe(true)
    expect(needsLeaveConfirm({ ...base, phase: 'finishing' })).toBe(true)
  })
  it('does not ask before the first answer, after results, or when logged out', () => {
    expect(needsLeaveConfirm({ ...base, answered: 0 })).toBe(false)
    expect(needsLeaveConfirm({ ...base, phase: 'results' })).toBe(false)
    expect(needsLeaveConfirm({ ...base, phase: 'error' })).toBe(false)
    expect(needsLeaveConfirm({ ...base, loggedIn: false })).toBe(false)
  })
  it('never blocks forced redirects', () => {
    expect(needsLeaveConfirm({ ...base, toName: 'login' })).toBe(false)
    expect(needsLeaveConfirm({ ...base, toName: 'change-password' })).toBe(false)
  })
})

describe('xpPerCorrect', () => {
  it('gives 2 XP on an already mastered skill, else 10', () => {
    expect(xpPerCorrect(0)).toBe(10)
    expect(xpPerCorrect(2)).toBe(10)
    expect(xpPerCorrect(3)).toBe(2)
  })
})

describe('errorKey overrides', () => {
  it('uses a per-screen key when given', () => {
    const e = new ApiError('invalid_credentials', 401)
    expect(errorKey(e)).toBe('errors.invalid_credentials')
    expect(errorKey(e, { invalid_credentials: 'auth.currentPasswordWrong' })).toBe('auth.currentPasswordWrong')
    expect(errorKey(new Error('x'), { invalid_credentials: 'auth.currentPasswordWrong' })).toBe('errors.network')
  })
})
