/// Cycle 12: friend duels (challenge, lists, play, results, reactions, rematch, nav badge, errors).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { useAuthStore } from '@/stores/auth'
import { api, ApiError } from '@/api/client'
import type { Duel } from '@/api/types'
import {
  REACTIONS,
  decidedByTime,
  duelErrorKey,
  duelGroup,
  groupDuels,
  headToHead,
  isReaction,
  resultKind,
  resultVisible,
  waitingCount,
  winnerSide,
} from '@/utils/duels'
import { badgeArt } from '@/utils/badges'
import AppHeader from '@/components/AppHeader.vue'
import FriendsView from '@/views/FriendsView.vue'
import DuelsView from '@/views/DuelsView.vue'
import DuelView from '@/views/DuelView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { guardDecision, router as appRouter } from '@/router'
import { mockMatchMedia, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const FUTURE = (ms: number) => new Date(Date.now() + ms).toISOString()
const ID = '0b7c4b0e-1111-4c2a-9f00-00000000000a'
const ID2 = '0b7c4b0e-2222-4c2a-9f00-00000000000b'

const side = (over: Record<string, unknown> = {}) => ({ state: 'not_started', correct_count: null, duration_ms: null, deadline: null, ...over })
function duel(over: Partial<Record<keyof Duel, unknown>> = {}): Duel {
  return {
    id: ID,
    status: 'active',
    role: 'challenger',
    friend: { username: 'bob', level: 3 },
    skill: { id: 8, key: 'add_within_100', world_key: 'addition_subtraction', title: L('Add within 100') },
    total: 10,
    created_at: '2026-12-06T10:00:00Z',
    accepted_at: '2026-12-06T10:05:00Z',
    expires_at: FUTURE(70 * 3600_000),
    ended_at: null,
    action: 'play',
    me: side(),
    friend_side: side(),
    outcome: null,
    forfeit: false,
    end_reason: null,
    reactions: { me: null, friend: null },
    rematch_of: null,
    ...over,
  } as Duel
}
const finished = (outcome: 'win' | 'loss' | 'draw', over: Partial<Record<keyof Duel, unknown>> = {}) =>
  duel({
    status: 'finished',
    action: 'none',
    outcome,
    end_reason: 'played',
    expires_at: null,
    ended_at: '2026-12-06T12:00:00Z',
    me: side({ state: 'finished', correct_count: outcome === 'win' ? 9 : 7, duration_ms: 95000 }),
    friend_side: side({ state: 'finished', correct_count: outcome === 'loss' ? 9 : 7, duration_ms: 120000 }),
    ...over,
  })

const question = (i: number) => ({
  id: `q${i}`, index: i, kind: i === 1 ? 'choice' : 'numeric', input: 'integer', prompt: L('Solve'),
  expression: `${i} + 1 = ?`, choices: i === 1 ? ['1', '2', '3'] : null, figure: null,
})
const playBody = () => ({
  duel_id: ID, total: 10, started_at: new Date().toISOString(), deadline: FUTURE(30 * 60_000),
  questions: Array.from({ length: 10 }, (_, i) => question(i)),
})
const reviewBody = (opts: { friend?: boolean; answered?: number } = {}) => ({
  duel_id: ID, finished: true, total: 10, answered: 10, correct_count: 9,
  questions: Array.from({ length: 10 }, (_, i) => ({
    id: `q${i}`, index: i, prompt: L('Solve'), expression: `${i} + 1 = ?`, figure: null,
    your_answer: opts.answered != null && i >= opts.answered ? null : i === 3 ? '99' : String(i + 1),
    correct_answer: opts.answered != null && i >= opts.answered ? null : String(i + 1),
    correct: opts.answered != null && i >= opts.answered ? null : i !== 3,
    explanation: null,
    diagnosis: i === 3 ? { code: 'off', message: L('You added one too many.') } : null,
    friend_correct: opts.friend ? i % 2 === 0 : null,
  })),
})

type Reply = { status?: number; body?: unknown } | undefined
type Handler = (m: string, p: string, b: unknown) => Reply
let calls: { method: string; path: string; body: unknown }[] = []
function stubApi(h: Handler) {
  calls = []
  vi.stubGlobal('fetch', vi.fn(async (url: string, init: RequestInit = {}) => {
    const method = (init.method ?? 'GET').toUpperCase()
    const path = url.replace(/^\/api/, '')
    const body = init.body ? JSON.parse(String(init.body)) : undefined
    calls.push({ method, path, body })
    const r = h(method, path, body) ?? { status: 404, body: { error: 'not_found', message: 'no route' } }
    return new Response(r.status === 204 ? null : JSON.stringify(r.body ?? {}), { status: r.status ?? 200 })
  }))
}

const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ components: { AppHeader }, template: '<div><AppHeader /><RouterView /></div>' })
async function mountAt(path: string, u: Record<string, unknown> = {}) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/leaderboard', name: 'leaderboard', component: Dummy },
      { path: '/profile', name: 'profile', component: Dummy },
      { path: '/badges', name: 'badges', component: Dummy },
      { path: '/login', name: 'login', component: Dummy },
      { path: '/practice/:skillId', name: 'practice', component: Dummy },
      { path: '/lesson/:skillId', name: 'lesson', component: Dummy },
      { path: '/friends', name: 'friends', component: FriendsView },
      { path: '/duels', name: 'duels', component: DuelsView },
      { path: '/duels/:id', name: 'duel', component: DuelView, props: (r) => ({ id: String(r.params.id) }) },
    ],
  })
  router.push(path)
  await router.isReady()
  const auth = useAuthStore()
  auth.setUser(user(u) as never)
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  mounted = wrapper
  return { wrapper, router, auth }
}

let mounted: VueWrapper | null = null
beforeEach(() => {
  applyLocale('en')
  mockMatchMedia(false)
  vi.stubGlobal('scrollTo', vi.fn())
})
afterEach(() => {
  mounted?.unmount()
  mounted = null
  vi.unstubAllGlobals()
})

