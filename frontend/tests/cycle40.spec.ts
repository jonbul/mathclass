/**
 * Cycle 40 — avatar & cosmetics: the SVG renderer (every part of the catalogue, sizes, defaults,
 * unknown ids), the Profile editor (radio groups, keyboard, save, randomise, locked parts), the
 * avatar in every place (header, Profile, leaderboard, friends and requests, duels, class roster),
 * the "New look unlocked!" toast and the i18n of the new texts in five languages.
 */
import { readFileSync } from 'node:fs'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
import { defineComponent, type Component } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import type { AvatarCategory, AvatarPart, AvatarSpec } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import Avatar from '@/components/Avatar.vue'
import AvatarEditor from '@/components/AvatarEditor.vue'
import AppHeader from '@/components/AppHeader.vue'
import CosmeticToast from '@/components/CosmeticToast.vue'
import LeaderboardView from '@/views/LeaderboardView.vue'
import FriendsView from '@/views/FriendsView.vue'
import DuelsView from '@/views/DuelsView.vue'
import DuelView from '@/views/DuelView.vue'
import ClassView from '@/views/ClassView.vue'
import ProfileView from '@/views/ProfileView.vue'
import {
  ART_PARTS,
  AVATAR_SIZES,
  AVATAR_SLOTS,
  avatarLayers,
  defaultAvatar,
  hasArt,
  randomAvatar,
  resolveAvatar,
  type AvatarSlot,
} from '@/utils/avatar'
import { ACCESSORIES, EYES, FRAMES, HAIR, HAIR_COLORS, MOUTHS, SKIN_TONES } from '@/utils/avatarArt'
import { announceCosmetics, dismissCosmetics, newCosmetics, slotOfPart } from '@/utils/cosmetics'
import { sharedTextKeys } from '@/utils/classroom'
import { mockMatchMedia, routeFetch, user, type Call, type Route } from './helpers'

const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')

/** The catalogue of docs/API.md → "Avatar & cosmetics" (cycle 40), in display order. */
const WORLDS = [
  'numbers', 'addition_subtraction', 'multiplication_division', 'fractions_decimals', 'percent_ratio', 'integers_powers',
  'algebra_1', 'geometry', 'algebra_2', 'trigonometry', 'calculus', 'statistics', 'coordinates', 'exp_log', 'adv_calculus',
  'logic_matrices',
  'algebra_3',
  'function_study',
]
const CATALOGUE: Record<AvatarSlot, string[]> = {
  face: ['tone_1', 'tone_2', 'tone_3', 'tone_4', 'tone_5', 'tone_6'],
  hair: ['none', 'short', 'curly', 'long', 'ponytail', 'bun', 'afro', 'spiky'],
  hair_color: ['black', 'brown', 'chestnut', 'blonde', 'ginger', 'grey', 'blue', 'pink'],
  eyes: ['round', 'happy', 'wink', 'sleepy', 'sparkle'],
  mouth: ['smile', 'grin', 'open', 'tongue', 'calm'],
  accessory: ['none', 'glasses', 'sunglasses', 'bow', 'cap', 'flower', 'headphones', 'crown', 'star_clip'],
  background: ['sky', 'mint', 'sun', 'peach', 'lilac', 'rose', 'ocean', 'night', ...WORLDS.map((w) => `planet_${w}`)],
  frame: ['none', 'gold'],
}
const LOCKS: Record<string, AvatarPart['condition']> = {
  headphones: { kind: 'badges', target: 10 },
  crown: { kind: 'worlds_completed', target: 3 },
  star_clip: { kind: 'streak', target: 7 },
  gold: { kind: 'level', target: 10 },
  ...Object.fromEntries(WORLDS.map((w) => [`planet_${w}`, { kind: 'world_completed', world_key: w }])),
}

const BASE: AvatarSpec = { face: 'tone_3', hair: 'short', hair_color: 'brown', eyes: 'round', mouth: 'smile', accessory: 'none', background: 'sky', frame: 'none' }

/** The avatar-parts answer: everything lockable is locked except `unlocked`. */
function partsBody(unlocked: string[] = ['planet_numbers'], avatar: AvatarSpec = BASE): { avatar: AvatarSpec; categories: AvatarCategory[] } {
  return {
    avatar,
    categories: AVATAR_SLOTS.map((key) => ({
      key,
      parts: CATALOGUE[key].map((id) => {
        const condition = LOCKS[id] ?? null
        const open = !condition || unlocked.includes(id)
        return {
          id,
          unlocked: open,
          condition,
          progress: open ? null : id === 'crown' ? { current: 1, target: 3 } : null,
        }
      }),
    })),
  }
}

