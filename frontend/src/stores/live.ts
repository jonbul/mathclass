import { defineStore } from 'pinia'
import { computed, ref, shallowRef } from 'vue'
import { api, ApiError } from '@/api/client'
import type { DuelReaction, LiveClientMessage, LiveServerMessage, LiveSettings, LiveSkill, LiveState } from '@/api/types'
import { CLOSE, PACE_SECONDS, answersNow, guestRefusal, isFinalClose, liveSocketUrl, reconnectDelay } from '@/utils/live'

/**
 * The Live Match room this page is in (cycle 51, docs/cycles/cycle-51-contract.md): one WebSocket,
 * the last `state` the server sent (the screens only draw that), the time a question has been on
 * screen, and coming back after a lost connection. The server decides everything; nothing here
 * scores or moves the match on.
 */
export type LiveStatus = 'idle' | 'connecting' | 'open' | 'reconnecting' | 'closed'

/** A socket that says nothing for this long after connecting is tried again. */
export const CONNECT_TIMEOUT_MS = 10_000
/** A timed phase this long past its end without news: the connection is dead although it looks open. */
export const SILENCE_MS = { default: 8000, sudden_intro: 25_000 }
const REACTION_MS = 4000

/** The clock never goes back or jumps (unlike the date). */
const now = () => performance.now()