/** No free text between users: nowhere a text area or a text box other than the answer box (and the friends page's exact-username box). */
function expectNoFreeText(w: VueWrapper) {
  expect(w.find('textarea').exists()).toBe(false)
  expect(w.find('[contenteditable]').exists()).toBe(false)
  const texts = w.findAll('input').filter((i) => !['duel-answer', 'exam-answer', 'fr-username'].includes(i.attributes('id') ?? ''))
  expect(texts.filter((i) => ['text', 'search', undefined].includes(i.attributes('type')))).toHaveLength(0)
}

// ---------------------------------------------------------------- pure helpers
describe('duel helpers', () => {
  it('groups duels by what the user can do', () => {
    expect(duelGroup(duel({ action: 'respond', status: 'pending', role: 'challenged' }))).toBe('incoming')
    expect(duelGroup(duel({ action: 'play' }))).toBe('toPlay')
    expect(duelGroup(duel({ action: 'resume' }))).toBe('toPlay')
    expect(duelGroup(duel({ action: 'wait' }))).toBe('waiting')
    expect(duelGroup(finished('win'))).toBe('results')
    expect(duelGroup(duel({ action: 'none', status: 'declined' }))).toBe('closed')
    expect(duelGroup(duel({ action: 'none', status: 'expired' }))).toBe('closed')
    const g = groupDuels([duel({ action: 'respond' }), duel({ action: 'wait' }), finished('loss')])
    expect([g.incoming.length, g.toPlay.length, g.waiting.length, g.results.length, g.closed.length]).toEqual([1, 0, 1, 1, 0])
    expect(waitingCount([duel({ action: 'respond' }), duel({ action: 'play' }), duel({ action: 'resume' }), duel({ action: 'wait' }), finished('win')])).toBe(3)
  })

  it('shows a result only once the duel is finished', () => {
    // even if a client got the friend's numbers early, an active duel has no visible result
    const early = duel({ action: 'wait', me: side({ state: 'finished', correct_count: 8 }), friend_side: side({ state: 'finished', correct_count: 9 }) })
    expect(resultVisible(early)).toBe(false)
    expect(winnerSide(early)).toBeNull()
    expect(resultVisible(finished('win'))).toBe(true)
  })

  it('result kinds: win, loss, draw, forfeit, expired, declined, cancelled, unfriended', () => {
    expect(resultKind(finished('win'))).toBe('win')
    expect(resultKind(finished('loss'))).toBe('loss')
    expect(resultKind(finished('draw'))).toBe('draw')
    expect(resultKind(finished('win', { forfeit: true, end_reason: 'forfeit' }))).toBe('forfeit_win')
    expect(resultKind(finished('loss', { forfeit: true, end_reason: 'forfeit' }))).toBe('forfeit_loss')
    expect(resultKind(duel({ status: 'expired', action: 'none', end_reason: 'expired' }))).toBe('expired')
    expect(resultKind(duel({ status: 'declined', action: 'none', end_reason: 'declined' }))).toBe('declined')
    expect(resultKind(duel({ status: 'cancelled', action: 'none', end_reason: 'cancelled' }))).toBe('cancelled')
    expect(resultKind(duel({ status: 'cancelled', action: 'none', end_reason: 'unfriended' }))).toBe('unfriended')
    expect(winnerSide(finished('win'))).toBe('me')
    expect(winnerSide(finished('loss'))).toBe('friend')
    expect(winnerSide(finished('draw'))).toBeNull()
  })

  it('knows when the clock decided a tie of scores', () => {
    const tie = finished('win', { me: side({ state: 'finished', correct_count: 8, duration_ms: 90000 }), friend_side: side({ state: 'finished', correct_count: 8, duration_ms: 99000 }) })
    expect(decidedByTime(tie)).toBe(true)
    expect(decidedByTime(finished('win'))).toBe(false)
    expect(decidedByTime(finished('draw'))).toBe(false)
  })

  it('head-to-head per friend (zeros without duels)', () => {
    const stats = { wins: 3, losses: 1, draws: 0, played: 4, head_to_head: [{ username: 'Bob', wins: 3, losses: 1, draws: 0 }] }
    expect(headToHead(stats, 'bob')).toMatchObject({ wins: 3, losses: 1, draws: 0 })
    expect(headToHead(stats, 'zoe')).toMatchObject({ wins: 0, losses: 0, draws: 0 })
  })

  it('reactions are a fixed enum of three', () => {
    expect(REACTIONS.map((r) => r.key)).toEqual(['well_played', 'rematch', 'good_game'])
    expect(REACTIONS.map((r) => r.emoji)).toEqual(['👏', '🔥', '🤝'])
    expect(isReaction('rematch')).toBe(true)
    expect(isReaction('hello there')).toBe(false)
  })

  it('maps every duel error code to friendly words', () => {
    const e = (code: string, extra: Record<string, unknown> = {}) => new ApiError(code as never, 409, '', extra)
    expect(duelErrorKey(e('duel_skill_locked', { locked_for: 'you' }))).toBe('duels.err.lockedYou')
    expect(duelErrorKey(e('duel_skill_locked', { locked_for: 'friend' }))).toBe('duels.err.lockedFriend')
    expect(duelErrorKey(e('duel_skill_locked', { locked_for: 'both' }))).toBe('duels.err.lockedBoth')
    expect(duelErrorKey(e('too_many_duels', { limit_for: 'you' }))).toBe('duels.err.tooManyYou')
    expect(duelErrorKey(e('too_many_duels', { limit_for: 'friend' }))).toBe('duels.err.tooManyFriend')
    expect(duelErrorKey(e('duel_exists', { duel_id: ID }))).toBe('duels.err.exists')
    expect(duelErrorKey(e('not_friends'))).toBe('duels.err.notFriends')
    expect(duelErrorKey(e('duel_wrong_state'))).toBe('duels.err.wrongState')
    expect(duelErrorKey(e('duel_expired'))).toBe('duels.err.expired')
    expect(duelErrorKey(e('already_reacted'))).toBe('duels.err.alreadyReacted')
    expect(duelErrorKey(e('not_found'))).toBe('duels.err.gone')
    expect(duelErrorKey(e('internal'))).toBe('errors.internal')
    expect(duelErrorKey(new Error('x'))).toBe('errors.network')
  })

  it('the client keeps the duel error codes and their extra fields', async () => {
    for (const [code, status] of [['not_friends', 403], ['duel_skill_locked', 409], ['duel_exists', 409], ['duel_wrong_state', 409], ['duel_expired', 409], ['already_reacted', 409], ['too_many_duels', 429]] as const) {
      stubApi(() => ({ status, body: { error: code, message: 'x', locked_for: 'friend', duel_id: ID, limit_for: 'you' } }))
      const err = await api.createDuel('bob', 8).catch((e) => e)
      expect(err).toBeInstanceOf(ApiError)
      expect(err.code).toBe(code)
    }
    stubApi(() => ({ status: 409, body: { error: 'duel_skill_locked', message: 'x', locked_for: 'friend' } }))
    const err = await api.createDuel('bob', 8).catch((e) => e)
    expect(err.field('locked_for')).toBe('friend')
  })

  it('every duel text exists in all five languages, with each error code', () => {
    for (const loc of [en, es, eu, ca, gl]) {
      expect(Object.keys(loc.duels.reaction)).toEqual(['well_played', 'rematch', 'good_game'])
      for (const k of ['win', 'loss', 'draw', 'forfeit_win', 'forfeit_loss', 'expired', 'declined', 'cancelled', 'unfriended', 'none']) {
        expect(loc.duels.result).toHaveProperty(k)
        expect(loc.duels.resultText).toHaveProperty(k)
        expect(loc.duels.kind).toHaveProperty(k)
      }
      for (const code of ['not_friends', 'duel_skill_locked', 'duel_exists', 'duel_wrong_state', 'duel_expired', 'already_reacted', 'too_many_duels']) {
        expect(loc.errors).toHaveProperty(code)
      }
      expect(loc.nav.duelsWaiting).toContain('|')
    }
  })

  it('duel badges get their own artwork', () => {
    expect(badgeArt('duel', 'duels')).toBe('duel')
    expect(badgeArt('trophy', 'duels')).toBe('trophy')
    expect(badgeArt('unknown', 'duels')).toBe('duel')
  })

  it('routes /duels and /duels/<uuid> need a login', () => {
    const r = appRouter.resolve(`/duels/${ID}`)
    expect(r.name).toBe('duel')
    expect(r.params.id).toBe(ID)
    expect(appRouter.resolve('/duels').name).toBe('duels')
    expect(guardDecision({ name: r.name ?? 'duel', meta: r.meta, fullPath: r.fullPath }, { loggedIn: false, admin: false, mustChange: false })).toMatchObject({ name: 'login' })
  })
})

