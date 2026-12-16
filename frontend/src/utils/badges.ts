import type { Badge } from '@/api/types'

/**
 * Artwork the SPA draws for a badge. The API's icon keys are a closed set (docs/API.md):
 * play, target, sessions, flame, star, globe, crown, level, shortcut (cycle 11), duel, trophy (cycle 12), calendar (cycle 14), bug (cycle 16), homework (cycle 33). Unknown icons fall back via the
 * category, then to a plain medal (clients must tolerate new keys).
 */
export type BadgeArt = 'play' | 'target' | 'sessions' | 'flame' | 'star' | 'globe' | 'crown' | 'level' | 'shortcut' | 'duel' | 'trophy' | 'calendar' | 'bug' | 'homework' | 'medal'

const ICONS: BadgeArt[] = ['play', 'target', 'sessions', 'flame', 'star', 'globe', 'crown', 'level', 'shortcut', 'duel', 'trophy', 'calendar', 'bug', 'homework']
const CATEGORY_ART: Record<string, BadgeArt> = {
  sessions: 'sessions',
  streak: 'flame',
  stars: 'star',
  worlds: 'globe',
  mastery: 'crown',
  level: 'level',
  exams: 'shortcut',
  duels: 'duel',
  daily: 'calendar',
  mistakes: 'bug',
  classroom: 'homework',
}

export function badgeArt(icon: string | undefined, category = ''): BadgeArt {
  const i = (icon ?? '').toLowerCase()
  if ((ICONS as string[]).includes(i)) return i as BadgeArt
  return CATEGORY_ART[category.toLowerCase()] ?? 'medal'
}

/** Number shown on the ribbon ("sessions_50" → "50", "world_complete_3" → "3"), or '' when none. */
export function badgeNumber(key = ''): string {
  const m = /_(\d{1,4})$/.exec(key)
  return m ? m[1] : ''
}

/** Progress ratio 0..1 (null without progress). */
export function badgeRatio(b: Pick<Badge, 'progress'>): number | null {
  const p = b.progress
  if (!p || !(p.target > 0)) return null
  return Math.max(0, Math.min(1, p.current / p.target))
}
