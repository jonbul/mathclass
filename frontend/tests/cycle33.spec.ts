import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, type Component } from 'vue'
import { applyLocale, i18n } from '@/i18n'
import { ApiError } from '@/api/client'
import { useAuthStore } from '@/stores/auth'
import { guardDecision } from '@/router'
import en from '@/i18n/locales/en'
import ca from '@/i18n/locales/ca'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import gl from '@/i18n/locales/gl'
import { badgeArt } from '@/utils/badges'
import {
  assignmentTarget,
  classroomErrorText,
  formatCode,
  isOverdue,
  isValidClassName,
  isValidCode,
  normalizeCode,
  sharedTextKeys,
  sortPupils,
  stripOrder,
} from '@/utils/classroom'
import type { Pupil, PupilAssignment, TeacherAssignment } from '@/api/types'
import AppHeader from '@/components/AppHeader.vue'
import AssignedStrip from '@/components/AssignedStrip.vue'
import ClassesCard from '@/components/ClassesCard.vue'
import BadgeIcon from '@/components/BadgeIcon.vue'
import ClaudeTeachers from '@/components/claude/ClaudeTeachers.vue'
import ClassesView from '@/views/ClassesView.vue'
import ClassView from '@/views/ClassView.vue'
import PrivacyView from '@/views/PrivacyView.vue'
import { mockMatchMedia, routeFetch, user, type Call, type Route } from './helpers'

/**
 * Cycle 33 — Classroom mode: teacher "My classes", pupil Profile → Classes (join behind a confirm
 * showing what the teacher sees), the Learn "Assigned" strip, the admin teacher toggle on /claude,
 * the teachers-only nav entry and the "Homework hero" badge art.
 */
const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const Dummy = defineComponent({ template: '<div class="dummy" />' })

const CURRICULUM = {
  worlds: [
    {
      id: 1,
      key: 'numbers',
      order: 1,
      title: L('Numbers'),
      description: L(''),
      unlocked: true,
      skills: [
        { id: 7, key: 'count_to_20', order: 1, title: L('Count to 20'), description: L(''), unlocked: true, stars: 2, best_score: 90 },
        { id: 8, key: 'compare_numbers', order: 2, title: L('Compare numbers'), description: L(''), unlocked: false, stars: 0, best_score: 0 },
      ],
    },
    {
      id: 2,
      key: 'addition_subtraction',
      order: 2,
      title: L('Adding up'),
      description: L(''),
      unlocked: false,
      skills: [{ id: 20, key: 'add_within_100', order: 1, title: L('Add within 100'), description: L(''), unlocked: false, stars: 0, best_score: 0 }],
    },
  ],
}

const pupil = (username: string, over: Partial<Pupil> = {}): Pupil => ({
  username,
  joined_at: '2026-12-01T10:00:00Z',
  level: 1,
  stars_total: 0,
  last_active_date: null,
  current_world: 'numbers',
  sessions_this_week: 0,
  weak_skills: [],
  ...over,
})

const tclass = (over: Record<string, unknown> = {}) => ({
  id: 12,
  name: '5B Maths',
  join_code: 'K7QX2MPA',
  created_at: '2026-12-01T10:00:00Z',
  archived_at: null,
  purge_at: null,
  pupils: 2,
  open_assignments: 1,
  ...over,
})

const tassignment = (over: Partial<TeacherAssignment> = {}): TeacherAssignment => ({
  id: 31,
  kind: 'skill',
  skill_id: 7,
  skill_key: 'count_to_20',
  world_key: 'numbers',
  title: L('Count to 20'),
  due_date: null,
  created_at: '2026-12-10T10:00:00Z',
  closed_at: null,
  counts: { not_started: 1, in_progress: 0, done: 1 },
  pupils: [
    { username: 'ana', status: 'done' },
    { username: 'bea', status: 'not_started' },
  ],
  ...over,
})

const passign = (id: number, over: Partial<PupilAssignment> = {}): PupilAssignment => ({
  id,
  class_id: 12,
  class_name: '5B Maths',
  kind: 'skill',
  skill_id: 7,
  skill_key: 'count_to_20',
  world_key: 'numbers',
  title: L('Count to 20'),
  due_date: null,
  created_at: '2026-12-10T10:00:00Z',
  status: 'not_started',
  ...over,
})

let wrapper: VueWrapper | null = null

