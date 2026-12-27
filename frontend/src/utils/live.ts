import { ApiError } from '@/api/client'
import type { DuelReaction, LivePace, LivePhase, LivePlayer, LiveState, LiveTopEntry } from '@/api/types'
import { CODE_ALPHABET, normalizeCode } from './classroom'

/**
 * Live Match (cycle 51, docs/cycles/cycle-51-contract.md): pure helpers for the room's code and
 * link, the protocol's close codes and refusals, and what the screens show.
 */
export const LIVE_CODE_LENGTH = 6
export const LIVE_QUESTIONS = [5, 10, 15, 20] as const
export const LIVE_PACES: LivePace[] = ['quick', 'normal', 'notebook']
export const LIVE_MAX_TOPICS = 5
export const LIVE_MIN_PLAYERS = 2
/** Seconds for a question, and at most left after the first right answer. */
export const PACE_SECONDS: Record<LivePace, { question: number; after: number }> = {
  quick: { question: 30, after: 10 },
  normal: { question: 60, after: 20 },
  notebook: { question: 120, after: 40 },
}
export const LIVE_REACTIONS: { key: DuelReaction; emoji: string }[] = [
  { key: 'well_played', emoji: '👏' },
  { key: 'rematch', emoji: '🔥' },
  { key: 'good_game', emoji: '🤝' },
]

/** The code somebody typed (spaces, dashes, lower case) or the code inside a pasted link. */
export function liveCode(raw: string): string {
  const link = /\/live\/([A-Za-z0-9]+)/.exec(raw)
  return normalizeCode(link ? link[1] : raw)
}
export const isLiveCode = (code: string) =>
  code.length === LIVE_CODE_LENGTH && [...code].every((c) => CODE_ALPHABET.includes(c))
/** "ABC234" → "ABC 234": easier to read from a screen and to say aloud. */
export const showCode = (code: string) => `${code.slice(0, 3)} ${code.slice(3)}`
export const liveLink = (code: string, origin = window.location.origin) => `${origin}/live/${code}`
export const liveSocketUrl = (code: string, origin = window.location.origin) =>
  `${origin.replace(/^http/, 'ws')}/api/live/${code}/ws`

// ---------------------------------------------------------------- connection
export const CLOSE = {
  roomClosed: 4000,
  replaced: 4001,
  removed: 4003,
  notFound: 4004,
  started: 4005,
  full: 4006,
  locked: 4007,
  tooMany: 4008,
  session: 4010,
} as const
const CLOSE_KEYS: Record<number, string> = {
  4000: 'live.closed.room',
  4001: 'live.closed.replaced',
  4003: 'live.closed.removed',
  4004: 'live.closed.notFound',
  4005: 'live.closed.started',
  4006: 'live.closed.full',
  4007: 'live.closed.locked',
  4008: 'live.closed.tooMany',
  4010: 'live.closed.session',
}
/** The server ended it on purpose: never reconnect by ourselves. */
export const isFinalClose = (code: number) => code >= 4000 && code < 5000
export const closeKey = (code: number) => CLOSE_KEYS[code] ?? 'live.closed.room'
/** The same screens for a preview that says why it cannot be joined. */
export const REASON_CLOSE: Record<string, number> = {
  started: CLOSE.started,
  full: CLOSE.full,
  locked: CLOSE.locked,
  removed: CLOSE.removed,
}

/** Why somebody without an account cannot come in (the answer of `POST /live/{code}/guest`), or null for any other error. */
export function guestRefusal(e: unknown): number | null {
  if (!(e instanceof ApiError)) return null
  if (e.code === 'live_not_joinable') return REASON_CLOSE[e.field('reason') ?? ''] ?? CLOSE.locked
  return e.code === 'unauthorized' ? CLOSE.notFound : null
}

/** The pause before reconnection number `n` (0-based): 0.5 s, 1 s, 2 s, 4 s, then 5 s. */
export const reconnectDelay = (n: number) => Math.min(5000, 500 * 2 ** Math.min(10, Math.max(0, n)))

const REFUSALS = ['not_host', 'not_enough_players', 'bad_message', 'invalid_settings']
/** Text of a refused action (`error` message); an unknown code gets the general one. */
export const refusalKey = (code: string) => `live.refused.${REFUSALS.includes(code) ? code : 'other'}`

/** Text of a REST error on the Live Match screens. */
export function liveErrorKey(e: unknown): string {
  if (e instanceof ApiError && e.code === 'not_found') return 'live.closed.notFound'
  return e instanceof ApiError ? `errors.${e.code}` : 'errors.network'
}

// ---------------------------------------------------------------- what is shown
/** Between the start and the results: leaving asks first and the screen stays awake. */
export const isMatchPhase = (p: LivePhase | null | undefined) => !!p && p !== 'lobby' && p !== 'results'
export const isWarmupPhase = (p: LivePhase) => p === 'countdown' || p === 'sudden_intro'

/** Players that count for starting. */
export const readyPlayers = (players: LivePlayer[] | null) => (players ?? []).filter((p) => p.connected && p.plays).length

/** I answer this question (a host who only hosts and the people out of a tie-break watch). */
export const answersNow = (s: LiveState) => s.me.plays && (!s.sudden_death || s.me.in_sudden_death)

const MEDALS = ['🥇', '🥈', '🥉']
export const medal = (position: number) => MEDALS[position - 1] ?? ''

/** The winners' entries (empty when nobody scored). */
export const winnersOf = (s: LiveState): LiveTopEntry[] => (s.top ?? []).filter((x) => s.winners?.includes(x.id))
export const leadersOf = (s: LiveState): LiveTopEntry[] => (s.top ?? []).filter((x) => x.position === 1)

const AND: Record<string, string> = { en: 'and', es: 'y', eu: 'eta', ca: 'i', gl: 'e' }
/** "ane, jon and mikel" in the player's language. */
export function nameList(names: string[], locale: string): string {
  if (!names.length) return ''
  // Some browsers have no Basque or Galician: they would use the device's own language.
  try {
    if (Intl.ListFormat.supportedLocalesOf(locale).length) {
      return new Intl.ListFormat(locale, { style: 'long', type: 'conjunction' }).format(names)
    }
  } catch {
    // no Intl.ListFormat at all
  }
  const last = names[names.length - 1]
  return names.length < 2 ? last : `${names.slice(0, -1).join(', ')} ${AND[locale] ?? 'and'} ${last}`
}
