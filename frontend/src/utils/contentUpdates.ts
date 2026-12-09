import type { ContentUpdate, L10n, Locale } from '@/api/types'
import { pickL10n } from '@/utils/l10n'

/**
 * "New in MathClass" (cycle 24, owner rule): whenever a world or skills are added, players get a
 * one-time notice on /learn and "New" badges on the map. This file holds the pure parts: reading
 * the API list, choosing what the notice shows, where "Take me there" goes, and the queue that
 * keeps this notice and the suggestion status notice (cycle 19) from ever showing at once.
 */

/** Ids dismissed in this browser session: never shown twice, even if the "seen" call failed. */
export const dismissedUpdates = new Set<string>()

const text = (v: unknown, locale: Locale): string =>
  typeof v === 'string' ? v.trim() : v && typeof v === 'object' ? pickL10n(v as Partial<L10n>, locale).trim() : ''

/** Valid entries only (an id and a title), newest first (date, then list order). */
export function normalizeUpdates(raw: unknown): ContentUpdate[] {
  if (!Array.isArray(raw)) return []
  const ok = raw
    .map((u, i) => ({ u: u as ContentUpdate, i }))
    .filter(({ u }) => !!u && typeof u === 'object' && typeof u.id === 'string' && !!u.id && !!text(u.title, 'en') )
  ok.sort((a, b) => String(b.u.date ?? '').localeCompare(String(a.u.date ?? '')) || a.i - b.i)
  return ok.map(({ u }) => ({
    ...u,
    kind: u.kind === 'skills' ? 'skills' : 'world',
    world_key: typeof u.world_key === 'string' && u.world_key ? u.world_key : null,
    skill_keys: Array.isArray(u.skill_keys) ? u.skill_keys.filter((k): k is string => typeof k === 'string') : [],
  }))
}

export interface ContentNotice {
  first: ContentUpdate
  title: string
  body: string
  /** How many other unseen updates there are ("…and 2 more new things"). */
  more: number
  /** Every id the notice covers (all marked seen together). */
  ids: string[]
}

/** The notice for a list of unseen updates (newest first), skipping ones dismissed this session. */
export function contentNotice(list: ContentUpdate[], locale: Locale): ContentNotice | null {
  const open = list.filter((u) => !dismissedUpdates.has(u.id))
  if (!open.length) return null
  const first = open[0]
  return { first, title: text(first.title, locale), body: text(first.body, locale), more: open.length - 1, ids: open.map((u) => u.id) }
}

type WorldLike = { id: number; key: string; skills: { id: number; key: string }[] }

/**
 * Where "Take me there" goes: the first new skill named by the update (when it is on the map),
 * else the update's world. Null when the world is not on the map (older build or API).
 */
export function updateTarget(u: ContentUpdate, worlds: WorldLike[]): { worldId: number; skillId: number | null } | null {
  // Skills added to several worlds at once (cycle 26: one entry for five skills in four worlds):
  // the first new skill node in map order, wherever `world_key` points.
  if (u.kind === 'skills' && u.skill_keys.length) {
    for (const x of worlds) {
      const s = x.skills.find((k) => u.skill_keys.includes(k.key))
      if (s) return { worldId: x.id, skillId: s.id }
    }
  }
  const w = worlds.find((x) => x.key === u.world_key) ?? (u.skill_keys.length ? worlds.find((x) => x.skills.some((s) => u.skill_keys.includes(s.key))) : undefined)
  if (!w) return null
  const skill = u.kind === 'skills' ? w.skills.find((s) => u.skill_keys.includes(s.key)) : undefined
  return { worldId: w.id, skillId: skill ? skill.id : null }
}

// ---------------------------------------------------------------- the notice queue
export type NoticeState = 'pending' | 'shown' | 'none'
export type NoticeKind = 'suggestion' | 'content'

/**
 * Which notice /learn shows (never two at once). A notice already on screen stays until it is
 * closed. Otherwise the suggestion notice comes first; while it is still loading (and the short
 * wait is not over) nothing is shown, so the content notice never flashes and then jumps away.
 */
export function pickNotice(current: NoticeKind | null, suggestion: NoticeState, content: NoticeState, waited: boolean): NoticeKind | null {
  if (current === 'suggestion' && suggestion === 'shown') return 'suggestion'
  if (current === 'content' && content === 'shown') return 'content'
  if (suggestion === 'shown') return 'suggestion'
  if (suggestion === 'pending' && !waited) return null
  return content === 'shown' ? 'content' : null
}