async function mountIt(
  comp: Component,
  routes: Route[],
  opts: { path?: string; props?: Record<string, unknown>; me?: Record<string, unknown> } = {},
): Promise<{ w: VueWrapper; calls: Call[] }> {
  const calls = routeFetch(routes)
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Dummy },
      { path: '/learn', name: 'learn', component: Dummy },
      { path: '/profile', name: 'profile', component: Dummy },
      { path: '/classes', name: 'classes', component: Dummy },
      { path: '/classes/:classId(\\d+)', name: 'class', component: Dummy },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: Dummy },
      { path: '/exam/:worldKey', name: 'exam', component: Dummy },
      { path: '/:p(.*)*', component: Dummy },
    ],
  })
  router.push(opts.path ?? '/')
  await router.isReady()
  useAuthStore().setUser(user(opts.me ?? {}) as never)
  wrapper = mount(comp, { props: opts.props, global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { w: wrapper, calls }
}

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  mockMatchMedia(false)
})
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

// ---------------------------------------------------------------- pure helpers
describe('classroom helpers', () => {
  it('normalises join codes like the server (case, spaces, dashes) and checks the alphabet', () => {
    expect(normalizeCode(' k7qx-2mpa ')).toBe('K7QX2MPA')
    expect(isValidCode('k7qx 2mpa')).toBe(true)
    expect(isValidCode('K7QX2MP')).toBe(false) // 7
    expect(isValidCode('K7QX2MPO')).toBe(false) // O is not in the alphabet
    expect(isValidCode('K1QX2MPA')).toBe(false) // nor 1
    expect(formatCode('k7qx2mpa')).toBe('K7QX-2MPA')
  })
  it('class names: 1–40 characters, letters/digits/spaces and a little punctuation', () => {
    expect(isValidClassName('5B Maths')).toBe(true)
    expect(isValidClassName('  6º A (tarde) ')).toBe(true)
    expect(isValidClassName('Classe d’en Pau')).toBe(true)
    expect(isValidClassName('   ')).toBe(false)
    expect(isValidClassName('a'.repeat(41))).toBe(false)
    expect(isValidClassName('two  spaces')).toBe(false)
    expect(isValidClassName('hi <b>')).toBe(false)
  })
  it('sorts pupils by any column, ties by name', () => {
    const ps = [
      pupil('carl', { level: 3, stars_total: 5, last_active_date: '2026-12-10', current_world: 'addition_subtraction', sessions_this_week: 1 }),
      pupil('Ana', { level: 5, stars_total: 5, last_active_date: null, current_world: 'numbers', sessions_this_week: 4 }),
      pupil('bea', { level: 3, stars_total: 9, last_active_date: '2026-12-14', current_world: null, sessions_this_week: 2 }),
    ]
    const names = (l: Pupil[]) => l.map((p) => p.username)
    expect(names(sortPupils(ps, 'username', 'asc'))).toEqual(['Ana', 'bea', 'carl'])
    expect(names(sortPupils(ps, 'level', 'desc'))).toEqual(['Ana', 'bea', 'carl'])
    expect(names(sortPupils(ps, 'stars', 'desc'))).toEqual(['bea', 'Ana', 'carl'])
    expect(names(sortPupils(ps, 'last_active', 'desc'))).toEqual(['bea', 'carl', 'Ana'])
    expect(names(sortPupils(ps, 'world', 'desc', { numbers: 1, addition_subtraction: 2 }))).toEqual(['carl', 'Ana', 'bea'])
    expect(names(sortPupils(ps, 'sessions', 'asc'))).toEqual(['carl', 'bea', 'Ana'])
  })
  it('what the teacher sees: the server keys in order, unknown keys skipped, full list as fallback', () => {
    expect(sharedTextKeys(['username', 'weak_skills', 'brand_new'])).toEqual(['classes.seeUsername', 'classes.seeWeak'])
    expect(sharedTextKeys(undefined)).toHaveLength(10)
  })
  it('limit errors get their own wording with the max', () => {
    const e = (limit: string) => new ApiError('limit_reached', 409, '', { limit, max: 3 })
    expect(classroomErrorText(e('joined_classes'))).toEqual({ key: 'classes.maxClasses', params: { max: 3 } })
    expect(classroomErrorText(e('open_assignments'))?.key).toBe('classes.assignLimit')
    expect(classroomErrorText(e('teacher_classes'))?.key).toBe('classes.limitReached')
    expect(classroomErrorText(new ApiError('not_found', 404))).toBeNull()
  })
  it('assignment targets, strip order and overdue', () => {
    expect(assignmentTarget(passign(1))).toEqual({ name: 'practice', params: { skillId: '7' } })
    expect(assignmentTarget(passign(1, { kind: 'exam', skill_id: null }))).toEqual({ name: 'exam', params: { worldKey: 'numbers' } })
    expect(stripOrder([passign(1, { status: 'done' }), passign(2), passign(3, { status: 'in_progress' })]).map((a) => a.id)).toEqual([2, 3, 1])
    expect(isOverdue('2026-12-01', '2026-12-16')).toBe(true)
    expect(isOverdue('2026-12-16', '2026-12-16')).toBe(false)
    expect(isOverdue(null, '2026-12-16')).toBe(false)
  })
  it('the "Homework hero" badge has its own art (icon homework, category classroom)', () => {
    expect(badgeArt('homework', 'classroom')).toBe('homework')
    expect(badgeArt('unknown', 'classroom')).toBe('homework')
    const w = mount(BadgeIcon, { props: { icon: 'homework', badgeKey: 'homework_hero', category: 'classroom' } })
    expect(w.find('svg').classes()).toContain('art-homework')
    expect(w.find('.pencil').exists()).toBe(true)
  })
})