export const useLiveStore = defineStore('live', () => {
  const code = ref<string | null>(null)
  const status = ref<LiveStatus>('idle')
  /** Why the server ended it (contract, "Close codes"). */
  const closeCode = ref<number | null>(null)
  const state = shallowRef<LiveState | null>(null)
  /** When the phase ends, on this page's clock (`performance.now()`). */
  const endsAt = ref<number | null>(null)
  /** Somebody answered right and the time left became shorter. */
  const hurry = ref(false)
  /** My last answer of this question, while it still has something to say. */
  const verdict = ref<'wrong' | 'invalid' | null>(null)
  /** An answer is on its way (or waits for the connection). */
  const sending = ref(false)
  const refusal = ref<string | null>(null)
  const reactions = ref<{ key: number; name: string; reaction: DuelReaction }[]>([])
  /** The topics' names for somebody without an account (cycle 52), who cannot read the curriculum. */
  const skills = shallowRef<LiveSkill[] | null>(null)

  const connected = computed(() => status.value === 'open')
  /** A room with guests or open to everybody: P1, P2, P3… except who shows their name. */
  const hidden = computed(() => !!(state.value?.settings.names_hidden ?? state.value?.settings.guests))
  /** How the others see me in such a room ("P3", or the name I show), else null. */
  const seenAs = computed(() => {
    if (!hidden.value) return null
    const me = state.value!.me
    return (me.shows_name && me.name) || `P${me.id}`
  })

  let socket: WebSocket | null = null
  let attempts = 0
  /** The next `state` is the first of this connection: a snapshot, not a change that has just happened. */
  let snapshot = true
  let retryTimer: ReturnType<typeof setTimeout> | undefined
  let silenceTimer: ReturnType<typeof setTimeout> | undefined
  let reactionSeq = 0
  /** I came in without an account. */
  let asGuest = false

  /** The question on screen and when its time started (null: not drawn yet). */
  let clock: { round: number; id: string; start: number | null; received: number } | null = null
  /** The answer without a reply yet, to send it again after a lost connection. */
  let pending: { round: number; id: string; answer: string; elapsed: number; tries: number | null } | null = null

  // ---------------------------------------------------------------- connection
  function connect(room: string, guest = false) {
    disconnect()
    asGuest = guest
    code.value = room
    status.value = 'connecting'
    window.addEventListener('online', retryNow)
    document.addEventListener('visibilitychange', onVisible)
    open()
  }

  function open() {
    clearTimeout(retryTimer)
    snapshot = true
    let ws: WebSocket
    try {
      ws = new WebSocket(liveSocketUrl(code.value!))
    } catch {
      retryLater()
      return
    }
    socket = ws
    armSilence(CONNECT_TIMEOUT_MS)
    ws.onmessage = (e) => {
      if (ws === socket) receive(e.data)
    }
    ws.onclose = (e) => {
      if (ws === socket) lost(e.code)
    }
  }

  /** Forget the current socket (its late events are ignored) and close it. */
  function drop() {
    clearTimeout(silenceTimer)
    const ws = socket
    socket = null
    if (!ws) return
    ws.onmessage = ws.onclose = null
    try {
      ws.close(1000)
    } catch {
      /* already closed */
    }
  }

  function lost(why: number) {
    drop()
    if (isFinalClose(why)) finish(why)
    else retryLater()
  }

  /** It is over on the server's side: say why and stay there. */
  function finish(why: number) {
    clearTimeout(retryTimer)
    drop()
    closeCode.value = why
    status.value = 'closed'
    sending.value = false
    pending = null
  }

  function retryLater() {
    status.value = 'reconnecting'
    const n = attempts++
    clearTimeout(retryTimer)
    retryTimer = setTimeout(open, reconnectDelay(n))
    // A refused handshake looks like a lost connection: now and then ask why with a normal request.
    if (n % 3 === 2) void askWhy()
  }

  async function askWhy() {
    const room = code.value!
    if (asGuest) {
      // keeps my place if I still have it, says why if not
      try {
        await api.liveGuest(room)
      } catch (e) {
        const why = guestRefusal(e)
        if (why != null && stillTrying(room)) finish(why)
      }
      return
    }
    try {
      const p = await api.livePreview(room)
      if (p.reason === 'removed' && stillTrying(room)) finish(CLOSE.removed)
    } catch (e) {
      // (an ended session is handled for the whole app in main.ts)
      if (e instanceof ApiError && e.code === 'not_found' && stillTrying(room)) finish(CLOSE.notFound)
    }
  }
  const stillTrying = (room: string) => code.value === room && status.value === 'reconnecting'

  function retryNow() {
    if (status.value !== 'reconnecting' || socket) return
    open()
  }
  function onVisible() {
    if (document.visibilityState === 'visible') retryNow()
  }

  /** Reconnect if nothing arrives in `ms`. */
  function armSilence(ms: number | null) {
    clearTimeout(silenceTimer)
    if (ms == null) return
    silenceTimer = setTimeout(() => {
      drop()
      retryLater()
    }, ms)
  }
  function armPhase(s: LiveState, endsIn: number | null) {
    armSilence(endsIn == null ? null : endsIn + (s.phase === 'sudden_intro' ? SILENCE_MS.sudden_intro : SILENCE_MS.default))
  }

  /** Close the connection and forget the room; the place in the room is kept on the server. */
  function disconnect() {
    clearTimeout(retryTimer)
    window.removeEventListener('online', retryNow)
    document.removeEventListener('visibilitychange', onVisible)
    drop()
    attempts = 0
    clock = pending = null
    code.value = closeCode.value = state.value = endsAt.value = verdict.value = refusal.value = skills.value = null
    hurry.value = sending.value = false
    reactions.value = []
    status.value = 'idle'
  }

  /** Give up the place in the room. */
  function leave() {
    send({ type: 'leave' })
    disconnect()
  }

  // ---------------------------------------------------------------- server → page
  function receive(data: unknown) {
    let m: LiveServerMessage
    try {
      m = JSON.parse(String(data)) as LiveServerMessage
    } catch {
      return
    }
    switch (m?.type) {
      case 'state':
        onState(m)
        break
      case 'progress': {
        const s = state.value
        if (s?.phase !== 'question') return
        const end = now() + m.ends_in_ms
        if (endsAt.value != null && end < endsAt.value - 1500) hurry.value = true
        endsAt.value = end
        armPhase(s, m.ends_in_ms)
        state.value = { ...s, answered: m.answered, answering: m.answering }
        break
      }
      case 'answer_result': {
        const s = state.value
        if (s?.phase !== 'question' || s.round !== m.round) return
        settle()
        const done = m.correct || m.tries_left <= 0
        verdict.value = m.correct ? null : 'wrong'
        state.value = { ...s, me: { ...s.me, tries_left: m.tries_left, done, correct: done ? m.correct : null } }
        break
      }
      case 'invalid_answer':
        if (state.value?.round !== m.round) return
        settle()
        verdict.value = 'invalid'
        break
      case 'reaction': {
        const key = ++reactionSeq
        reactions.value = [...reactions.value.slice(-3), { key, name: m.name, reaction: m.reaction }]
        setTimeout(() => (reactions.value = reactions.value.filter((r) => r.key !== key)), REACTION_MS)
        break
      }
      case 'error':
        settle()
        refusal.value = m.code
        break
    }
  }

  function settle() {
    pending = null
    sending.value = false
  }

  function onState(s: LiveState) {
    const first = snapshot
    const before = state.value
    snapshot = false
    attempts = 0
    status.value = 'open'
    if (s.skills) skills.value = s.skills
    endsAt.value = s.ends_in_ms == null ? null : now() + s.ends_in_ms
    armPhase(s, s.ends_in_ms)
    if (before?.phase !== s.phase || before.round !== s.round) refusal.value = null

    const q = s.phase === 'question' ? s.question : null
    const same = !!q && clock?.round === s.round && clock.id === q.id
    if (!same) {
      hurry.value = false
      verdict.value = null
      clock = null
      if (q) {
        const limit = PACE_SECONDS[s.settings.pace].question * 1000
        clock = {
          round: s.round!,
          id: q.id,
          received: now(),
          // Coming (back) into a question already running: it started when the server says so.
          start: first ? now() - Math.max(0, limit - (s.ends_in_ms ?? limit)) : null,
        }
      }
    }
    // The same question object while it is on screen, so nothing of it is drawn again.
    if (before?.question && s.question && before.question.id === s.question.id) s = { ...s, question: before.question }
    state.value = s

    if (pending && !(same && pending.round === s.round && !s.me.done)) settle()
    if (pending && first) {
      if (s.me.tries_left === pending.tries) sendAnswer()
      else {
        // it did arrive, only the reply was lost
        settle()
        verdict.value = 'wrong'
      }
    }
  }

  // ---------------------------------------------------------------- page → server
  function send(m: LiveClientMessage): boolean {
    if (!socket || socket.readyState !== 1 || status.value !== 'open') return false
    socket.send(JSON.stringify(m))
    return true
  }
  /** A host action or a reaction; its refusal arrives as an `error`. */
  function act(m: LiveClientMessage) {
    refusal.value = null
    return send(m)
  }

  /** The question is on the screen: its time starts now (only the first call of each question counts). */
  function drawn() {
    if (clock && clock.start == null) clock.start = now()
  }

  function answer(text: string) {
    const s = state.value
    if (!s || !clock || s.phase !== 'question' || !answersNow(s) || s.me.done || sending.value) return
    verdict.value = null
    refusal.value = null
    sending.value = true
    pending = {
      round: clock.round,
      id: clock.id,
      answer: text,
      elapsed: Math.max(0, Math.round(now() - (clock.start ?? clock.received))),
      tries: s.me.tries_left,
    }
    sendAnswer()
  }
  /** Without a connection it waits: the next snapshot sends it (or shows that it had arrived). */
  function sendAnswer() {
    if (pending) send({ type: 'answer', round: pending.round, answer: pending.answer, elapsed_ms: pending.elapsed })
  }

  return {
    code,
    status,
    connected,
    closeCode,
    state,
    endsAt,
    hurry,
    verdict,
    sending,
    refusal,
    reactions,
    skills,
    hidden,
    seenAs,
    connect,
    disconnect,
    leave,
    drawn,
    answer,
    start: () => act({ type: 'start' }),
    end: () => act({ type: 'end' }),
    again: () => act({ type: 'again' }),
    lock: (locked: boolean) => act({ type: 'lock', locked }),
    openToAll: (open: boolean) => act({ type: 'open', open }),
    showName: (show: boolean) => act({ type: 'show_name', show }),
    remove: (id: number) => act({ type: 'remove', id }),
    configure: (s: LiveSettings) => act({ type: 'settings', ...s }),
    react: (reaction: DuelReaction) => act({ type: 'reaction', reaction }),
  }
})