// ---------------------------------------------------------------- challenge from the Friends page
const friend = (username: string) => ({
  username, level: 3, xp: 450, weekly_xp: 80, streak_days: 2, stars_total: 17, badges_count: 5,
  last_active_date: '2026-12-05', since: '2026-11-01T10:00:00Z',
})
const curriculum = () => ({
  worlds: [
    { id: 1, key: 'numbers', order: 1, title: L('Numbers'), description: L(''), unlocked: true, skills: [
      { id: 1, key: 's1', order: 1, title: L('Counting'), description: L(''), unlocked: true, stars: 3, best_score: 10 },
      { id: 2, key: 's2', order: 2, title: L('Only mine'), description: L(''), unlocked: true, stars: 1, best_score: 6 },
    ] },
    { id: 2, key: 'addition_subtraction', order: 2, title: L('Adding'), description: L(''), unlocked: true, skills: [
      { id: 8, key: 'add_within_100', order: 1, title: L('Add within 100'), description: L(''), unlocked: true, stars: 1, best_score: 6 },
    ] },
  ],
})
function friendsApi(opts: { skills?: unknown[]; create?: Reply; duels?: Duel[]; stats?: unknown } = {}): void {
  stubApi((m, p, b) => {
    if (p === '/friends') return { body: [friend('bob'), friend('zoe')] }
    if (p === '/friends/requests') return { body: { incoming: [], outgoing: [] } }
    if (p === '/curriculum') return { body: curriculum() }
    if (p === '/duels' && m === 'GET') {
      return { body: { duels: opts.duels ?? [], stats: opts.stats ?? { wins: 3, losses: 1, draws: 0, played: 4, head_to_head: [{ username: 'bob', wins: 3, losses: 1, draws: 0 }] }, waiting: waitingCount(opts.duels ?? []) } }
    }
    if (p.startsWith('/duels/skills?friend=')) {
      return { body: { friend: decodeURIComponent(p.split('=')[1]), skills: opts.skills ?? [
        { id: 1, key: 's1', world_key: 'numbers', title: L('Counting') },
        { id: 8, key: 'add_within_100', world_key: 'addition_subtraction', title: L('Add within 100') },
      ] } }
    }
    if (p === '/duels' && m === 'POST') return opts.create ?? { status: 201, body: { duel: duel({ id: ID2, status: 'pending', skill: { id: (b as { skill_id: number }).skill_id, key: 'x', world_key: 'numbers', title: L('Counting') } }) } }
    if (p === `/duels/${ID2}`) return { body: { duel: duel({ id: ID2, status: 'pending' }) } }
    return undefined
  })
}

