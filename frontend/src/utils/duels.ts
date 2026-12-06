/**
 * Friend duels (cycle 12, docs/API.md "Duels"): pure helpers for the lists, the result screen and
 * the error wording. Duels carry no text between users: only usernames, numbers and a fixed set
 * of reactions whose emoji and labels the SPA owns.
 */
import { ApiError } from '@/api/client'
import type { Duel, DuelHeadToHead, DuelReaction, DuelStats } from '@/api/types'

/** The only reactions a player can send (a closed enum; the API refuses anything else). */
export const REACTIONS: { key: DuelReaction; emoji: string }[] = [
  { key: 'well_played', emoji: '👏' },
  { key: 'rematch', emoji: '🔥' },
  { key: 'good_game', emoji: '🤝' },
]

export function reactionEmoji(r: DuelReaction | string | null | undefined): string {
  return REACTIONS.find((x) => x.key === r)?.emoji ?? ''
}
export const isReaction = (r: unknown): r is DuelReaction => REACTIONS.some((x) => x.key === r)

/** Section of the duels list a duel belongs to. */
export type DuelGroup = 'incoming' | 'toPlay' | 'waiting' | 'results' | 'closed'
export const DUEL_GROUPS: DuelGroup[] = ['incoming', 'toPlay', 'waiting', 'results', 'closed']

export function duelGroup(d: Duel): DuelGroup {
  switch (d.action) {
    case 'respond':
      return 'incoming'
    case 'play':
    case 'resume':
      return 'toPlay'
    case 'wait':
      return 'waiting'
  }
  if (d.status === 'finished') return 'results'
  if (d.status === 'pending' || d.status === 'active') return 'waiting'
  return 'closed'
}

export function groupDuels(list: Duel[]): Record<DuelGroup, Duel[]> {
  const out: Record<DuelGroup, Duel[]> = { incoming: [], toPlay: [], waiting: [], results: [], closed: [] }
  for (const d of list) out[duelGroup(d)].push(d)
  return out
}

/** Duels waiting for the user (to answer, play or resume): the Friends tab badge. */
export function waitingCount(list: Duel[]): number {
  return list.filter((d) => d.action === 'respond' || d.action === 'play' || d.action === 'resume').length
}

/**
 * The result may be shown only when the duel is finished (both played, or a forfeit). Until then
 * the friend's numbers are never shown, even if a client got them.
 */
export function resultVisible(d: Duel): boolean {
  return d.status === 'finished' && d.outcome != null
}

/** What the result/closed screen says. */
export type DuelResultKind =
  | 'win'
  | 'loss'
  | 'draw'
  | 'forfeit_win'
  | 'forfeit_loss'
  | 'expired'
  | 'declined'
  | 'cancelled'
  | 'unfriended'
  | 'none'

export function resultKind(d: Duel): DuelResultKind {
  if (resultVisible(d)) {
    if (d.forfeit || d.end_reason === 'forfeit') return d.outcome === 'win' ? 'forfeit_win' : d.outcome === 'loss' ? 'forfeit_loss' : 'draw'
    return d.outcome as 'win' | 'loss' | 'draw'
  }
  switch (d.status) {
    case 'expired':
      return 'expired'
    case 'declined':
      return 'declined'
    case 'cancelled':
      return d.end_reason === 'unfriended' ? 'unfriended' : 'cancelled'
    default:
      return 'none'
  }
}

/** Head-to-head of the user against one friend (zeros when they never finished a duel). */
export function headToHead(stats: DuelStats | null | undefined, username: string): DuelHeadToHead {
  const u = username.toLowerCase()
  return (
    stats?.head_to_head.find((h) => h.username.toLowerCase() === u) ?? { username, wins: 0, losses: 0, draws: 0 }
  )
}

/** Who won each side by side column: 'me' | 'friend' | null (draw / not visible). */
export function winnerSide(d: Duel): 'me' | 'friend' | null {
  if (!resultVisible(d)) return null
  return d.outcome === 'win' ? 'me' : d.outcome === 'loss' ? 'friend' : null
}

/**
 * Score tie broken by time: true when both scored the same and the duel was decided by the clock
 * (so the screen can say "same score — faster wins").
 */
export function decidedByTime(d: Duel): boolean {
  return (
    resultVisible(d) &&
    d.outcome !== 'draw' &&
    !d.forfeit &&
    d.me.correct_count != null &&
    d.me.correct_count === d.friend_side.correct_count
  )
}

/**
 * i18n key for a duel error. `duel_skill_locked` and `too_many_duels` say whose side is blocking
 * (nothing else is revealed); `not_found` on an action means the duel changed meanwhile.
 */
export function duelErrorKey(e: unknown): string {
  if (!(e instanceof ApiError)) return 'errors.network'
  switch (e.code) {
    case 'duel_skill_locked': {
      const who = e.field('locked_for')
      return who === 'you' ? 'duels.err.lockedYou' : who === 'friend' ? 'duels.err.lockedFriend' : 'duels.err.lockedBoth'
    }
    case 'too_many_duels':
      return e.field('limit_for') === 'friend' ? 'duels.err.tooManyFriend' : 'duels.err.tooManyYou'
    case 'duel_exists':
      return 'duels.err.exists'
    case 'not_friends':
      return 'duels.err.notFriends'
    case 'duel_wrong_state':
      return 'duels.err.wrongState'
    case 'duel_expired':
      return 'duels.err.expired'
    case 'already_reacted':
      return 'duels.err.alreadyReacted'
    case 'not_found':
      return 'duels.err.gone'
    default:
      return `errors.${e.code}`
  }
}