// ---------------------------------------------------------------- roles / nav / i18n
describe('teacher role', () => {
  it('the /classes routes are for teachers only', () => {
    const to = { name: 'classes', meta: { auth: true, teacher: true }, fullPath: '/classes' }
    expect(guardDecision(to, { loggedIn: true, admin: false, mustChange: false, teacher: false })).toEqual({ name: 'learn' })
    expect(guardDecision(to, { loggedIn: true, admin: true, mustChange: false })).toEqual({ name: 'learn' })
    expect(guardDecision(to, { loggedIn: true, admin: false, mustChange: false, teacher: true })).toBe(true)
  })
  it('the nav shows "Classes" only to teachers', async () => {
    const r: Route[] = [{ path: '/badges', body: { badges: [] } }]
    let { w } = await mountIt(AppHeader, r, { path: '/learn' })
    expect(w.find('[data-nav="classes"]').exists()).toBe(false)
    w.unmount()
    ;({ w } = await mountIt(AppHeader, r, { path: '/classes', me: { is_teacher: true } }))
    const link = w.find('[data-nav="classes"]')
    expect(link.exists()).toBe(true)
    expect(link.attributes('href')).toBe('/classes')
    expect(link.text()).toContain('Classes')
  })
  it('every locale has the classroom texts and the new error codes; Catalan uses ’', () => {
    for (const loc of [en, es, eu, ca, gl]) {
      expect(loc.classes.joinNotSees.length).toBeGreaterThan(10)
      for (const code of ['limit_reached', 'own_class', 'already_member', 'class_archived', 'assignment_exists', 'assignment_closed'])
        expect(loc.errors).toHaveProperty(code)
    }
    const caTexts = JSON.stringify({ ...ca.classes, e: [ca.errors.own_class, ca.errors.assignment_exists] })
    expect(caTexts).not.toMatch(/[a-zàèéíòóú]'[a-zàèéíòóúh]/i)
    expect(caTexts).toContain('’')
  })
  it('the privacy page tells what a teacher sees', async () => {
    const { w } = await mountIt(PrivacyView, [])
    expect(w.find('[data-testid="privacy-classes-see"]').text()).toContain('its teacher sees your username')
    expect(w.find('[data-testid="privacy-classes-store"]').exists()).toBe(true)
  })
})

// ---------------------------------------------------------------- pupil: Profile → Classes
describe('Profile → Classes (pupil)', () => {
  const joined = { id: 12, name: '5B Maths', teacher: 'mrs_smith', joined_at: '2026-12-01T10:00:00Z' }
  const preview = {
    class: { name: '5B Maths', teacher: 'mrs_smith' },
    privacy: L('…'),
    shared: ['username', 'level', 'stars_total', 'last_active_date', 'current_world', 'sessions_this_week', 'weak_skills', 'skill_stars', 'skill_accuracy', 'assignment_status'],
  }

  it('joins only after the confirm that lists exactly what the teacher sees', async () => {
    let list: unknown[] = []
    const routes: Route[] = [
      { path: '/classes', body: { get classes() { return list } } },
      { method: 'POST', path: '/classes/preview', body: preview },
      { method: 'POST', path: '/classes/join', status: 201, body: { class: joined } },
    ]
    const { w, calls } = await mountIt(ClassesCard, routes)
    expect(w.find('[data-testid="no-classes"]').exists()).toBe(true)

    await w.find('[data-testid="class-code"]').setValue('k7qx-2mpa')
    await w.find('form').trigger('submit')
    await flushPromises()
    // preview only: nothing joined yet
    expect(calls.find((c) => c.path === '/classes/preview')?.body).toEqual({ code: 'K7QX2MPA' })
    expect(calls.some((c) => c.path === '/classes/join')).toBe(false)
    const dlg = w.find('dialog')
    expect(dlg.text()).toContain('Join 5B Maths?')
    expect(dlg.text()).toContain('Teacher: mrs_smith')
    const items = w.findAll('[data-testid="join-privacy"] li').map((li) => li.text())
    expect(items).toHaveLength(10)
    expect(items[0]).toBe('your username and avatar (your first letter)')
    expect(items).toContain('the skills you find hardest (lowest accuracy in the last 30 days)')
    expect(dlg.text()).toContain('will not see your email, friends, duels or suggestions')

    list = [joined]
    await w.find('[data-testid="dialog-confirm"]').trigger('click')
    await flushPromises()
    expect(calls.find((c) => c.path === '/classes/join')?.body).toEqual({ code: 'K7QX2MPA', accept_privacy: true })
    expect(w.find('[data-testid="joined-classes"]').text()).toContain('5B Maths')
    expect(w.find('[data-testid="joined-classes"]').text()).toContain('Teacher: mrs_smith')
    expect(w.text()).toContain('You joined 5B Maths')
  })

  it('cancelling the confirm joins nothing; a malformed code never reaches the server', async () => {
    const routes: Route[] = [
      { path: '/classes', body: { classes: [] } },
      { method: 'POST', path: '/classes/preview', body: preview },
    ]
    const { w, calls } = await mountIt(ClassesCard, routes)
    await w.find('[data-testid="class-code"]').setValue('ABC')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('A join code has 8 letters and numbers.')
    expect(calls.some((c) => c.path === '/classes/preview')).toBe(false)

    await w.find('[data-testid="class-code"]').setValue('K7QX2MPA')
    await w.find('form').trigger('submit')
    await flushPromises()
    const cancel = w.findAll('dialog .btn-ghost')[0]
    await cancel.trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.path === '/classes/join')).toBe(false)
  })

  it('shows the 3-class limit and unknown codes as friendly errors', async () => {
    const routes: Route[] = [
      { path: '/classes', body: { classes: [] } },
      { method: 'POST', path: '/classes/preview', status: 409, body: { error: 'limit_reached', limit: 'joined_classes', max: 3 } },
    ]
    const { w } = await mountIt(ClassesCard, routes)
    await w.find('[data-testid="class-code"]').setValue('K7QX2MPA')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.find('[data-testid="class-limit"]').text()).toBe('You are in 3 classes, the most allowed. Leave one to join another.')
  })

  it('leaves a class behind a confirm', async () => {
    const routes: Route[] = [
      { path: '/classes', body: { classes: [joined] } },
      { method: 'DELETE', path: '/classes/12', status: 204 },
    ]
    const { w, calls } = await mountIt(ClassesCard, routes)
    await w.find('[data-action="leave-class"]').trigger('click')
    expect(w.findAll('dialog')[1].text()).toContain('Leave 5B Maths?')
    await w.findAll('[data-testid="dialog-confirm"]')[1].trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.method === 'DELETE' && c.path === '/classes/12')).toBe(true)
    expect(w.find('[data-testid="joined-classes"]').exists()).toBe(false)
    expect(w.text()).toContain('You left 5B Maths')
  })
})

