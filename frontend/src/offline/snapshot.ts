import type { User } from '@/api/types'
import { keyFor, offlineKv } from './db'

/** The user fields kept so the app can open with no connection (cycle 41). */
export function userSnapshot(u: User): User {
  const { id, username, email, is_admin, must_change_password, locale, xp, level, streak_days, created_at, theme, learn_view, avatar, is_teacher, streak_shields } = u
  return { id, username, email, is_admin, must_change_password, locale, xp, level, streak_days, created_at, theme, learn_view, avatar, is_teacher, streak_shields }
}

/** The last signed-in user saved on this device (only while the offline pack is on), or null. */
export async function readUserSnapshot(): Promise<User | null> {
  try {
    const u = await offlineKv().get<User>(keyFor.user)
    return u && typeof u.id === 'number' && typeof u.username === 'string' ? u : null
  } catch {
    return null
  }
}