const Dummy = defineComponent({ template: '<div class="dummy" />' })
const App = defineComponent({ template: '<RouterView />' })

let wrapper: VueWrapper | null = null
let router: Router

async function mountIt(
  comp: Component,
  routes: Route[],
  opts: { path?: string; props?: Record<string, unknown>; me?: Record<string, unknown> } = {},
): Promise<{ w: VueWrapper; calls: Call[] }> {
  const calls = routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/badges', name: 'badges', component: Dummy },
      { path: '/login', name: 'login', component: Dummy },
      { path: '/suggestions', component: Dummy },
      { path: '/change-password', component: Dummy },
      { path: '/privacy', component: Dummy },
      { path: '/profile', name: 'profile', component: ProfileView },
      { path: '/leaderboard', name: 'leaderboard', component: LeaderboardView },
      { path: '/friends', name: 'friends', component: FriendsView },
      { path: '/duels', name: 'duels', component: DuelsView },
      { path: '/duels/:id', name: 'duel', component: DuelView, props: (r) => ({ id: String(r.params.id) }) },
      { path: '/classes', name: 'classes', component: Dummy },
      { path: '/classes/:classId(\\d+)', name: 'class', component: ClassView, props: (r) => ({ classId: Number(r.params.classId) }) },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      { path: '/lesson/:skillId(\\d+)', name: 'lesson', component: Dummy },
      { path: '/:p(.*)*', component: Dummy },
    ],
  })
  router.push(opts.path ?? '/')
  await router.isReady()
  useAuthStore().setUser(user({ avatar: BASE, ...(opts.me ?? {}) }) as never)
  wrapper = mount(comp, { props: opts.props, global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { w: wrapper, calls }
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
  vi.stubGlobal('scrollTo', vi.fn())
  dismissCosmetics()
})
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

const sig = (a: AvatarSpec) => JSON.stringify(avatarLayers(a))