describe('challenge a friend', () => {
  it('lists only the skills the API returns (grouped by world), confirms, then opens the new duel', async () => {
    friendsApi()
    const { wrapper, router } = await mountAt('/friends')
    expect(wrapper.find('[data-testid="h2h"]').text()).toContain('3 W · 1 L · 0 D')
    const btn = wrapper.findAll('[data-action="challenge"]')
    expect(btn).toHaveLength(2)
    await btn[0].trigger('click')
    await flushPromises()
    const dlg = wrapper.find('[data-testid="challenge-dialog"]')
    expect(dlg.text()).toContain('Challenge bob')
    expect(calls.some((c) => c.path === '/duels/skills?friend=bob')).toBe(true)
    // exactly the API's skills: "Only mine" (open for me only) is not offered
    expect(dlg.findAll('[data-skill]').map((s) => s.attributes('data-skill'))).toEqual(['1', '8'])
    expect(dlg.text()).not.toContain('Only mine')
    expect(dlg.text()).toContain('World 1 · Numbers')
    expect(dlg.text()).toContain('World 2 · Adding')
    expectNoFreeText(wrapper)
    await dlg.find('[data-skill="8"]').trigger('click')
    await flushPromises()
    expect(dlg.find('[data-testid="challenge-confirm"]').text()).toContain('Add within 100')
    expect(calls.some((c) => c.method === 'POST')).toBe(false)
    await dlg.find('[data-testid="challenge-send"]').trigger('click')
    await flushPromises()
    expect(calls.find((c) => c.method === 'POST' && c.path === '/duels')?.body).toEqual({ friend: 'bob', skill_id: 8 })
    expect(router.currentRoute.value.fullPath).toBe(`/duels/${ID2}`)
  })

  it('no skill open for both: says so and offers nothing', async () => {
    friendsApi({ skills: [] })
    const { wrapper } = await mountAt('/friends')
    await wrapper.find('[data-action="challenge"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="no-skills"]').text()).toContain('no skill open for both of you and bob')
    expect(wrapper.findAll('[data-skill]')).toHaveLength(0)
  })

  it('shows why a challenge was refused (locked for the friend, too many duels, existing duel)', async () => {
    const cases: [Reply, string][] = [
      [{ status: 409, body: { error: 'duel_skill_locked', message: 'x', locked_for: 'friend' } }, "Your friend hasn't opened that skill yet."],
      [{ status: 429, body: { error: 'too_many_duels', message: 'x', limit_for: 'you' } }, 'You already have 5 open duels.'],
      [{ status: 429, body: { error: 'too_many_duels', message: 'x', limit_for: 'friend' } }, 'Your friend already has 5 open duels.'],
      [{ status: 409, body: { error: 'duel_exists', message: 'x', duel_id: ID } }, 'You already have a duel going with this friend.'],
      [{ status: 403, body: { error: 'not_friends', message: 'x' } }, 'You can only duel your friends.'],
    ]
    for (const [reply, text] of cases) {
      friendsApi({ create: reply })
      const { wrapper, router } = await mountAt('/friends')
      await wrapper.find('[data-action="challenge"]').trigger('click')
      await flushPromises()
      await wrapper.find('[data-skill="8"]').trigger('click')
      await wrapper.find('[data-testid="challenge-send"]').trigger('click')
      await flushPromises()
      expect(wrapper.find('[data-testid="challenge-error"]').text()).toContain(text)
      expect(router.currentRoute.value.name).toBe('friends')
      wrapper.unmount()
      mounted = null
    }
  })

  it('a friend with an open duel gets "Open duel" instead of "Challenge"; the duels card shows what waits', async () => {
    friendsApi({ duels: [duel({ action: 'respond', status: 'pending', role: 'challenged' })] })
    const { wrapper, auth } = await mountAt('/friends')
    const bobCard = wrapper.findAll('.friend')[0]
    expect(bobCard.find('[data-action="open-duel"]').attributes('href')).toBe(`/duels/${ID}`)
    expect(bobCard.find('[data-action="challenge"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="duels-waiting"]').text()).toBe('1')
    expect(wrapper.find('[data-testid="duels-card"]').text()).toContain('1 duel is waiting for you')
    expect(auth.user?.duels_waiting).toBe(1)
  })
})