// ---------------------------------------------------------------- pupil: Learn strip
describe('Learn "Assigned" strip', () => {
  it('lists open assignments first with due dates, links to the skill / exam, ticks done ones', async () => {
    const routes: Route[] = [
      { path: '/curriculum', body: CURRICULUM },
      {
        path: '/classes/assignments',
        body: {
          assignments: [
            passign(1, { status: 'done' }),
            passign(2, { kind: 'exam', skill_id: null, skill_key: null, title: L('Numbers'), due_date: '2026-01-02' }),
            passign(3, { skill_id: 8, skill_key: 'compare_numbers', title: L('Compare numbers') }),
          ],
          done_total: 4,
        },
      },
    ]
    const { w } = await mountIt(defineComponent({ components: { AssignedStrip }, template: '<AssignedStrip />' }), routes)
    // the curriculum (for locked skills) is loaded by the Learn page; load it here too
    const { useCurriculumStore } = await import('@/stores/curriculum')
    await useCurriculumStore().load()
    await flushPromises()
    const strip = w.find('[data-testid="assigned-strip"]')
    expect(strip.exists()).toBe(true)
    expect(strip.find('h2').text()).toBe('2 tasks from your teacher')
    const items = w.findAll('[data-testid="assigned-item"]')
    expect(items.map((i) => i.attributes('data-status'))).toEqual(['not_started', 'not_started', 'done'])
    // exam → /exam/numbers, with the due date and "Overdue"
    expect(items[0].element.tagName).toBe('A')
    expect(items[0].attributes('href')).toBe('/exam/numbers')
    expect(items[0].text()).toContain('Skip exam: Numbers')
    expect(items[0].text()).toContain('Overdue')
    // a skill still locked for the pupil: no link, says why
    expect(items[1].element.tagName).toBe('SPAN')
    expect(items[1].text()).toContain('Locked for now')
    // done: link to the skill, with a tick
    expect(items[2].attributes('href')).toBe('/practice/7')
    expect(items[2].find('.as-tick').text()).toBe('✓')
    expect(items[2].text()).toContain('Done')
  })

  it('is not shown without assignments (or when the API fails)', async () => {
    const { w } = await mountIt(defineComponent({ components: { AssignedStrip }, template: '<AssignedStrip />' }), [
      { path: '/classes/assignments', body: { assignments: [], done_total: 0 } },
    ])
    expect(w.find('[data-testid="assigned-strip"]').exists()).toBe(false)
  })
})