// ---------------------------------------------------------------- renderer
describe('avatar renderer', () => {
  it('draws every part of the server catalogue, each one differently', () => {
    for (const slot of AVATAR_SLOTS) {
      const seen = new Set<string>()
      for (const id of CATALOGUE[slot]) {
        expect(hasArt(slot, id), `${slot}.${id}`).toBe(true)
        const look = { ...BASE, [slot]: id, ...(slot === 'hair_color' ? { hair: 'curly' } : {}) }
        expect(resolveAvatar(look)[slot]).toBe(id)
        seen.add(sig(look))
      }
      expect(seen.size, slot).toBe(CATALOGUE[slot].length)
    }
  })

  it('matches the art snapshot of each part', () => {
    // the shapes of each part, so a change to the drawing is a deliberate one
    expect({
      face: SKIN_TONES,
      hair: HAIR,
      hair_color: HAIR_COLORS,
      eyes: EYES,
      mouth: MOUTHS,
      accessory: ACCESSORIES,
      frame: FRAMES,
    }).toMatchSnapshot()
    for (const id of CATALOGUE.background) expect(avatarLayers({ ...BASE, background: id }).clipped.slice(0, 3)).toMatchSnapshot(id)
  })

  it('mounts as an SVG with size presets, decorative unless labelled', () => {
    for (const [size, px] of Object.entries(AVATAR_SIZES)) {
      const w = mount(Avatar, { props: { avatar: BASE, size: size as keyof typeof AVATAR_SIZES } })
      const svg = w.find('svg')
      expect(svg.attributes('width')).toBe(String(px))
      expect(svg.attributes('viewBox')).toBe('0 0 120 120')
      expect(svg.attributes('aria-hidden')).toBe('true')
      expect(svg.attributes('role')).toBeUndefined()
      w.unmount()
    }
    const l = mount(Avatar, { props: { avatar: BASE, size: 160, label: 'Your avatar' } })
    expect(l.find('svg').attributes('role')).toBe('img')
    expect(l.find('svg').attributes('aria-label')).toBe('Your avatar')
    expect(l.find('svg').attributes('aria-hidden')).toBeUndefined()
    expect(l.find('svg').attributes('width')).toBe('160')
    expect(l.find('svg').attributes('data-avatar')).toBe('tone_3.short.brown.round.smile.none.sky.none')
    l.unmount()
  })

  it('two avatars on one page get their own clip path', () => {
    const w = mount(defineComponent({ components: { Avatar }, template: '<div><Avatar seed="a" /><Avatar seed="b" /></div>' }))
    const ids = w.findAll('clipPath').map((c) => c.attributes('id'))
    expect(new Set(ids).size).toBe(2)
    w.unmount()
  })

  it('the default is deterministic, friendly and free; unknown ids fall back to the first part', () => {
    expect(defaultAvatar(42)).toEqual(defaultAvatar(42))
    expect(defaultAvatar('ana')).toEqual(resolveAvatar(null, 'ana'))
    const many = Array.from({ length: 60 }, (_, i) => defaultAvatar(i))
    expect(new Set(many.map((a) => JSON.stringify(a))).size).toBeGreaterThan(50)
    for (const a of many) {
      expect(a.frame).toBe('none')
      expect(a.accessory).toBe('none')
      expect(a.background.startsWith('planet_')).toBe(false)
      expect(a.hair).not.toBe('none')
    }
    const r = resolveAvatar({ ...BASE, hair: 'mohawk_2030', accessory: 'jetpack' }, 'x')
    expect(r.hair).toBe(ART_PARTS.hair[0])
    expect(r.accessory).toBe('none')
    expect(r.face).toBe('tone_3')
    // a part missing from the object: the seed's default for that slot
    const partial = resolveAvatar({ face: 'tone_6' } as AvatarSpec, 'x')
    expect(partial.face).toBe('tone_6')
    expect(partial.hair).toBe(defaultAvatar('x').hair)
  })

  it('randomise only uses the options it is given', () => {
    const opts = { accessory: ['none', 'glasses'], background: ['sky'] }
    for (let i = 0; i < 30; i++) {
      const r = randomAvatar(opts, BASE)
      expect(['none', 'glasses']).toContain(r.accessory)
      expect(r.background).toBe('sky')
      expect(r.face).toBe(BASE.face) // no options: kept
    }
    expect(randomAvatar(opts, BASE, () => 0.9999).accessory).toBe('glasses')
  })
})