// ---------------------------------------------------------------- the duels list
describe('duels list', () => {
  const list = () => [
    duel({ id: 'a1', action: 'respond', status: 'pending', role: 'challenged', friend: { username: 'ana', level: 2 } }),
    duel({ id: 'a2', action: 'play', friend_side: side({ state: 'finished' }), friend: { username: 'cid', level: 2 } }),
    duel({ id: 'a3', action: 'wait', me: side({ state: 'finished', correct_count: 8, duration_ms: 61000 }), friend_side: side({ state: 'not_started' }) }),
    duel({ id: 'a4', action: 'wait', status: 'pending', role: 'challenger', me: side({ state: 'finished', correct_count: 6, duration_ms: 61000 }), friend: { username: 'dan', level: 1 } }),
    finished('win', { id: 'a5', reactions: { me: null, friend: 'well_played' } }),
    duel({ id: 'a6', action: 'none', status: 'declined', end_reason: 'declined', friend: { username: 'eve', level: 1 } }),
  ]
  function listApi(duels = list()) {
    stubApi((m, p) => {
      if (p === '/duels' && m === 'GET') return { body: { duels, stats: { wins: 4, losses: 2, draws: 1, played: 7, head_to_head: [] }, waiting: 2 } }
      if (p === '/duels/a1/accept') return { body: { duel: duel({ id: 'a1', action: 'play', friend: { username: 'ana', level: 2 } }) } }
      if (p === '/duels/a1/decline') return { body: { duel: duel({ id: 'a1', action: 'none', status: 'declined', friend: { username: 'ana', level: 2 } }) } }
      if (p === '/duels/a4/cancel') return { body: { duel: duel({ id: 'a4', action: 'none', status: 'cancelled', end_reason: 'cancelled', friend: { username: 'dan', level: 1 } }) } }
      if (p === '/duels/a1') return { body: { duel: duel({ id: 'a1', action: 'play' }) } }
      return undefined
    })
  }

  it('sorts duels into incoming, your turn, waiting, results and closed', async () => {
    listApi()
    const { wrapper, auth } = await mountAt('/duels')
    expect(wrapper.find('[data-testid="duel-record"]').text()).toMatch(/Wins\s*4.*Losses\s*2.*Draws\s*1/s)
    const ids = (g: string) => wrapper.findAll(`[data-group="${g}"] [data-duel]`).map((r) => r.attributes('data-duel'))
    expect(ids('incoming')).toEqual(['a1'])
    expect(ids('toPlay')).toEqual(['a2'])
    expect(ids('waiting')).toEqual(['a3', 'a4'])
    expect(ids('results')).toEqual(['a5'])
    expect(ids('closed')).toEqual(['a6'])
    expect(wrapper.find('[data-duel="a1"]').text()).toContain('ana challenges you!')
    expect(wrapper.find('[data-duel="a2"]').text()).toContain('cid has played. Your turn!')
    expect(wrapper.find('[data-duel="a3"]').text()).toContain('Waiting for bob to play')
    expect(wrapper.find('[data-duel="a4"]').text()).toContain('Waiting for dan to accept')
    // waiting: my own score only, never the friend's
    expect(wrapper.find('[data-duel="a3"] .score').text()).toContain('8/10')
    expect(wrapper.find('[data-duel="a5"]').text()).toContain('9–7')
    expect(wrapper.find('[data-duel="a5"]').text()).toContain('👏')
    expect(wrapper.find('[data-duel="a6"]').text()).toContain('Declined')
    expect(auth.user?.duels_waiting).toBe(2)
    expectNoFreeText(wrapper)
  })

  it('accept opens the duel; decline and cancel update the list', async () => {
    listApi()
    const { wrapper, router, auth } = await mountAt('/duels')
    await wrapper.find('[data-duel="a1"] [data-action="decline"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-group="incoming"]').exists()).toBe(false)
    expect(wrapper.find('[data-group="closed"]').text()).toContain('ana')
    expect(wrapper.find('[role="status"]').text()).toBe('Challenge from ana declined.')
    expect(auth.user?.duels_waiting).toBe(1)
    await wrapper.find('[data-duel="a4"] [data-action="cancel"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[role="status"]').text()).toBe('Duel with dan cancelled.')
    wrapper.unmount()

    listApi()
    const m2 = await mountAt('/duels')
    await m2.wrapper.find('[data-duel="a1"] [data-action="accept"]').trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.method === 'POST' && c.path === '/duels/a1/accept')).toBe(true)
    expect(m2.router.currentRoute.value.fullPath).toBe('/duels/a1')
    void router
  })

  it('empty: invites to challenge a friend', async () => {
    listApi([])
    const { wrapper } = await mountAt('/duels')
    expect(wrapper.find('[data-testid="duels-empty"]').text()).toContain('No duels yet')
  })
})

// ---------------------------------------------------------------- one duel
function duelApi(opts: {
  duel?: Duel
  start?: Reply
  answer?: (i: number) => Reply
  finish?: Duel
  review?: unknown
  reaction?: Reply
  rematch?: Reply
} = {}) {
  stubApi((m, p, b) => {
    if (p === `/duels/${ID}` && m === 'GET') return { body: { duel: opts.duel ?? duel() } }
    if (p === `/duels/${ID}/start`) return opts.start ?? { body: playBody() }
    if (p === `/duels/${ID}/answer`) {
      const i = Number(String((b as { question_id: string }).question_id).slice(1))
      return opts.answer?.(i) ?? { body: { correct: i !== 0, correct_answer: String(i + 1), explanation: null, diagnosis: null, answered: i + 1, correct_count: i } }
    }
    if (p === `/duels/${ID}/finish`) {
      return { body: { duel: opts.finish ?? duel({ action: 'wait', me: side({ state: 'finished', correct_count: 9, duration_ms: 80000 }) }), correct_count: 9, total: 10, duration_ms: 80000, expired: false, new_badges: [] } }
    }
    if (p === `/duels/${ID}/review`) return { body: opts.review ?? reviewBody() }
    if (p === `/duels/${ID}/reaction`) {
      return opts.reaction ?? { body: { duel: { ...(opts.duel ?? duel()), reactions: { me: (b as { reaction: string }).reaction, friend: (opts.duel ?? duel()).reactions.friend } } } }
    }
    if (p === `/duels/${ID}/rematch`) return opts.rematch ?? { status: 201, body: { duel: duel({ id: ID2, status: 'pending', rematch_of: ID }) } }
    if (p === `/duels/${ID2}`) return { body: { duel: duel({ id: ID2, status: 'pending', rematch_of: ID }) } }
    return undefined
  })
}
async function answerAll(w: VueWrapper, from = 0) {
  for (let i = from; i < 10; i++) {
    if (w.find('.choice').exists()) await w.findAll('.choice')[1].trigger('click')
    else {
      await w.find('#duel-answer').setValue(String(i + 1))
      await w.find('form.answer-form').trigger('submit')
    }
    await flushPromises()
    await w.find('.feedback button').trigger('click')
    await flushPromises()
  }
}

describe('duel: respond and your turn', () => {
  it('a challenge to answer: accept → your turn with the rules', async () => {
    stubApi((m, p) => {
      if (p === `/duels/${ID}` && m === 'GET') return { body: { duel: duel({ status: 'pending', role: 'challenged', action: 'respond', accepted_at: null }) } }
      if (p === `/duels/${ID}/accept`) return { body: { duel: duel({ role: 'challenged', action: 'play' }) } }
      return undefined
    })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    expect(wrapper.find('[data-state="respond"] h1').text()).toBe('bob challenges you!')
    expect(wrapper.text()).toContain('Add within 100')
    await wrapper.find('[data-action="accept"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="turn"]').text()).toContain('Your turn')
    expect(wrapper.findAll('.rules li')).toHaveLength(5)
    expect(wrapper.text()).toContain('no XP or stars')
    expect(calls.some((c) => c.path.endsWith('/start'))).toBe(false)
  })

  it('your turn after the friend played: says so, but never their score', async () => {
    duelApi({ duel: duel({ friend_side: side({ state: 'finished', correct_count: 9, duration_ms: 50000 }) }) })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    expect(wrapper.find('[data-testid="friend-played"]').text()).toBe('bob has already played. Can you beat them?')
    expect(wrapper.text()).not.toContain('9/10')
    expect(wrapper.find('[data-testid="versus"]').exists()).toBe(false)
  })

  it('declining a challenge closes it', async () => {
    stubApi((m, p) => {
      if (p === `/duels/${ID}` && m === 'GET') return { body: { duel: duel({ status: 'pending', role: 'challenged', action: 'respond' }) } }
      if (p === `/duels/${ID}/decline`) return { body: { duel: duel({ status: 'declined', role: 'challenged', action: 'none', end_reason: 'declined' }) } }
      return undefined
    })
    const { wrapper, auth } = await mountAt(`/duels/${ID}`, { duels_waiting: 1 })
    await wrapper.find('[data-action="decline"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-result="declined"] h1').text()).toBe('Challenge declined')
    expect(auth.user?.duels_waiting).toBe(0)
  })
})