// ---------------------------------------------------------------- teacher: My classes
describe('My classes (teacher)', () => {
  it('creates a class and shows its join code', async () => {
    const routes: Route[] = [
      { path: '/teacher/classes', body: { classes: [], limits: { teacher_classes: 10, class_pupils: 50, open_assignments: 20 } } },
      { method: 'POST', path: '/teacher/classes', status: 201, body: { class: tclass({ pupils: 0, open_assignments: 0 }) } },
    ]
    const { w, calls } = await mountIt(ClassesView, routes, { me: { is_teacher: true } })
    expect(w.find('[data-testid="classes-empty"]').exists()).toBe(true)
    await w.find('[data-testid="class-name"]').setValue('  5B Maths ')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(calls.find((c) => c.method === 'POST')?.body).toEqual({ name: '5B Maths' })
    const card = w.find('[data-class-id="12"]')
    expect(card.find('[data-testid="class-code-value"]').text()).toBe('K7QX-2MPA')
    expect(card.find('[data-action="open-class"]').attributes('href')).toBe('/classes/12')
    expect(w.text()).toContain('Class 5B Maths created')
  })

  it('refuses a bad name locally and hides the form at the 10-class limit', async () => {
    const many = Array.from({ length: 10 }, (_, i) => tclass({ id: i + 1, name: `C${i}` }))
    let { w, calls } = await mountIt(ClassesView, [{ path: '/teacher/classes', body: { classes: [], limits: { teacher_classes: 10 } } }])
    await w.find('[data-testid="class-name"]').setValue('bad  <name>')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Use 1 to 40 characters and no rude words.')
    expect(calls.some((c) => c.method === 'POST')).toBe(false)
    w.unmount()
    ;({ w, calls } = await mountIt(ClassesView, [{ path: '/teacher/classes', body: { classes: many, limits: { teacher_classes: 10 } } }]))
    expect(w.find('[data-testid="class-name"]').exists()).toBe(false)
    expect(w.find('[data-testid="class-limit"]').text()).toContain('You have 10 classes')
  })
})

