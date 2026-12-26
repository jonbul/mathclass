/// Cycle 51: Live Match — the protocol on the client: answer time, tries, reconnection, close codes.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { SILENCE_MS, useLiveStore } from '@/stores/live'
import {
  LIVE_PACES, closeKey, isFinalClose, isLiveCode, liveCode, liveLink, liveSocketUrl, readyPlayers, reconnectDelay, refusalKey, showCode, winnersOf,
} from '@/utils/live'
import { keepRedirect, redirectOf } from '@/utils/redirect'
import { FakeSocket, asking, choiceQuestion, liveState, place, revealing, stubSocket, typedQuestion } from './live-fake'
import { routeFetch } from './helpers'

let live: ReturnType<typeof useLiveStore>
const server = () => FakeSocket.last
const answers = () => FakeSocket.all.flatMap((s) => s.sent).filter((m) => m.type === 'answer')

beforeEach(() => {
  vi.useFakeTimers()
  stubSocket()
  routeFetch([])
  setActivePinia(createPinia())
  live = useLiveStore()
  live.connect('ABC234')
})
afterEach(() => {
  live.disconnect()
  vi.useRealTimers()
  vi.unstubAllGlobals()
})
/** The lobby, then a question that has just begun (drawn `drawnAfter` ms later). */
function begin(q = asking(), drawnAfter = 0) {
  server().push(liveState())
  server().push(q)
  vi.advanceTimersByTime(drawnAfter)
  live.drawn()
}

describe('code, link and texts', () => {
  it('reads a typed code or a pasted link', () => {
    expect(liveCode(' abc-234 ')).toBe('ABC234')
    expect(liveCode('https://mathclass.example/live/abc234?x=1')).toBe('ABC234')
    expect(isLiveCode('ABC234')).toBe(true)
    for (const bad of ['', 'ABC23', 'ABC2345', 'ABC10O', 'ILO234']) expect(isLiveCode(bad)).toBe(false)
    expect(showCode('ABC234')).toBe('ABC 234')
    expect(liveLink('ABC234', 'https://x.test')).toBe('https://x.test/live/ABC234')
    expect(liveSocketUrl('ABC234', 'https://x.test:10010')).toBe('wss://x.test:10010/api/live/ABC234/ws')
    expect(liveSocketUrl('ABC234', 'http://x.test')).toBe('ws://x.test/api/live/ABC234/ws')
  })
  it('every close code has its own text; unknown ones a general one', () => {
    const codes = [4000, 4001, 4003, 4004, 4005, 4006, 4007, 4008, 4010]
    expect(new Set(codes.map(closeKey)).size).toBe(codes.length)
    expect(codes.every(isFinalClose)).toBe(true)
    for (const c of [1000, 1001, 1006, 1011, 1012]) expect(isFinalClose(c)).toBe(false)
    expect(closeKey(4999)).toBe('live.closed.room')
    expect(refusalKey('not_host')).toBe('live.refused.not_host')
    expect(refusalKey('invalid_settings')).toBe('live.refused.invalid_settings')
    expect(refusalKey('whatever')).toBe('live.refused.other')
  })
  it('counts only connected players that play', () => {
    const [a, b] = liveState().players!
    expect(readyPlayers([a, b])).toBe(2)
    expect(readyPlayers([{ ...a, plays: false }, b])).toBe(1)
    expect(readyPlayers([a, { ...b, connected: false }])).toBe(1)
    expect(readyPlayers(null)).toBe(0)
  })
  it('names only the winners the server lists', () => {
    const s = liveState({ top: [place(1, 'ana', 5, 1), place(2, 'bob', 3, 2)], winners: [1] })
    expect(winnersOf(s).map((x) => x.name)).toEqual(['ana'])
  })
  it('goes back only to a page of this site', () => {
    expect(redirectOf({ redirect: '/live/ABC234' })).toBe('/live/ABC234')
    for (const r of ['//evil.test', '/\\evil.test', 'https://evil.test', undefined, ['/a']]) expect(redirectOf({ redirect: r as never })).toBeNull()
    expect(keepRedirect({ redirect: '/live/ABC234' })).toEqual({ redirect: '/live/ABC234' })
    expect(keepRedirect({})).toEqual({})
  })
})