// ---------------------------------------------------------------- editor
describe('avatar editor', () => {
  const editorRoutes = (extra: Route[] = []): Route[] => [
    ...extra,
    { path: '/me/avatar-parts', body: partsBody() },
    { path: '/curriculum', body: { worlds: [] } },
  ]
  const row = (w: VueWrapper, slot: string) => w.find(`.av-row[data-slot="${slot}"]`)
  const preview = (w: VueWrapper) => w.find('[data-testid="avatar-preview"] svg').attributes('data-avatar')

  it('one labelled radio group per slot, the saved look checked, a roving tab stop', async () => {
    const { w } = await mountIt(AvatarEditor, editorRoutes())
    const groups = w.findAll('[role="radiogroup"]')
    expect(groups).toHaveLength(8)
    for (const g of groups) {
      const h = document.getElementById(g.attributes('aria-labelledby')!)
      expect(h?.textContent?.trim()).toBeTruthy()
      const checked = g.findAll('[role="radio"][aria-checked="true"]')
      expect(checked).toHaveLength(1)
      expect(g.findAll('[role="radio"][tabindex="0"]')).toHaveLength(1)
      expect(checked[0].attributes('tabindex')).toBe('0')
    }
    expect(row(w, 'hair').find('h3').text()).toBe('Hair: Short')
    expect(row(w, 'accessory').findAll('[role="radio"]')).toHaveLength(9)
    expect(row(w, 'background').findAll('[role="radio"]')).toHaveLength(26)
    expect(w.find('[data-testid="avatar-preview"] svg').attributes('aria-label')).toBe('Your avatar')
  })

  it('locked parts: a lock, the condition in the name, never chosen (click or keys)', async () => {
    const { w } = await mountIt(AvatarEditor, editorRoutes())
    const crown = row(w, 'accessory').find('[data-part="crown"]')
    expect(crown.attributes('aria-disabled')).toBe('true')
    expect(crown.attributes('aria-label')).toBe('Crown, locked: Finish 3 worlds')
    expect(crown.find('.av-lock').exists()).toBe(true)
    expect(row(w, 'accessory').find('[data-part="star_clip"]').attributes('aria-label')).toBe('Star clip, locked: Reach a 7-day streak')
    expect(row(w, 'accessory').find('[data-part="headphones"]').attributes('aria-label')).toBe('Headphones, locked: Earn 10 badges')
    expect(row(w, 'frame').find('[data-part="gold"]').attributes('aria-label')).toBe('Gold frame, locked: Reach level 10')
    expect(row(w, 'background').find('[data-part="planet_geometry"]').attributes('aria-label')).toBe('Planet: world 8, locked: Complete world 8')
    // the unlocked planet is a normal choice, with how it was earned in its title
    const earned = row(w, 'background').find('[data-part="planet_numbers"]')
    expect(earned.attributes('aria-disabled')).toBeUndefined()
    expect(earned.attributes('title')).toContain('Earned: Complete world 1')

    await crown.trigger('click')
    expect(crown.attributes('aria-checked')).toBe('false')
    expect(preview(w)).toContain('.none.sky.none')
    expect(row(w, 'accessory').find('[data-testid="avatar-locked-detail"]').text()).toContain('Crown is locked: Finish 3 worlds. (1 of 3 so far)')

    // arrows reach a locked part (to read it) without choosing it
    const flower = row(w, 'accessory').find('[data-part="flower"]')
    await flower.trigger('click')
    expect(preview(w)).toContain('.flower.')
    await flower.trigger('keydown', { key: 'ArrowRight' })
    await flushPromises()
    expect(document.activeElement?.getAttribute('data-part')).toBe('headphones')
    expect(preview(w)).toContain('.flower.')
    expect(row(w, 'accessory').find('[data-part="flower"]').attributes('aria-checked')).toBe('true')
  })

  it('keyboard: arrows move and choose, wrap round, Home / End', async () => {
    const { w } = await mountIt(AvatarEditor, editorRoutes())
    const eyes = () => row(w, 'eyes')
    await eyes().find('[data-part="round"]').trigger('keydown', { key: 'ArrowRight' })
    await flushPromises()
    expect(eyes().find('[data-part="happy"]').attributes('aria-checked')).toBe('true')
    expect(document.activeElement?.getAttribute('data-part')).toBe('happy')
    expect(preview(w)).toContain('.happy.')
    await eyes().find('[data-part="happy"]').trigger('keydown', { key: 'End' })
    await flushPromises()
    expect(eyes().find('[data-part="sparkle"]').attributes('aria-checked')).toBe('true')
    await eyes().find('[data-part="sparkle"]').trigger('keydown', { key: 'ArrowDown' })
    await flushPromises()
    expect(eyes().find('[data-part="round"]').attributes('aria-checked')).toBe('true')
    await eyes().find('[data-part="round"]').trigger('keydown', { key: 'ArrowLeft' })
    await flushPromises()
    expect(eyes().find('[data-part="sparkle"]').attributes('aria-checked')).toBe('true')
    await eyes().find('[data-part="sparkle"]').trigger('keydown', { key: 'Home' })
    await flushPromises()
    expect(eyes().find('[data-part="round"]').attributes('aria-checked')).toBe('true')
    // the chosen one keeps the only tab stop
    expect(eyes().findAll('[tabindex="0"]').map((b) => b.attributes('data-part'))).toEqual(['round'])
  })

  it('save sends the eight parts and updates the account', async () => {
    const savedLook = { ...BASE, hair: 'afro', eyes: 'wink' }
    const { w, calls } = await mountIt(AvatarEditor, editorRoutes([{ method: 'PATCH', path: '/me', body: { user: user({ avatar: savedLook }) } }]))
    await row(w, 'hair').find('[data-part="afro"]').trigger('click')
    await row(w, 'eyes').find('[data-part="wink"]').trigger('click')
    expect(w.text()).toContain('Not saved yet')
    await w.find('[data-testid="avatar-save"]').trigger('click')
    await flushPromises()
    const patch = calls.find((c) => c.method === 'PATCH' && c.path === '/me')
    expect(patch?.body).toEqual({ avatar: savedLook })
    expect(useAuthStore().user?.avatar).toEqual(savedLook)
    expect(w.find('[data-testid="avatar-saved"]').text()).toBe('Avatar saved!')
    expect(w.text()).not.toContain('Not saved yet')
    expect(w.emitted('saved')?.[0]).toEqual([savedLook])
  })

  it('a part locked on the server: a clear message, the catalogue reloaded', async () => {
    const { w, calls } = await mountIt(
      AvatarEditor,
      editorRoutes([{ method: 'PATCH', path: '/me', status: 400, body: { error: 'validation_error', message: 'AVATAR_PART_LOCKED' } }]),
    )
    await w.find('[data-testid="avatar-save"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="avatar-error"]').text()).toBe('That part is still locked. Pick another one.')
    expect(calls.filter((c) => c.path === '/me/avatar-parts')).toHaveLength(2)
    expect(useAuthStore().user?.avatar).toEqual(BASE)
  })

  it('randomise picks only unlocked parts and does not save by itself', { timeout: 20000 }, async () => {
    const { w, calls } = await mountIt(AvatarEditor, editorRoutes())
    // always the last option: the locked star clip, gold frame and planets must be skipped
    vi.spyOn(Math, 'random').mockReturnValue(0.9999)
    await w.find('[data-testid="avatar-randomise"]').trigger('click')
    expect(preview(w)).toBe('tone_6.spiky.pink.sparkle.calm.flower.planet_numbers.none')
    vi.spyOn(Math, 'random').mockReturnValue(0)
    await w.find('[data-testid="avatar-randomise"]').trigger('click')
    expect(preview(w)).toBe('tone_1.none.black.round.smile.none.sky.none')
    expect(calls.some((c) => c.method === 'PATCH')).toBe(false)
    expect(w.text()).toContain('Not saved yet')
    vi.restoreAllMocks()
    for (let i = 0; i < 6; i++) {
      await w.find('[data-testid="avatar-randomise"]').trigger('click')
      const [, , , , , acc, bg, frame] = preview(w)!.split('.')
      expect(['headphones', 'crown', 'star_clip']).not.toContain(acc)
      expect(bg.startsWith('planet_') ? bg : 'ok').toMatch(/^(ok|planet_numbers)$/)
      expect(frame).toBe('none')
    }
  })

  it('planet names come from the curriculum when loaded', async () => {
    const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
    const { w } = await mountIt(AvatarEditor, [
      { path: '/me/avatar-parts', body: partsBody() },
      { path: '/curriculum', body: { worlds: [{ id: 8, key: 'geometry', order: 8, title: L('Shapes'), description: L(''), unlocked: true, skills: [] }] } },
    ])
    expect(row(w, 'background').find('[data-part="planet_geometry"]').attributes('aria-label')).toBe('Planet: Shapes, locked: Complete Shapes')
  })
})