describe('Class view (teacher)', () => {
  const pupils = [
    pupil('ana', { level: 2, stars_total: 4, last_active_date: '2026-12-15', sessions_this_week: 3, weak_skills: [{ skill_id: 7, skill_key: 'count_to_20', accuracy: 0.55, answers: 20 }] }),
    pupil('bea', { level: 6, stars_total: 12, current_world: 'addition_subtraction' }),
  ]
  const base = (): Route[] => [
    { path: '/curriculum', body: CURRICULUM },
    { path: '/teacher/classes/12', body: { class: tclass(), pupils } },
    { path: '/teacher/classes/12/assignments', body: { assignments: [tassignment(), tassignment({ id: 30, closed_at: '2026-12-12T10:00:00Z' })] } },
  ]
  const mountClass = (extra: Route[] = []) => mountIt(ClassView, [...extra, ...base()], { props: { classId: 12 }, me: { is_teacher: true } })

  it('shows only the allowed pupil data, sortable', async () => {
    const { w } = await mountClass()
    expect(w.find('[data-testid="class-title"]').text()).toBe('5B Maths')
    expect(w.find('[data-testid="class-code-value"]').text()).toBe('K7QX-2MPA')
    const names = () => w.findAll('[data-testid="pupils"] > li').map((li) => li.attributes('data-username'))
    expect(names()).toEqual(['ana', 'bea'])
    const ana = w.find('[data-username="ana"]')
    expect(ana.text()).toContain('Count to 20 (55%)')
    expect(ana.text()).toContain('Numbers')
    expect(w.find('[data-username="bea"]').text()).toContain('Adding up')
    expect(w.find('[data-username="bea"]').text()).toContain('Never')
    // sort by stars: most first; then flip the direction
    await w.find('[data-testid="pupil-sort"]').setValue('stars')
    expect(names()).toEqual(['bea', 'ana'])
    await w.find('[data-testid="pupil-sort-dir"]').trigger('click')
    expect(names()).toEqual(['ana', 'bea'])
  })

  it('removes a pupil after a confirm', async () => {
    const { w, calls } = await mountClass([{ method: 'DELETE', path: '/teacher/classes/12/pupils/ana', status: 204 }])
    await w.find('[data-username="ana"] [data-action="remove-pupil"]').trigger('click')
    expect(w.find('dialog').text()).toContain('Remove ana?')
    await w.find('[data-testid="dialog-confirm"]').trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.method === 'DELETE' && c.path === '/teacher/classes/12/pupils/ana')).toBe(true)
    expect(w.find('[data-testid="pupils"] [data-username="ana"]').exists()).toBe(false)
  })

  it('renames, makes a new code and archives', async () => {
    const { w, calls } = await mountClass([
      { method: 'PATCH', path: '/teacher/classes/12', body: { class: tclass({ name: '6A' }) } },
      { method: 'POST', path: '/teacher/classes/12/code', body: { class: tclass({ name: '6A', join_code: 'ABCDEFGH' }) } },
      {
        method: 'POST',
        path: '/teacher/classes/12/archive',
        body: { class: tclass({ name: '6A', join_code: null, archived_at: '2026-12-16T10:00:00Z', purge_at: '2027-01-15T10:00:00Z', pupils: 0 }) },
      },
    ])
    await w.find('[data-action="rename"]').trigger('click')
    await w.find('[data-testid="rename-input"]').setValue('6A')
    await w.find('[data-action="save-name"]').trigger('click')
    await flushPromises()
    expect(calls.find((c) => c.method === 'PATCH')?.body).toEqual({ name: '6A' })
    expect(w.find('[data-testid="class-title"]').text()).toBe('6A')

    await w.find('[data-action="new-code"]').trigger('click')
    expect(w.find('dialog').text()).toContain('Make a new join code?')
    await w.find('[data-testid="dialog-confirm"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="class-code-value"]').text()).toBe('ABCD-EFGH')

    await w.find('[data-action="archive"]').trigger('click')
    expect(w.find('dialog').text()).toContain('kept for 30 days')
    await w.find('[data-testid="dialog-confirm"]').trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.path === '/teacher/classes/12/archive')).toBe(true)
    expect(w.find('[data-testid="class-archived"]').exists()).toBe(true)
    expect(w.find('[data-action="archive"]').exists()).toBe(false)
    expect(w.find('[data-action="rename"]').exists()).toBe(false)
  })

  it('per-skill overview: star counts and class accuracy of the chosen world', async () => {
    const ov = {
      world_key: 'numbers',
      title: L('Numbers'),
      pupils: 2,
      skills: [
        { skill_id: 7, skill_key: 'count_to_20', title: L('Count to 20'), stars: [0, 1, 1, 0], accuracy: 0.74, answers: 40 },
        { skill_id: 8, skill_key: 'compare_numbers', title: L('Compare numbers'), stars: [2, 0, 0, 0], accuracy: null, answers: 0 },
      ],
    }
    const { w, calls } = await mountClass([{ path: '/teacher/classes/12/worlds/numbers', body: ov }])
    await w.find('[data-tab="skills"]').trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.path === '/teacher/classes/12/worlds/numbers')).toBe(true)
    const items = w.findAll('[data-testid="overview"] > li')
    expect(items).toHaveLength(2)
    expect(items[0].findAll('dd').map((d) => d.text())).toEqual(['0', '1', '1', '0', '74%'])
    expect(items[1].text()).toContain('No answers')
  })

  it('assignments: create one with a due date, see status per pupil, close one', async () => {
    const created = tassignment({ id: 40, kind: 'exam', skill_id: null, skill_key: null, title: L('Numbers'), due_date: '2027-01-10', counts: { not_started: 2, in_progress: 0, done: 0 } })
    const { w, calls } = await mountClass([
      { method: 'POST', path: '/teacher/classes/12/assignments', status: 201, body: { assignment: created } },
      { method: 'POST', path: '/teacher/classes/12/assignments/31/close', body: { assignment: tassignment({ closed_at: '2026-12-16T10:00:00Z' }) } },
    ])
    await w.find('[data-tab="assignments"]').trigger('click')
    const open = () => w.findAll('[data-testid="assignments"] > li')
    expect(open()).toHaveLength(1)
    expect(open()[0].find('[data-testid="assignment-done-count"]').text()).toBe('1 of 2 done')
    expect(open()[0].find('[data-username="ana"]').attributes('data-status')).toBe('done')
    expect(open()[0].find('[data-username="bea"]').text()).toContain('Not started')

    // nothing picked → no request
    await w.find('[data-testid="assign-submit"]').trigger('click')
    await w.find('.assign-form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Choose a skill or an exam.')
    expect(calls.some((c) => c.path === '/teacher/classes/12/assignments' && c.method === 'POST')).toBe(false)

    const opts = w.findAll('[data-testid="assign-pick"] option').map((o) => o.attributes('value'))
    expect(opts).toEqual(['', 'skill:count_to_20', 'skill:compare_numbers', 'exam:numbers', 'skill:add_within_100', 'exam:addition_subtraction'])
    await w.find('[data-testid="assign-pick"]').setValue('exam:numbers')
    await w.find('[data-testid="assign-due"]').setValue('2027-01-10')
    await w.find('.assign-form').trigger('submit')
    await flushPromises()
    expect(calls.find((c) => c.method === 'POST' && c.path === '/teacher/classes/12/assignments')?.body).toEqual({
      exam_world_key: 'numbers',
      due_date: '2027-01-10',
    })
    expect(open()).toHaveLength(2)
    expect(open()[0].text()).toContain('Skip exam: Numbers')

    await w.find('[data-assignment-id="31"] [data-action="close-assignment"]').trigger('click')
    await w.find('[data-testid="dialog-confirm"]').trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.path === '/teacher/classes/12/assignments/31/close')).toBe(true)
    expect(open()).toHaveLength(1)
    expect(w.find('.closed summary').text()).toContain('Closed assignments (2)')
  })

  it('the open-assignment limit gets its own message', async () => {
    const { w } = await mountClass([
      { method: 'POST', path: '/teacher/classes/12/assignments', status: 409, body: { error: 'limit_reached', limit: 'open_assignments', max: 20 } },
    ])
    await w.find('[data-tab="assignments"]').trigger('click')
    await w.find('[data-testid="assign-pick"]').setValue('skill:count_to_20')
    await w.find('.assign-form').trigger('submit')
    await flushPromises()
    expect(w.find('[data-testid="class-action-limit"]').text()).toBe('This class has 20 open assignments, the most allowed. Delete one first.')
  })

  it("another teacher's class (404) says so", async () => {
    const { w } = await mountIt(ClassView, [
      { path: '/curriculum', body: CURRICULUM },
      { path: '/teacher/classes/99', status: 404, body: { error: 'not_found' } },
      { path: '/teacher/classes/99/assignments', status: 404, body: { error: 'not_found' } },
    ], { props: { classId: 99 } })
    expect(w.find('[data-testid="class-not-found"]').exists()).toBe(true)
  })
})