describe('answer time', () => {
  it('counts from the question being drawn to the answer being sent', () => {
    begin(asking(), 180)
    vi.advanceTimersByTime(2345)
    live.answer('2')
    expect(server().sent).toEqual([{ type: 'answer', round: 1, answer: '2', elapsed_ms: 2345 }])
  })
  it('new states and progress never restart it; only the first drawing counts', () => {
    begin()
    vi.advanceTimersByTime(1000)
    server().push({ type: 'progress', answered: 1, answering: 2, ends_in_ms: 10_000 })
    server().push(asking(1, { answered: 1 }))
    live.drawn()
    vi.advanceTimersByTime(500)
    live.answer('2')
    expect(answers()[0].elapsed_ms).toBe(1500)
  })
  it('each question has its own time, also after playing again with the same round numbers', () => {
    begin()
    vi.advanceTimersByTime(9000)
    server().push(revealing())
    server().push(asking(2))
    live.drawn()
    vi.advanceTimersByTime(700)
    live.answer('3')
    expect(answers()[0]).toMatchObject({ round: 2, elapsed_ms: 700 })
    server().push(liveState())
    server().push(asking(2, { question: { ...typedQuestion(2), id: 'other' } }))
    live.drawn()
    vi.advanceTimersByTime(40)
    live.answer('3')
    expect(answers()[1].elapsed_ms).toBe(40)
  })
  it('counts from zero when the page opened during the countdown before the question', () => {
    server().push(liveState({ phase: 'countdown', round: 3, ends_in_ms: 900 }))
    server().push(asking(3, { ends_in_ms: 29_000 }))
    live.drawn()
    vi.advanceTimersByTime(1200)
    live.answer('4')
    expect(answers()[0]).toMatchObject({ round: 3, elapsed_ms: 1200 })
  })
  it('continues after a reconnection', () => {
    begin()
    vi.advanceTimersByTime(3000)
    server().end(1006)
    vi.advanceTimersByTime(500)
    server().push(asking(1, { ends_in_ms: 26_000 }))
    live.drawn()
    vi.advanceTimersByTime(1000)
    live.answer('2')
    expect(answers()[0].elapsed_ms).toBe(4500)
  })
  it('after a reload it starts from the time the server has left', () => {
    server().push(asking(1, { ends_in_ms: 22_000 })) // quick: 30 s
    live.drawn()
    vi.advanceTimersByTime(500)
    live.answer('2')
    expect(answers()[0].elapsed_ms).toBe(8500)
  })
  it.each(LIVE_PACES)('a question that starts on this page counts from zero (%s)', (pace) => {
    begin(asking(1, { settings: { skill_ids: [8], questions: 5, pace, host_plays: true }, ends_in_ms: 1000 }))
    live.answer('2')
    expect(answers()[0].elapsed_ms).toBe(0)
  })
  it('a page that was never drawn (hidden) counts from the arrival', () => {
    server().push(liveState())
    server().push(asking())
    vi.advanceTimersByTime(600)
    live.answer('2')
    expect(answers()[0].elapsed_ms).toBe(600)
  })
})