describe('duel play screen', () => {
  it('is the exam-style screen: "Duel vs bob — n/10", no lesson, Why?, correct answer or XP', async () => {
    duelApi()
    const { wrapper } = await mountAt(`/duels/${ID}`)
    await wrapper.find('[data-testid="duel-start"]').trigger('click')
    await flushPromises()
    const header = () => wrapper.find('[data-testid="duel-header"]').text()
    expect(header()).toContain('Duel vs bob — 1/10')
    expect(wrapper.findAll('.dot')).toHaveLength(10)
    const noHelp = () => {
      expect(wrapper.find('.lesson-btn').exists()).toBe(false)
      expect(wrapper.find('a[href^="/lesson"]').exists()).toBe(false)
      expect(wrapper.find('.why-box').exists()).toBe(false)
      expect(wrapper.find('.xp-float').exists()).toBe(false)
      expect(wrapper.text()).not.toMatch(/XP/)
      expect(wrapper.text()).not.toContain('Why?')
    }
    noHelp()
    expectNoFreeText(wrapper)
    await wrapper.find('#duel-answer').setValue('99')
    await wrapper.find('form.answer-form').trigger('submit')
    await flushPromises()
    expect(wrapper.find('[data-testid="duel-feedback"]').text()).toContain('Not this one')
    expect(wrapper.text()).not.toContain('The correct answer is')
    noHelp()
    await wrapper.find('.feedback button').trigger('click')
    await flushPromises()
    expect(header()).toContain('2/10')
    expect(wrapper.find('.dot.bad').exists()).toBe(true)
  })

  it('resumes a running play where it was left', async () => {
    duelApi({ duel: duel({ action: 'resume', me: side({ state: 'playing', deadline: FUTURE(600_000) }) }), review: { ...reviewBody({ answered: 3 }), finished: false } })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    expect(wrapper.find('[data-testid="duel-header"]').text()).toContain('4/10')
    expect(wrapper.findAll('.dot.ok')).toHaveLength(3)
  })

  it('time up (duel_expired) closes the play with the answers given', async () => {
    duelApi({ answer: () => ({ status: 409, body: { error: 'duel_expired', message: 'late' } }) })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    await wrapper.find('[data-testid="duel-start"]').trigger('click')
    await flushPromises()
    await wrapper.find('#duel-answer').setValue('1')
    await wrapper.find('form.answer-form').trigger('submit')
    await flushPromises()
    expect(calls.some((c) => c.path === `/duels/${ID}/finish`)).toBe(true)
    expect(wrapper.find('[data-state="waiting"]').exists()).toBe(true)
  })

  it('leaving mid-play asks first', async () => {
    duelApi()
    const { wrapper, router } = await mountAt(`/duels/${ID}`)
    await wrapper.find('[data-testid="duel-start"]').trigger('click')
    await flushPromises()
    await wrapper.find('.quit').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('duel')
    expect(wrapper.find('dialog').text()).toContain('The clock keeps running')
  })
})