// ---------------------------------------------------------------- placements
const LOOK_B: AvatarSpec = { ...BASE, face: 'tone_5', hair: 'bun', accessory: 'crown', frame: 'gold' }
const dataAvatar = (a: AvatarSpec) => AVATAR_SLOTS.map((s) => a[s]).join('.')

describe('the avatar everywhere', () => {
  it('header: a small avatar + level, a link to the Profile', async () => {
    const { w } = await mountIt(AppHeader, [], { me: { avatar: LOOK_B, level: 7 } })
    const link = w.find('[data-testid="header-avatar"]')
    expect(link.attributes('href')).toBe('/profile')
    expect(link.attributes('aria-label')).toBe('My profile: ana, Lv 7')
    expect(link.find('svg').attributes('width')).toBe('32')
    expect(link.find('svg').attributes('data-avatar')).toBe(dataAvatar(LOOK_B))
  })

  it('profile: the avatar in the hero; Change avatar opens the editor (and ?avatar=1)', async () => {
    const routes: Route[] = [
      { path: '/stats', body: { xp: 0, level: 1, streak_days: 0, stars_total: 0, skills_completed: 0, sessions_played: 0, accuracy: 0 } },
      { path: '/badges', body: { badges: [] } },
      { path: '/me/avatar-parts', body: partsBody() },
      { path: '/curriculum', body: { worlds: [] } },
      { path: '/me/classes', body: { classes: [] } },
      { path: '/me/weekly-history', body: { weeks: [] } },
    ]
    const { w } = await mountIt(App, routes, { path: '/profile', me: { avatar: LOOK_B } })
    expect(w.find('[data-testid="profile-avatar"]').attributes('data-avatar')).toBe(dataAvatar(LOOK_B))
    const btn = w.find('[data-testid="avatar-edit"]')
    expect(btn.attributes('aria-expanded')).toBe('false')
    expect(w.find('[data-testid="avatar-editor"]').exists()).toBe(false)
    await btn.trigger('click')
    await flushPromises()
    expect(btn.attributes('aria-expanded')).toBe('true')
    expect(w.find('#avatar-editor [data-testid="avatar-editor"]').exists()).toBe(true)
    wrapper!.unmount()
    const again = await mountIt(App, routes, { path: '/profile?avatar=1' })
    expect(again.w.find('[data-testid="avatar-editor"]').exists()).toBe(true)
  })

  it('leaderboard rows (and my pinned row)', async () => {
    const board = {
      period: 'week',
      entries: [
        { rank: 1, username: 'zoe', level: 5, xp: 300, avatar: LOOK_B },
        { rank: 2, username: 'dan', level: 2, xp: 100 },
      ],
      me: { rank: 40, xp: 5 },
      week_end: '2099-01-01T00:00:00Z',
    }
    const { w } = await mountIt(App, [{ path: /^\/leaderboard/, body: board }], { path: '/leaderboard' })
    const rows = w.findAll('tbody tr')
    expect(rows[0].find('.row-avatar').attributes('data-avatar')).toBe(dataAvatar(LOOK_B))
    // an older payload without the field: the name's default, still drawn
    expect(rows[1].find('.row-avatar').attributes('data-avatar')).toBe(dataAvatar(defaultAvatar('dan')))
    const pinned = w.find('tbody.pinned tr.me .row-avatar')
    expect(pinned.attributes('data-avatar')).toBe(dataAvatar(BASE))
  })

  it('friends, incoming and outgoing requests', async () => {
    const friend = { username: 'zoe', level: 3, xp: 450, weekly_xp: 80, streak_days: 2, stars_total: 17, badges_count: 5, last_active_date: null, since: '2026-11-01T10:00:00Z', avatar: LOOK_B }
    const { w } = await mountIt(App, [
      { path: '/friends', body: { friends: [friend] } },
      { path: '/friends/requests', body: { incoming: [{ id: 1, username: 'bob', level: 2, created_at: '2026-12-01T00:00:00Z', avatar: { ...BASE, hair: 'afro' } }], outgoing: [{ id: 2, username: 'cid', created_at: '2026-12-01T00:00:00Z', avatar: { ...BASE, eyes: 'wink' } }] } },
      { path: '/duels', body: { duels: [], stats: { wins: 0, losses: 0, draws: 0, played: 0, head_to_head: [] }, waiting: 0 } },
    ], { path: '/friends' })
    expect(w.find('[data-testid="friends"] .avatar').attributes('data-avatar')).toBe(dataAvatar(LOOK_B))
    expect(w.find('[data-testid="incoming"] .avatar').attributes('data-avatar')).toContain('.afro.')
    expect(w.find('[data-testid="outgoing"] .avatar').attributes('data-avatar')).toContain('.wink.')
    expect(w.text()).not.toMatch(/^[A-Z]$/m)
  })

  const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
  const side = (over: Record<string, unknown> = {}) => ({ state: 'not_started', correct_count: null, duration_ms: null, deadline: null, ...over })
  const duel = (over: Record<string, unknown> = {}) => ({
    id: 'd1', status: 'active', role: 'challenger', friend: { username: 'bob', level: 3, avatar: LOOK_B },
    skill: { id: 8, key: 'add', world_key: 'addition_subtraction', title: L('Add within 100') }, total: 10,
    created_at: '2026-12-06T10:00:00Z', accepted_at: '2026-12-06T10:05:00Z', expires_at: '2099-01-01T00:00:00Z', ended_at: null,
    action: 'play', me: side(), friend_side: side(), outcome: null, forfeit: false, end_reason: null,
    reactions: { me: null, friend: null }, rematch_of: null, ...over,
  })

  it('duels list and a duel: both players', async () => {
    const list = { duels: [duel()], stats: { wins: 0, losses: 0, draws: 0, played: 0, head_to_head: [] }, waiting: 1 }
    const { w } = await mountIt(App, [{ path: '/duels', body: list }, { path: '/curriculum', body: { worlds: [] } }], { path: '/duels' })
    expect(w.find('[data-duel="d1"] .avatar').attributes('data-avatar')).toBe(dataAvatar(LOOK_B))
    wrapper!.unmount()

    const one = await mountIt(App, [{ path: '/duels/d1', body: { duel: duel() } }, { path: '/curriculum', body: { worlds: [] } }], { path: '/duels/d1' })
    const duo = one.w.findAll('[data-testid="duel-duo"] svg')
    expect(duo.map((s) => s.attributes('data-avatar'))).toEqual([dataAvatar(BASE), dataAvatar(LOOK_B)])
    wrapper!.unmount()

    const done = duel({ status: 'finished', action: 'none', outcome: 'win', end_reason: 'played', ended_at: '2026-12-06T11:00:00Z', me: side({ state: 'finished', correct_count: 8, duration_ms: 60000 }), friend_side: side({ state: 'finished', correct_count: 6, duration_ms: 70000 }) })
    const res = await mountIt(App, [{ path: '/duels/d1', body: { duel: done } }, { path: /^\/duels\/d1\/review/, body: { questions: [] } }, { path: '/curriculum', body: { worlds: [] } }], { path: '/duels/d1' })
    expect(res.w.find('[data-side="me"] .side-avatar').attributes('data-avatar')).toBe(dataAvatar(BASE))
    expect(res.w.find('[data-side="friend"] .side-avatar').attributes('data-avatar')).toBe(dataAvatar(LOOK_B))
  })

  it('the teacher’s class roster', async () => {
    const pupil = { username: 'ana', joined_at: '2026-12-01T10:00:00Z', level: 2, stars_total: 4, last_active_date: null, current_world: null, sessions_this_week: 0, weak_skills: [], avatar: LOOK_B }
    const klass = { id: 12, name: '5B', join_code: 'K7QX2MPA', created_at: '2026-12-01T10:00:00Z', archived_at: null, purge_at: null, pupils: 1, open_assignments: 0 }
    const { w } = await mountIt(App, [
      { path: '/teacher/classes/12', body: { class: klass, pupils: [pupil] } },
      { path: '/teacher/classes/12/assignments', body: { assignments: [] } },
      { path: '/curriculum', body: { worlds: [] } },
    ], { path: '/classes/12', me: { is_teacher: true } })
    expect(w.find('[data-username="ana"] .avatar').attributes('data-avatar')).toBe(dataAvatar(LOOK_B))
  })

  it('the join confirm names the avatar with the username (one line)', () => {
    expect(sharedTextKeys(['username', 'avatar', 'level'])).toEqual(['classes.seeUsername', 'classes.seeLevel'])
    expect(en.classes.seeUsername).toBe('your username and avatar')
  })
})

