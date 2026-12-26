import { vi } from 'vitest'
import type { LiveState, LiveTopEntry, Question } from '@/api/types'

/** A WebSocket the test drives: it plays the server of docs/cycles/cycle-51-contract.md. */
export class FakeSocket {
  static all: FakeSocket[] = []
  static get last() {
    return FakeSocket.all[FakeSocket.all.length - 1]
  }
  readyState = 0
  sent: Record<string, unknown>[] = []
  closedWith: number | null = null
  onmessage: ((e: { data: string }) => void) | null = null
  onclose: ((e: { code: number }) => void) | null = null
  url: string
  constructor(url: string) {
    this.url = url
    FakeSocket.all.push(this)
  }
  send(text: string) {
    this.sent.push(JSON.parse(text))
  }
  close(code = 1000) {
    this.readyState = 3
    this.closedWith = code
  }
  // ---- the server's side
  push(m: object) {
    this.readyState = 1
    this.onmessage?.({ data: JSON.stringify(m) })
  }
  end(code: number) {
    this.readyState = 3
    this.onclose?.({ code })
  }
}
export function stubSocket() {
  FakeSocket.all = []
  vi.stubGlobal('WebSocket', FakeSocket)
}

export const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
export const typedQuestion = (n = 1): Question => ({
  id: `q${n}`, index: n - 1, kind: 'numeric', input: 'integer', prompt: L('Work it out'), expression: `${n} + 1 = ?`, choices: null, figure: null,
})
export const choiceQuestion = (n = 1): Question => ({ ...typedQuestion(n), kind: 'choice', input: 'choice', choices: ['1', '2', '3'] })
export const place = (id: number, name: string, score: number, position: number): LiveTopEntry => ({ id, name, score, position, avatar: null })

export function liveState(over: Partial<Omit<LiveState, 'me'>> & { me?: Partial<LiveState['me']> } = {}): LiveState {
  const { me, ...rest } = over
  return {
    type: 'state', code: 'ABC234', phase: 'lobby',
    settings: { skill_ids: [8], questions: 5, pace: 'quick', host_plays: true },
    locked: false, max_players: 30, player_count: 2, connected_count: 2,
    players: [
      { id: 1, name: 'ana', avatar: null, host: true, connected: true, plays: true },
      { id: 2, name: 'bob', avatar: null, host: false, connected: true, plays: true },
    ],
    topics: [{ skill_id: 8, new_to_me: false }],
    round: null, sudden_death: false, sudden_round: null, ends_in_ms: null, question: null, answered: null, answering: null,
    answer: null, explanation: null, round_first: null, top: null, winners: null, expires_in_ms: null,
    ...rest,
    me: {
      id: 1, host: true, plays: true, score: 0, position: null, tries_left: null, done: false, correct: null, points: null, in_sudden_death: false,
      ...me,
    },
  }
}
export const asking = (n = 1, over: Parameters<typeof liveState>[0] = {}) =>
  liveState({
    phase: 'question', round: n, question: typedQuestion(n), ends_in_ms: 30_000, answered: 0, answering: 2, players: null, topics: null, top: [],
    ...over,
    me: { host: false, tries_left: 3, ...over.me },
  })
export const revealing = (n = 1, over: Parameters<typeof liveState>[0] = {}) =>
  liveState({
    phase: 'reveal', round: n, question: typedQuestion(n), answer: String(n + 1), ends_in_ms: 4000, players: null, topics: null, top: [],
    ...over,
    me: { host: false, ...over.me },
  })