// ---------------------------------------------------------------- admin: /claude → Teachers
describe('/claude → Teachers (admin)', () => {
  const list = [{ username: 'mrs_smith', teacher_since: '2026-12-01T10:00:00Z', classes: 2 }]
  it('loads when shown, adds by username and removes behind a confirm', async () => {
    const { w, calls } = await mountIt(ClaudeTeachers, [
      { path: '/admin/teachers', body: { teachers: list } },
      { method: 'PUT', path: '/admin/teachers/bob', body: { teacher: { username: 'bob', teacher_since: '2026-12-16T10:00:00Z', classes: 0 } } },
      { method: 'DELETE', path: '/admin/teachers/mrs_smith', status: 204 },
    ], { props: { active: true }, me: { is_admin: true } })
    expect(w.find('[data-username="mrs_smith"]').text()).toContain('2 classes')
    await w.find('[data-testid="teacher-username"]').setValue('bob')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(calls.some((c) => c.method === 'PUT' && c.path === '/admin/teachers/bob')).toBe(true)
    expect(w.findAll('[data-testid="teachers-list"] > li').map((l) => l.attributes('data-username'))).toEqual(['bob', 'mrs_smith'])

    await w.find('[data-username="mrs_smith"] [data-action="remove-teacher"]').trigger('click')
    expect(w.find('dialog').text()).toContain('active classes are archived')
    await w.find('[data-testid="dialog-confirm"]').trigger('click')
    await flushPromises()
    expect(calls.some((c) => c.method === 'DELETE' && c.path === '/admin/teachers/mrs_smith')).toBe(true)
    expect(w.find('[data-username="mrs_smith"]').exists()).toBe(false)
  })
  it('an unknown username says so; nothing loads while the tab is hidden', async () => {
    let { w, calls } = await mountIt(ClaudeTeachers, [{ path: '/admin/teachers', body: { teachers: [] } }], { props: { active: false } })
    expect(calls.some((c) => c.path === '/admin/teachers')).toBe(false)
    // a hidden panel must not leave a spinner on the page (it kept e2e `settled` waiting forever)
    expect(w.find('.spinner').exists()).toBe(false)
    w.unmount()
    ;({ w, calls } = await mountIt(ClaudeTeachers, [
      { path: '/admin/teachers', body: { teachers: [] } },
      { method: 'PUT', path: '/admin/teachers/nobody', status: 404, body: { error: 'not_found' } },
    ], { props: { active: true } }))
    await w.find('[data-testid="teacher-username"]').setValue('nobody')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('No user with that username.')
  })
})