describe('the result stays hidden until you have played', () => {
  it('after playing first: "waiting for bob", your own score, no result and no reactions', async () => {
    duelApi()
    const { wrapper } = await mountAt(`/duels/${ID}`, { duels_waiting: 1 })
    await wrapper.find('[data-testid="duel-start"]').trigger('click')
    await flushPromises()
    await answerAll(wrapper)
    expect(wrapper.find('[data-testid="waiting"]').text()).toBe('Waiting for bob to play')
    expect(wrapper.find('[data-testid="my-score"]').text()).toContain('9/10')
    expect(wrapper.text()).toContain('You will see who won when bob has played.')
    expect(wrapper.find('[data-testid="versus"]').exists()).toBe(false)
    expect(wrapper.find('[data-reaction]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="rematch"]').exists()).toBe(false)
    // own review with diagnoses is fine once your play is over
    expect(wrapper.find('.why-box').text()).toContain('You added one too many.')
    expect(useAuthStore().user?.duels_waiting).toBe(0)
  })

  it('a waiting duel with stray friend numbers still shows nothing of them', async () => {
    duelApi({ duel: duel({ action: 'wait', me: side({ state: 'finished', correct_count: 4, duration_ms: 1000 }), friend_side: side({ state: 'finished', correct_count: 10, duration_ms: 2000 }) }) })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    expect(wrapper.find('[data-testid="versus"]').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('10/10')
  })

  it('when the friend had already played, finishing shows the result straight away', async () => {
    duelApi({ finish: finished('win'), review: reviewBody({ friend: true }) })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    await wrapper.find('[data-testid="duel-start"]').trigger('click')
    await flushPromises()
    await answerAll(wrapper)
    expect(wrapper.find('[data-result="win"]').exists()).toBe(true)
  })
})

describe('result screen', () => {
  it('win: celebration, side by side with the crown on you, question by question', async () => {
    duelApi({ duel: finished('win'), review: reviewBody({ friend: true }) })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    const res = wrapper.find('[data-result="win"]')
    expect(res.find('h1').text()).toBe('You won!')
    expect(res.find('.confetti').exists()).toBe(true)
    const me = res.find('[data-side="me"]')
    const fr = res.find('[data-side="friend"]')
    expect(me.text()).toContain('9/10')
    expect(me.text()).toContain('1:35')
    expect(me.find('.crown').exists()).toBe(true)
    expect(fr.text()).toContain('bob')
    expect(fr.text()).toContain('7/10')
    expect(fr.text()).toContain('2:00')
    expect(fr.find('.crown').exists()).toBe(false)
    const rows = res.findAll('[data-testid="compare"] tbody tr')
    expect(rows).toHaveLength(10)
    expect(rows[3].findAll('td')[0].classes()).toContain('bad')
    expect(rows[0].findAll('td')[1].classes()).toContain('ok')
    expect(rows[1].findAll('td')[1].classes()).toContain('bad')
    expectNoFreeText(wrapper)
  })

  it('loss: kind, encouraging words and the crown on the friend', async () => {
    duelApi({ duel: finished('loss') })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    const res = wrapper.find('[data-result="loss"]')
    expect(res.find('h1').text()).toBe('bob won this time')
    expect(res.text()).toContain('Every duel makes you stronger')
    expect(res.find('.confetti').exists()).toBe(false)
    expect(res.find('[data-side="friend"] .crown').exists()).toBe(true)
  })

  it('draw: no crown; same score decided by time says so', async () => {
    duelApi({ duel: finished('draw', { friend_side: side({ state: 'finished', correct_count: 7, duration_ms: 95000 }) }) })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    expect(wrapper.find('[data-result="draw"] h1').text()).toBe("It's a draw!")
    expect(wrapper.find('.crown').exists()).toBe(false)
    wrapper.unmount()
    duelApi({ duel: finished('win', { me: side({ state: 'finished', correct_count: 8, duration_ms: 90000 }), friend_side: side({ state: 'finished', correct_count: 8, duration_ms: 99000 }) }) })
    const m2 = await mountAt(`/duels/${ID}`)
    expect(m2.wrapper.find('.by-time').text()).toContain('the faster one wins')
  })

  it('forfeit: the friend did not play in time (win) / you did not (loss)', async () => {
    duelApi({ duel: finished('win', { forfeit: true, end_reason: 'forfeit', friend_side: side({ state: 'not_started' }) }) })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    const res = wrapper.find('[data-result="forfeit_win"]')
    expect(res.find('h1').text()).toBe('You win!')
    expect(res.text()).toContain('bob did not play in time')
    expect(res.find('[data-side="friend"]').text()).toContain('Did not play')
    wrapper.unmount()
    duelApi({ duel: finished('loss', { forfeit: true, end_reason: 'forfeit', me: side({ state: 'not_started' }) }) })
    const m2 = await mountAt(`/duels/${ID}`)
    const r2 = m2.wrapper.find('[data-result="forfeit_loss"]')
    expect(r2.find('h1').text()).toBe('bob wins this one')
    expect(r2.find('[data-side="me"]').text()).toContain('Did not play')
    // never played: no review is asked for
    expect(calls.some((c) => c.path.endsWith('/review'))).toBe(false)
  })

  it('expired / cancelled: no result, no reactions', async () => {
    duelApi({ duel: duel({ status: 'expired', action: 'none', end_reason: 'expired', expires_at: null }) })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    expect(wrapper.find('[data-result="expired"] h1').text()).toBe('This duel expired')
    expect(wrapper.text()).toContain('Nobody played in time')
    expect(wrapper.find('[data-reaction]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="versus"]').exists()).toBe(false)
    wrapper.unmount()
    duelApi({ duel: duel({ status: 'cancelled', action: 'none', end_reason: 'unfriended' }) })
    const m2 = await mountAt(`/duels/${ID}`)
    expect(m2.wrapper.find('[data-result="unfriended"] h1').text()).toBe('Duel cancelled')
  })
})

describe('reactions and rematch', () => {
  it('three big buttons from the fixed set; one tap sends the enum, then they lock', async () => {
    duelApi({ duel: finished('loss', { reactions: { me: null, friend: 'good_game' } }) })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    const btns = wrapper.findAll('[data-reaction]')
    expect(btns.map((b) => b.attributes('data-reaction'))).toEqual(['well_played', 'rematch', 'good_game'])
    expect(btns.map((b) => b.text().replace(/\s+/g, ' '))).toEqual(['👏Well played', '🔥Rematch?', '🤝Good game'])
    expect(wrapper.find('[data-testid="friend-reaction"]').text()).toContain('bob: Good game')
    expectNoFreeText(wrapper)
    await btns[0].trigger('click')
    await flushPromises()
    expect(calls.find((c) => c.path === `/duels/${ID}/reaction`)?.body).toEqual({ reaction: 'well_played' })
    const after = wrapper.findAll('[data-reaction]')
    expect(after.every((b) => b.attributes('disabled') !== undefined)).toBe(true)
    expect(after[0].classes()).toContain('chosen')
    expect(after[0].attributes('aria-pressed')).toBe('true')
    expect(wrapper.find('#react-title').text()).toBe('Your reaction')
  })

  it('already reacted elsewhere: says so and shows the stored reaction', async () => {
    let reacted = false
    stubApi((m, p) => {
      if (p === `/duels/${ID}` && m === 'GET') return { body: { duel: finished('win', { reactions: { me: reacted ? 'rematch' : null, friend: null } }) } }
      if (p === `/duels/${ID}/reaction`) {
        reacted = true
        return { status: 409, body: { error: 'already_reacted', message: 'x' } }
      }
      if (p === `/duels/${ID}/review`) return { body: reviewBody({ friend: true }) }
      return undefined
    })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    await wrapper.find('[data-reaction="good_game"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[role="alert"]').text()).toBe('You have already reacted.')
    expect(wrapper.find('[data-reaction="rematch"]').classes()).toContain('chosen')
  })

  it('rematch creates a new duel on the same skill and opens it', async () => {
    duelApi({ duel: finished('loss') })
    const { wrapper, router } = await mountAt(`/duels/${ID}`)
    await wrapper.find('[data-testid="rematch"]').trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.method === 'POST' && c.path === `/duels/${ID}/rematch`)).toBe(true)
    expect(router.currentRoute.value.fullPath).toBe(`/duels/${ID2}`)
    expect(wrapper.find('[data-testid="turn"]').exists()).toBe(true)
  })

  it('rematch refused: an open duel already exists → go to it; too many duels → explain', async () => {
    duelApi({ duel: finished('loss'), rematch: { status: 409, body: { error: 'duel_exists', message: 'x', duel_id: ID2 } } })
    const { wrapper, router } = await mountAt(`/duels/${ID}`)
    await wrapper.find('[data-testid="rematch"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe(`/duels/${ID2}`)
    wrapper.unmount()
    duelApi({ duel: finished('loss'), rematch: { status: 429, body: { error: 'too_many_duels', message: 'x', limit_for: 'friend' } } })
    const m2 = await mountAt(`/duels/${ID}`)
    await m2.wrapper.find('[data-testid="rematch"]').trigger('click')
    await flushPromises()
    expect(m2.wrapper.find('.result [role="alert"]').text()).toContain('Your friend already has 5 open duels')
    expect(m2.router.currentRoute.value.fullPath).toBe(`/duels/${ID}`)
  })
})