describe('answers and tries', () => {
  it('one answer at a time; wrong leaves tries, the last one or a right one finishes', () => {
    begin()
    live.answer('9')
    live.answer('8')
    expect(answers()).toHaveLength(1)
    server().push({ type: 'answer_result', round: 1, correct: false, tries_left: 2 })
    expect(live.verdict).toBe('wrong')
    expect(live.state!.me).toMatchObject({ tries_left: 2, done: false, correct: null })
    live.answer('8')
    expect(live.verdict).toBeNull()
    server().push({ type: 'answer_result', round: 1, correct: true, tries_left: 1 })
    expect(live.state!.me).toMatchObject({ done: true, correct: true })
    expect(live.state!.me.points).toBeNull() // known only at the reveal
    live.answer('2')
    expect(answers()).toHaveLength(2)
  })
  it('the last wrong try finishes', () => {
    begin(asking(1, { question: choiceQuestion(), me: { tries_left: 1 } }))
    live.answer('3')
    server().push({ type: 'answer_result', round: 1, correct: false, tries_left: 0 })
    expect(live.state!.me).toMatchObject({ done: true, correct: false })
  })
  it('an unreadable answer costs nothing', () => {
    begin()
    live.answer('1/')
    server().push({ type: 'invalid_answer', round: 1 })
    expect(live.verdict).toBe('invalid')
    expect(live.sending).toBe(false)
    expect(live.state!.me.tries_left).toBe(3)
  })
  it('ignores results of another round and messages it cannot read', () => {
    begin(asking(2))
    server().push({ type: 'answer_result', round: 1, correct: true, tries_left: 2 })
    server().push({ type: 'something_new' })
    server().onmessage!({ data: 'not json' })
    expect(live.state!.me.done).toBe(false)
  })
  it('who watches cannot answer: host only, and out of the tie-break', () => {
    begin(asking(1, { me: { plays: false } }))
    live.answer('2')
    server().push(asking(6, { sudden_death: true, sudden_round: 1, me: { in_sudden_death: false } }))
    live.answer('7')
    expect(answers()).toHaveLength(0)
    server().push(asking(7, { sudden_death: true, sudden_round: 2, me: { in_sudden_death: true, tries_left: 1 } }))
    live.answer('8')
    expect(answers()).toHaveLength(1)
  })
  it('progress moves the numbers and the clock, and says when the time was cut', () => {
    begin()
    const q = live.state!.question
    const before = live.endsAt!
    server().push({ type: 'progress', answered: 0, answering: 2, ends_in_ms: 29_990 })
    expect(live.hurry).toBe(false)
    server().push({ type: 'progress', answered: 1, answering: 2, ends_in_ms: 10_000 })
    expect(live.hurry).toBe(true)
    expect(live.endsAt!).toBeLessThan(before)
    expect(live.state).toMatchObject({ answered: 1, answering: 2 })
    server().push(asking(1, { answered: 2 }))
    expect(live.state!.question).toBe(q) // the very same object: nothing of the card is drawn again
    server().push(revealing())
    server().push(asking(2))
    expect(live.hurry).toBe(false)
  })
})