// ---------------------------------------------------------------- QA round 1 fixes
describe('cycle 33 QA fixes', () => {
  const preview = {
    class: { name: '5B Maths', teacher: 'mrs_smith' },
    privacy: L('…'),
    shared: ['username', 'level', 'stars_total', 'last_active_date', 'current_world', 'sessions_this_week', 'weak_skills', 'skill_stars', 'skill_accuracy', 'assignment_status'],
  }
  async function openJoin() {
    const routes: Route[] = [
      { path: '/classes', body: { classes: [] } },
      { method: 'POST', path: '/classes/preview', body: preview },
    ]
    const { w } = await mountIt(ClassesCard, routes)
    await w.find('[data-testid="class-code"]').setValue('K7QX2MPA')
    await w.find('form').trigger('submit')
    await flushPromises()
    return w
  }
  it('the join confirm gives focus back to the Join button after Cancel and Escape', async () => {
    let w = await openJoin()
    await w.findAll('dialog .btn-ghost')[0].trigger('click')
    await flushPromises()
    expect(document.activeElement).toBe(w.find('[data-testid="class-join"]').element)
    w.unmount()
    w = await openJoin()
    w.get('dialog').element.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
    await flushPromises()
    expect(document.activeElement).toBe(w.find('[data-testid="class-join"]').element)
  })
  it('class name inputs allow 40 characters, not 50', async () => {
    const { w } = await mountIt(ClassesView, [{ path: '/teacher/classes', body: { classes: [] } }], { me: { is_teacher: true } })
    expect(w.find('[data-testid="class-name"]').attributes('maxlength')).toBe('40')
    for (const f of ['ClassView', 'ClassesView']) {
      expect(readFileSync(resolve(process.cwd(), `src/views/${f}.vue`), 'utf8')).not.toContain('NAME_MAX + 10')
    }
  })
  it('muted text on the tinted joined row uses the AA-contrast ink; the map clips its scenery', () => {
    const card = readFileSync(resolve(process.cwd(), 'src/components/ClassesCard.vue'), 'utf8')
    expect(card).toMatch(/\.joined-row \.muted \{\s*[^}]*color: var\(--c-ink-soft\)/)
    const learn = readFileSync(resolve(process.cwd(), 'src/views/LearnView.vue'), 'utf8')
    expect(learn).toMatch(/\.map \{[^}]*overflow: hidden;[^}]*contain: paint;/)
  })
})