// ---------------------------------------------------------------- toast
describe('"New look unlocked!" toast', () => {
  it('only for a non-empty list of ids', () => {
    announceCosmetics(undefined)
    announceCosmetics([])
    announceCosmetics('crown')
    expect(newCosmetics.value).toEqual([])
    announceCosmetics(['crown', '', 3])
    announceCosmetics(['crown', 'gold'])
    expect(newCosmetics.value).toEqual(['crown', 'gold'])
    expect(slotOfPart('planet_geometry')).toBe('background')
    expect(slotOfPart('gold')).toBe('frame')
    expect(slotOfPart('star_clip')).toBe('accessory')
    expect(slotOfPart('tone_1')).toBeNull()
  })

  it('shows the new parts on the avatar; Try it on opens the editor; Close hides it', async () => {
    const { w } = await mountIt(CosmeticToast, [], { path: '/learn' })
    expect(w.find('[data-testid="cosmetic-toast"]').exists()).toBe(false)
    announceCosmetics(['crown', 'planet_numbers'])
    await flushPromises()
    const toast = w.find('[data-testid="cosmetic-toast"]')
    expect(toast.attributes('role')).toBe('status')
    expect(toast.text()).toContain('New look unlocked!')
    expect(toast.text()).toContain('You earned: Crown, Planet: world 1')
    expect(toast.find('svg').attributes('data-avatar')).toContain('.crown.sky.')
    await w.find('[data-testid="cosmetic-try"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.fullPath).toBe('/profile?avatar=1')
    expect(w.find('[data-testid="cosmetic-toast"]').exists()).toBe(false)
    announceCosmetics(['gold'])
    await flushPromises()
    expect(w.find('[data-testid="cosmetic-toast"]').text()).toContain('Gold frame')
    await w.find('[data-testid="cosmetic-close"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="cosmetic-toast"]').exists()).toBe(false)
  })

  it('goes away on logout', async () => {
    const { w } = await mountIt(CosmeticToast, [], { path: '/learn' })
    announceCosmetics(['crown'])
    await flushPromises()
    expect(w.find('[data-testid="cosmetic-toast"]').exists()).toBe(true)
    useAuthStore().setUser(null)
    await flushPromises()
    expect(newCosmetics.value).toEqual([])
  })

  it('a practice finish hands its new_cosmetics to the toast; the toast is in the app shell', () => {
    expect(read('../src/views/PracticeView.vue')).toContain('announceCosmetics(r.new_cosmetics)')
    expect(read('../src/App.vue')).toContain('<CosmeticToast />')
  })
})