describe('connection', () => {
  it('waits 0.5 s, 1 s, 2 s, 4 s and then 5 s; a state starts it over', () => {
    expect([0, 1, 2, 3, 4, 50].map(reconnectDelay)).toEqual([500, 1000, 2000, 4000, 5000, 5000])
    server().push(liveState())
    for (const [i, ms] of [500, 1000, 2000, 4000, 5000, 5000].entries()) {
      server().end(1006)
      expect(live.status).toBe('reconnecting')
      expect(live.state).not.toBeNull() // the screen stays
      vi.advanceTimersByTime(ms - 1)
      expect(FakeSocket.all).toHaveLength(i + 1)
      vi.advanceTimersByTime(1)
      expect(FakeSocket.all).toHaveLength(i + 2)
    }
    server().push(liveState())
    expect(live.status).toBe('open')
    server().end(1001)
    vi.advanceTimersByTime(500)
    expect(FakeSocket.all).toHaveLength(8)
  })
  it.each([4000, 4001, 4003, 4004, 4005, 4006, 4007, 4008, 4010])('never reconnects by itself after %i', (code) => {
    server().push(liveState())
    server().end(code)
    expect(live.status).toBe('closed')
    expect(live.closeCode).toBe(code)
    vi.advanceTimersByTime(120_000)
    window.dispatchEvent(new Event('online'))
    expect(FakeSocket.all).toHaveLength(1)
  })
  it('tries at once when the browser says it is online again', () => {
    server().push(liveState())
    for (let i = 0; i < 5; i++) {
      server().end(1006)
      vi.advanceTimersByTime(i < 4 ? reconnectDelay(i) : 10)
    }
    const n = FakeSocket.all.length
    window.dispatchEvent(new Event('online'))
    expect(FakeSocket.all).toHaveLength(n + 1)
    vi.advanceTimersByTime(5000) // the planned try was cancelled
    expect(FakeSocket.all).toHaveLength(n + 1)
  })
  it('sends an answer given without a connection when it is back, with its own time', () => {
    begin()
    vi.advanceTimersByTime(2000)
    server().end(1006)
    live.answer('2')
    expect(live.sending).toBe(true)
    expect(answers()).toHaveLength(0)
    vi.advanceTimersByTime(500)
    server().push(asking(1, { ends_in_ms: 27_000 }))
    expect(server().sent).toEqual([{ type: 'answer', round: 1, answer: '2', elapsed_ms: 2000 }])
  })
  it('does not send twice an answer that had arrived', () => {
    begin()
    live.answer('9')
    server().end(1006)
    vi.advanceTimersByTime(500)
    server().push(asking(1, { me: { tries_left: 2 } }))
    expect(answers()).toHaveLength(1)
    expect(live.sending).toBe(false)
    expect(live.verdict).toBe('wrong')
    live.answer('2')
    server().end(1006)
    vi.advanceTimersByTime(500)
    server().push(asking(1, { me: { tries_left: 1, done: true, correct: true } }))
    expect(answers()).toHaveLength(2)
    expect(live.sending).toBe(false)
  })
  it('forgets a waiting answer when the round is over', () => {
    begin()
    server().end(1006)
    live.answer('2')
    vi.advanceTimersByTime(500)
    server().push(asking(2))
    expect(answers()).toHaveLength(0)
    expect(live.sending).toBe(false)
  })
  it('notices a connection that died without saying so', () => {
    begin()
    vi.advanceTimersByTime(30_000 + SILENCE_MS.default - 1)
    expect(live.status).toBe('open')
    vi.advanceTimersByTime(1)
    expect(live.status).toBe('reconnecting')
    vi.advanceTimersByTime(500)
    server().push(liveState())
    vi.advanceTimersByTime(3_600_000) // a quiet lobby is fine
    expect(live.status).toBe('open')
  })
  it('asks why with a normal request when it keeps failing: a room that is gone', async () => {
    const calls = routeFetch([])
    for (const ms of [500, 1000, 0]) {
      server().end(1006)
      vi.advanceTimersByTime(ms)
    }
    await vi.advanceTimersByTimeAsync(0)
    expect(calls.map((c) => c.path)).toEqual(['/live/ABC234'])
    expect(live.closeCode).toBe(4004)
  })
  it('leaving says so and closes; late events of an old socket change nothing', () => {
    server().push(liveState())
    const old = server()
    const { onmessage, onclose } = old
    live.leave()
    expect(old.sent).toEqual([{ type: 'leave' }])
    expect(old.closedWith).toBe(1000)
    onmessage!({ data: JSON.stringify(liveState()) })
    onclose!({ code: 1006 })
    vi.advanceTimersByTime(60_000)
    expect(live.status).toBe('idle')
    expect(live.state).toBeNull()
    expect(FakeSocket.all).toHaveLength(1)
  })
})

describe('the host and the reactions', () => {
  it('sends exactly the messages of the contract', () => {
    server().push(liveState())
    live.start()
    live.lock(true)
    live.remove(2)
    live.configure({ skill_ids: [4, 9], questions: 15, pace: 'notebook', host_plays: false })
    live.end()
    live.again()
    live.react('good_game')
    expect(server().sent).toEqual([
      { type: 'start' },
      { type: 'lock', locked: true },
      { type: 'remove', id: 2 },
      { type: 'settings', skill_ids: [4, 9], questions: 15, pace: 'notebook', host_plays: false },
      { type: 'end' },
      { type: 'again' },
      { type: 'reaction', reaction: 'good_game' },
    ])
  })
  it('keeps a refusal until the next action or phase', () => {
    server().push(liveState())
    live.start()
    server().push({ type: 'error', code: 'not_enough_players' })
    expect(live.refusal).toBe('not_enough_players')
    server().push(liveState({ player_count: 3 }))
    expect(live.refusal).toBe('not_enough_players')
    live.start()
    expect(live.refusal).toBeNull()
  })
  it('shows a reaction for a moment, at most four', () => {
    server().push(liveState())
    for (let i = 0; i < 6; i++) server().push({ type: 'reaction', id: 2, name: `p${i}`, reaction: 'rematch' })
    expect(live.reactions.map((r) => r.name)).toEqual(['p2', 'p3', 'p4', 'p5'])
    vi.advanceTimersByTime(4000)
    expect(live.reactions).toEqual([])
  })
})