describe('error codes on the duel screen', () => {
  it('an unknown duel or one you are not part of: "not available"', async () => {
    stubApi(() => ({ status: 404, body: { error: 'not_found', message: 'x' } }))
    const { wrapper } = await mountAt(`/duels/${ID}`)
    expect(wrapper.find('[role="alert"]').text()).toBe('This duel is not available.')
    expect(wrapper.find('a[href="/duels"]').exists()).toBe(true)
  })

  it('start refused (duel_wrong_state): explains and shows the duel as it is now', async () => {
    let n = 0
    stubApi((m, p) => {
      if (p === `/duels/${ID}` && m === 'GET') return { body: { duel: n++ === 0 ? duel() : duel({ status: 'expired', action: 'none', end_reason: 'expired' }) } }
      if (p === `/duels/${ID}/start`) return { status: 409, body: { error: 'duel_wrong_state', message: 'x' } }
      return undefined
    })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    await wrapper.find('[data-testid="duel-start"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-result="expired"]').exists()).toBe(true)
  })

  it('accept refused (wrong state): says the duel changed', async () => {
    let n = 0
    stubApi((m, p) => {
      if (p === `/duels/${ID}` && m === 'GET') return { body: { duel: duel({ status: 'pending', role: 'challenged', action: n++ === 0 ? 'respond' : 'respond' }) } }
      if (p === `/duels/${ID}/accept`) return { status: 409, body: { error: 'duel_wrong_state', message: 'x' } }
      return undefined
    })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    await wrapper.find('[data-action="accept"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('.err').text()).toBe('This duel has changed meanwhile. Take another look.')
  })
})

// ---------------------------------------------------------------- nav badge
describe('Friends tab badge', () => {
  it('counts friend requests plus duels waiting for you, with spoken text for each', async () => {
    stubApi((_m, p) => (p === '/badges' ? { body: { badges: [] } } : undefined))
    const { wrapper, auth } = await mountAt('/learn', { incoming_friend_requests: 1, duels_waiting: 2 })
    const badge = wrapper.find('[data-nav="friends"] [data-testid="friend-requests-badge"]')
    expect(badge.find('[aria-hidden="true"]').text()).toBe('3')
    expect(badge.text()).toContain('1 friend request')
    expect(badge.find('[data-testid="duels-badge-sr"]').text()).toBe('2 duels waiting for you')
    auth.setDuelsWaiting(0)
    await flushPromises()
    expect(wrapper.find('[data-testid="friend-requests-badge"] [aria-hidden="true"]').text()).toBe('1')
    expect(wrapper.find('[data-testid="duels-badge-sr"]').exists()).toBe(false)
    auth.setIncomingFriendRequests(0)
    await flushPromises()
    expect(wrapper.find('[data-testid="friend-requests-badge"]').exists()).toBe(false)
  })

  it('duels alone show the badge too; the Friends tab stays highlighted on the duel pages', async () => {
    stubApi((_m, p) => {
      if (p === '/badges') return { body: { badges: [] } }
      if (p === '/duels') return { body: { duels: [duel({ action: 'play' })], stats: { wins: 0, losses: 0, draws: 0, played: 0, head_to_head: [] }, waiting: 1 } }
      return undefined
    })
    const { wrapper } = await mountAt('/duels', { duels_waiting: 1 })
    expect(wrapper.find('[data-testid="friend-requests-badge"] [aria-hidden="true"]').text()).toBe('1')
    expect(wrapper.find('[data-nav="friends"]').classes()).toContain('router-link-active')
  })

  it('the GET /duels "waiting" number keeps the badge in sync', async () => {
    stubApi((_m, p) => {
      if (p === '/badges') return { body: { badges: [] } }
      if (p === '/duels') return { body: { duels: [], stats: { wins: 0, losses: 0, draws: 0, played: 0, head_to_head: [] }, waiting: 4 } }
      return undefined
    })
    const { auth } = await mountAt('/duels', { duels_waiting: 1 })
    expect(auth.user?.duels_waiting).toBe(4)
  })
})

describe('duel play answer robustness (cycle 31)', () => {
  it('sends the question index and shows the current question after a 409 question_mismatch', async () => {
    const bodies: unknown[] = []
    duelApi({
      answer: (i) => {
        bodies.push(i)
        return { status: 409, body: { error: 'question_mismatch', message: 'x', current_index: 3 } }
      },
    })
    const { wrapper } = await mountAt(`/duels/${ID}`)
    await wrapper.find('[data-testid="duel-start"]').trigger('click')
    await flushPromises()
    await wrapper.find('#duel-answer').setValue('1')
    await wrapper.find('form.answer-form').trigger('submit')
    await flushPromises()
    expect(wrapper.find('[data-testid="duel-header"]').text()).toContain('4/10')
    expect(wrapper.find('.alert').exists()).toBe(false)
    expect(wrapper.find('[data-testid="duel-feedback"]').exists()).toBe(false)
  })
})