// ---------------------------------------------------------------- i18n
describe('avatar i18n', () => {
  const ALL = { en, es, eu, ca, gl }
  it('every part of the catalogue and every slot has a name in five languages', () => {
    for (const [lang, m] of Object.entries(ALL)) {
      for (const slot of AVATAR_SLOTS) {
        expect(m.avatar.categories[slot], `${lang} ${slot}`).toBeTruthy()
        for (const id of CATALOGUE[slot]) {
          if (id.startsWith('planet_')) continue
          expect((m.avatar.parts as Record<string, Record<string, string>>)[slot][id], `${lang} ${slot}.${id}`).toBeTruthy()
        }
      }
      for (const k of ['worlds_completed', 'streak', 'badges', 'level', 'world_completed', 'unknown'] as const) expect(m.avatar.conditions[k]).toBeTruthy()
      expect(m.avatar.toastTitle).toBeTruthy()
    }
  })
  it('condition texts read well in each language', () => {
    const cond = (lang: 'en' | 'es' | 'eu' | 'ca' | 'gl') => {
      applyLocale(lang)
      const t = i18n.global.t
      return [t('avatar.conditions.worlds_completed', { n: 3 }, 3), t('avatar.conditions.streak', { n: 7 }), t('avatar.conditions.badges', { n: 10 }, 10), t('avatar.conditions.level', { n: 10 })]
    }
    expect(cond('en')).toEqual(['Finish 3 worlds', 'Reach a 7-day streak', 'Earn 10 badges', 'Reach level 10'])
    expect(cond('es')).toEqual(['Termina 3 mundos', 'Consigue una racha de 7 días', 'Gana 10 insignias', 'Llega al nivel 10'])
    expect(cond('eu')).toEqual(['Amaitu 3 mundu', 'Lortu 7 eguneko bolada', 'Irabazi 10 domina', 'Iritsi 10. mailara'])
    expect(cond('ca')).toEqual(['Acaba 3 mons', 'Aconsegueix una ratxa de 7 dies', 'Guanya 10 insígnies', 'Arriba al nivell 10'])
    expect(cond('gl')).toEqual(['Remata 3 mundos', 'Consegue unha racha de 7 días', 'Gaña 10 insignias', 'Chega ao nivel 10'])
    applyLocale('en')
  })
  it('Catalan uses the typographic apostrophe', () => {
    const leaves = (o: object): string[] => Object.values(o).flatMap((v) => (v && typeof v === 'object' ? leaves(v) : [String(v)]))
    for (const s of leaves(ca.avatar)) expect(s, s).not.toContain("'")
    expect(ca.avatar.edit).toBe('Canvia l’avatar')
  })
  it('the editor shows its texts in the chosen language', async () => {
    applyLocale('eu')
    const { w } = await mountIt(AvatarEditor, [{ path: '/me/avatar-parts', body: partsBody() }, { path: '/curriculum', body: { worlds: [] } }])
    expect(w.find('.av-row[data-slot="hair"] h3').text()).toBe('Ilea: Motza')
    expect(w.find('[data-testid="avatar-randomise"]').text()).toContain('Ausaz')
    expect(w.find('[data-part="crown"]').attributes('aria-label')).toBe('Koroa, blokeatuta: Amaitu 3 mundu')
    applyLocale('en')
  })
})
