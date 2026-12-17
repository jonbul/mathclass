// @deep: classroom mode (cycle 33, docs/API.md "Classroom"). Authz (non-teacher → 403, another
// teacher's class / non-member → 404, anonymous → 401), the join flow and its brute-force rate
// limit, the count limits, the assignment lifecycle (not_started → in_progress → done), what a
// teacher can see of a pupil, leaving/removing/archiving, and the admin teacher toggle (CI only).
import { test, expect } from '@playwright/test'
import { runMeta } from '../../lib/users'
import { anonymous, answerAndCheck, as, expectStatus, runUser, skills, startPractice } from './support'

const PUPIL_KEYS = [
  'avatar', 'current_world', 'joined_at', 'last_active_date', 'level', 'sessions_this_week', 'stars_total', 'username', 'weak_skills',
]
const ALPHABET = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789'
const randomCode = () => Array.from({ length: 8 }, () => ALPHABET[Math.floor(Math.random() * ALPHABET.length)]).join('')

test.describe('classroom @deep', () => {
  test('class lifecycle, authz, privacy and assignment status @deep', async () => {
    test.setTimeout(120_000)
    const T = await as('deep_teach_a')
    const T2 = await as('deep_teach_b')
    const P1 = await as('deep_pupil_1')
    const P2 = await as('deep_pupil_2')
    const O = await as('deep_outsider')
    const anon = await anonymous()
    const p1 = runUser('deep_pupil_1')
    const p2 = runUser('deep_pupil_2')
    const t = runUser('deep_teach_a')

    // roles
    expect((await T.get('/auth/me')).user.is_teacher).toBe(true)
    expect((await P1.get('/auth/me')).user.is_teacher).toBe(false)
    await expectStatus(await P1.raw('GET', '/teacher/classes'), 403, 'forbidden')
    await expectStatus(await P1.raw('POST', '/teacher/classes', { name: 'Hack' }), 403, 'forbidden')
    await expectStatus(await anon.raw('GET', '/teacher/classes'), 401, 'unauthorized')
    await expectStatus(await anon.raw('GET', '/classes'), 401, 'unauthorized')
    await expectStatus(await anon.raw('POST', '/classes/join', { code: 'AAAAAAAA', accept_privacy: true }), 401)

    // create (name validated like a username)
    await expectStatus(await T.raw('POST', '/teacher/classes', { name: '' }), 400, 'validation_error')
    await expectStatus(await T.raw('POST', '/teacher/classes', { name: 'x'.repeat(41) }), 400, 'validation_error')
    await expectStatus(await T.raw('POST', '/teacher/classes', { name: 'Hi <b>there</b>' }), 400, 'validation_error')
    await expectStatus(await T.raw('POST', '/teacher/classes', { name: 'clase de mierda' }), 400, 'validation_error')
    const created = await expectStatus(await T.raw('POST', '/teacher/classes', { name: '  Deep 5B  ' }), 201)
    const cls = created.class
    expect(cls.name).toBe('Deep 5B')
    expect(cls.join_code).toMatch(/^[ABCDEFGHJKMNPQRSTUVWXYZ2-9]{8}$/)
    expect(cls.pupils).toBe(0)
    const base = `/teacher/classes/${cls.id}`

    // another teacher / a pupil: 404 / 403 on every class endpoint
    const classCalls: [string, string, unknown?][] = [
      ['GET', base],
      ['PATCH', base, { name: 'Stolen' }],
      ['POST', `${base}/code`],
      ['POST', `${base}/archive`],
      ['DELETE', `${base}/pupils/${p1.username}`],
      ['GET', `${base}/worlds/numbers`],
      ['GET', `${base}/assignments`],
      ['POST', `${base}/assignments`, { skill_key: 'count_to_20' }],
      ['POST', `${base}/assignments/1/close`],
    ]
    for (const [m, p, data] of classCalls) {
      await expectStatus(await T2.raw(m, p, data), 404, 'not_found')
      await expectStatus(await T2.raw(m, p.replace(`/classes/${cls.id}`, '/classes/999999999'), data), 404, 'not_found')
      await expectStatus(await P1.raw(m, p, data), 403, 'forbidden')
      await expectStatus(await anon.raw(m, p, data), 401)
    }
    expect((await T2.get('/teacher/classes')).classes.map((c: any) => c.id)).not.toContain(cls.id)

    // preview (case-insensitive, dashes ok) shows the class and the fixed privacy text
    const lower = cls.join_code.toLowerCase()
    const pv = await expectStatus(await P1.raw('POST', '/classes/preview', { code: `${lower.slice(0, 4)}-${lower.slice(4)}` }), 200)
    expect(pv.class).toEqual({ name: 'Deep 5B', teacher: t.username })
    for (const l of ['en', 'es', 'eu', 'ca', 'gl']) expect(pv.privacy[l].length).toBeGreaterThan(100)
    expect(pv.shared).toContain('weak_skills')
    expect((await P1.get('/classes')).classes).toEqual([]) // preview writes nothing

    // join
    await expectStatus(await P1.raw('POST', '/classes/join', { code: cls.join_code }), 400, 'validation_error')
    await expectStatus(await P1.raw('POST', '/classes/join', { code: cls.join_code, accept_privacy: false }), 400, 'validation_error')
    await expectStatus(await T.raw('POST', '/classes/join', { code: cls.join_code, accept_privacy: true }), 409, 'own_class')
    const j = await expectStatus(await P1.raw('POST', '/classes/join', { code: cls.join_code, accept_privacy: true }), 201)
    expect(j.class).toMatchObject({ id: cls.id, name: 'Deep 5B', teacher: t.username })
    await expectStatus(await P1.raw('POST', '/classes/join', { code: cls.join_code, accept_privacy: true }), 409, 'already_member')
    await expectStatus(await P2.raw('POST', '/classes/join', { code: cls.join_code, accept_privacy: true }), 201)
    expect((await P1.get('/classes')).classes).toHaveLength(1)

    // assignments: validation, duplicates
    const A = (data: unknown) => T.raw('POST', `${base}/assignments`, data)
    await expectStatus(await A({}), 400, 'validation_error')
    await expectStatus(await A({ skill_key: 'count_to_20', exam_world_key: 'numbers' }), 400, 'validation_error')
    await expectStatus(await A({ skill_key: 'no_such_skill' }), 400, 'validation_error')
    await expectStatus(await A({ exam_world_key: 'no_such_world' }), 400, 'validation_error')
    await expectStatus(await A({ skill_key: 'count_to_20', due_date: '2000-01-01' }), 400, 'validation_error')
    await expectStatus(await A({ skill_key: 'count_to_20', due_date: 'soon' }), 400, 'validation_error')
    const due = new Date(Date.now() + 7 * 86400_000).toISOString().slice(0, 10)
    const sa = (await expectStatus(await A({ skill_key: 'count_to_20', due_date: due }), 201)).assignment
    expect(sa).toMatchObject({ kind: 'skill', skill_key: 'count_to_20', world_key: 'numbers', due_date: due, closed_at: null })
    expect(sa.counts).toEqual({ not_started: 2, in_progress: 0, done: 0 })
    await expectStatus(await A({ skill_key: 'count_to_20' }), 409, 'assignment_exists')
    const ea = (await expectStatus(await A({ exam_world_key: 'numbers' }), 201)).assignment
    expect(ea).toMatchObject({ kind: 'exam', skill_key: null, skill_id: null, world_key: 'numbers' })
    expect(ea.counts.not_started).toBe(2)

    // pupil strip
    let mine = await P1.get('/classes/assignments')
    expect(mine.assignments.map((a: any) => a.id).sort()).toEqual([sa.id, ea.id].sort())
    expect(mine.assignments[0].id).toBe(sa.id) // a due date sorts before none
    expect(mine.assignments.every((a: any) => a.status === 'not_started' && a.class_name === 'Deep 5B')).toBe(true)
    expect(mine.done_total).toBe(0)
    expect((await O.get('/classes/assignments')).assignments).toEqual([])

    // P1 plays count_to_20 perfectly → done; P2 starts one → in_progress
    const s = await startPractice(P1, 'count_to_20')
    for (const q of s.questions) await answerAndCheck(P1, `/sessions/${s.session_id}`, 'count_to_20', q)
    const fin = await P1.post(`/sessions/${s.session_id}/finish`)
    expect(fin.stars).toBeGreaterThanOrEqual(2)
    await startPractice(P2, 'count_to_20')
    mine = await P1.get('/classes/assignments')
    expect(mine.assignments.find((a: any) => a.id === sa.id).status).toBe('done')
    expect(mine.assignments.find((a: any) => a.id === ea.id).status).toBe('not_started')
    expect(mine.done_total).toBe(1)
    expect((await P2.get('/classes/assignments')).assignments.find((a: any) => a.id === sa.id).status).toBe('in_progress')
    let list = (await T.get(`${base}/assignments`)).assignments
    const tsa = list.find((a: any) => a.id === sa.id)
    expect(tsa.counts).toEqual({ not_started: 0, in_progress: 1, done: 1 })
    expect(Object.fromEntries(tsa.pupils.map((p: any) => [p.username, p.status]))).toEqual({
      [p1.username]: 'done',
      [p2.username]: 'in_progress',
    })

    // the teacher's view of the pupils: exactly the documented fields
    const view = await T.get(base)
    expect(view.class.pupils).toBe(2)
    expect(view.pupils.map((p: any) => p.username).sort()).toEqual([p1.username, p2.username].sort())
    for (const p of view.pupils) expect(Object.keys(p).sort()).toEqual(PUPIL_KEYS)
    const v1 = view.pupils.find((p: any) => p.username === p1.username)
    expect(v1.sessions_this_week).toBeGreaterThanOrEqual(1)
    expect(v1.current_world).toBe('numbers')
    const text = JSON.stringify(view)
    for (const secret of [p1.email, p2.email, p1.token!, 'xp', 'friends', 'duels', 'suggestions']) expect(text).not.toContain(secret)
    const ov = await T.get(`${base}/worlds/numbers`)
    expect(ov.pupils).toBe(2)
    const c20 = ov.skills.find((x: any) => x.skill_key === 'count_to_20')
    expect(c20.stars.reduce((a: number, b: number) => a + b, 0)).toBe(2)
    expect(c20.answers).toBeGreaterThanOrEqual(10)
    expect(c20.accuracy).toBeGreaterThan(0)
    await expectStatus(await T.raw('GET', `${base}/worlds/nope`), 404, 'not_found')

    // non-member can't leave / see; leaving hides the pupil at once
    await expectStatus(await O.raw('DELETE', `/classes/${cls.id}`), 404, 'not_found')
    await expectStatus(await O.raw('DELETE', '/classes/abc'), 404, 'not_found')
    await expectStatus(await P2.raw('DELETE', `/classes/${cls.id}`), 204)
    await expectStatus(await P2.raw('DELETE', `/classes/${cls.id}`), 404, 'not_found')
    expect((await T.get(base)).pupils.map((p: any) => p.username)).toEqual([p1.username])
    list = (await T.get(`${base}/assignments`)).assignments
    expect(list.find((a: any) => a.id === sa.id).pupils.map((p: any) => p.username)).toEqual([p1.username])
    expect((await P2.get('/classes/assignments')).assignments).toEqual([])
    expect((await T.get(`${base}/worlds/numbers`)).pupils).toBe(1)

    // close an assignment: gone from the strip, still counted
    const closed = await T.post(`${base}/assignments/${sa.id}/close`)
    expect(closed.assignment.closed_at).toBeTruthy()
    await expectStatus(await T.raw('POST', `${base}/assignments/${sa.id}/close`), 409, 'assignment_closed')
    await expectStatus(await T.raw('POST', `${base}/assignments/999999999/close`), 404, 'not_found')
    mine = await P1.get('/classes/assignments')
    expect(mine.assignments.map((a: any) => a.id)).toEqual([ea.id])
    expect(mine.done_total).toBe(1)
    // a closed target can be assigned again
    await expectStatus(await A({ skill_key: 'count_to_20' }), 201)

    // the export carries the membership and own assignment statuses
    const exp = await P1.get('/me/export')
    expect(exp.profile.is_teacher).toBe(false)
    expect(exp.classes.joined).toEqual([expect.objectContaining({ name: 'Deep 5B', teacher: t.username })])
    expect(exp.classes.assignments.find((a: any) => a.skill_key === 'count_to_20' && a.closed_at).status).toBe('done')
    const texp = await T.get('/me/export')
    expect(texp.classes.teaching.find((c: any) => c.name === 'Deep 5B')).toMatchObject({ pupils: 1 })
    expect(JSON.stringify(texp.classes)).not.toContain(p1.username)

    // rename, new code (old one stops working), remove pupil
    await expectStatus(await T.raw('PATCH', base, { name: 'a  b' }), 400, 'validation_error')
    expect((await T.json('PATCH', base, { name: 'Deep 5C' })).class.name).toBe('Deep 5C')
    const old = cls.join_code
    const fresh = (await T.post(`${base}/code`)).class.join_code
    expect(fresh).not.toBe(old)
    await expectStatus(await P2.raw('POST', '/classes/preview', { code: old }), 404, 'not_found')
    await expectStatus(await P2.raw('POST', '/classes/preview', { code: fresh }), 200)
    await expectStatus(await T.raw('DELETE', `${base}/pupils/${p1.username.toUpperCase()}`), 204)
    await expectStatus(await T.raw('DELETE', `${base}/pupils/${p1.username}`), 404, 'not_found')
    expect((await P1.get('/classes')).classes).toEqual([])

    // archive: read-only, code gone, writes 409
    await expectStatus(await P2.raw('POST', '/classes/join', { code: fresh, accept_privacy: true }), 201)
    const arch = (await T.post(`${base}/archive`)).class
    expect(arch.archived_at).toBeTruthy()
    expect(arch.join_code).toBeNull()
    expect(arch.purge_at).toBeTruthy()
    expect(arch.pupils).toBe(0)
    expect(arch.open_assignments).toBe(0)
    expect((await P2.get('/classes')).classes).toEqual([])
    await expectStatus(await P1.raw('POST', '/classes/preview', { code: fresh }), 404, 'not_found')
    for (const [m, p, data] of [
      ['PATCH', base, { name: 'Again' }],
      ['POST', `${base}/code`],
      ['POST', `${base}/archive`],
      ['POST', `${base}/assignments`, { skill_key: 'compare_numbers' }],
      ['POST', `${base}/assignments/${ea.id}/close`],
      ['DELETE', `${base}/pupils/${p2.username}`],
    ] as [string, string, unknown?][]) {
      await expectStatus(await T.raw(m, p, data), 409, 'class_archived')
    }
    expect((await T.get(base)).pupils).toEqual([])
    for (const a of [T, T2, P1, P2, O, anon]) await a.dispose()
  })

  test('join code brute force is rate limited @deep', async () => {
    const B = await as('deep_brute')
    try {
      // every call counts: wrong codes, malformed codes and invalid bodies alike
      await expectStatus(await B.raw('POST', '/classes/preview', { nope: 1 }), 400, 'validation_error')
      await expectStatus(await B.raw('POST', '/classes/join', { code: 'IIII0000', accept_privacy: true }), 400, 'validation_error')
      for (let i = 0; i < 8; i++) {
        const r = await B.raw('POST', i % 2 ? '/classes/join' : '/classes/preview', { code: randomCode(), accept_privacy: true })
        await expectStatus(r, 404, 'not_found')
      }
      await expectStatus(await B.raw('POST', '/classes/preview', { code: randomCode() }), 429, 'rate_limited')
      await expectStatus(await B.raw('POST', '/classes/join', { code: randomCode(), accept_privacy: true }), 429, 'rate_limited')
      // other endpoints are not affected
      await expectStatus(await B.raw('GET', '/classes'), 200)
    } finally {
      await B.dispose()
    }
  })

  test('class, membership and assignment limits; class write rate limit @deep', async () => {
    test.setTimeout(120_000)
    const T = await as('deep_teach_b')
    const P3 = await as('deep_pupil_3')
    const P4 = await as('deep_pupil_4')
    try {
      const ids: number[] = []
      const codes: string[] = []
      for (let i = 1; i <= 10; i++) {
        const c = (await expectStatus(await T.raw('POST', '/teacher/classes', { name: `Limit ${i}` }), 201)).class
        ids.push(c.id)
        codes.push(c.join_code)
      }
      const lim = await expectStatus(await T.raw('POST', '/teacher/classes', { name: 'Limit 11' }), 409, 'limit_reached')
      expect(lim).toMatchObject({ limit: 'teacher_classes', max: 10 })
      const all = await T.get('/teacher/classes')
      expect(all.limits).toEqual({ teacher_classes: 10, class_pupils: 50, open_assignments: 20 })
      expect(all.classes).toHaveLength(10)

      // a user is in at most 3 classes
      for (const code of codes.slice(0, 3)) await expectStatus(await P3.raw('POST', '/classes/join', { code, accept_privacy: true }), 201)
      const jl = await expectStatus(await P3.raw('POST', '/classes/join', { code: codes[3], accept_privacy: true }), 409, 'limit_reached')
      expect(jl).toMatchObject({ limit: 'joined_classes', max: 3 })
      await expectStatus(await P3.raw('POST', '/classes/preview', { code: codes[3] }), 409, 'limit_reached')
      // leaving frees a slot
      await expectStatus(await P3.raw('DELETE', `/classes/${ids[0]}`), 204)
      await expectStatus(await P3.raw('POST', '/classes/join', { code: codes[3], accept_privacy: true }), 201)

      // 20 open assignments per class
      const { byKey } = await skills(P4)
      const keys = Object.keys(byKey).slice(0, 21)
      for (const k of keys.slice(0, 20)) await expectStatus(await T.raw('POST', `/teacher/classes/${ids[1]}/assignments`, { skill_key: k }), 201)
      const al = await expectStatus(await T.raw('POST', `/teacher/classes/${ids[1]}/assignments`, { skill_key: keys[20] }), 409, 'limit_reached')
      expect(al).toMatchObject({ limit: 'open_assignments', max: 20 })
      // archiving makes room for a new class; its pupils leave
      await T.post(`/teacher/classes/${ids[1]}/archive`)
      expect((await P3.get('/classes')).classes.map((c: any) => c.id)).not.toContain(ids[1])
      await expectStatus(await T.raw('POST', '/teacher/classes', { name: 'Limit 11' }), 201)

      // class writes: 30 per hour per teacher (13 used above: 11 creates, 1 archive, 1 create), then refused
      const statuses: number[] = []
      for (let i = 0; i < 25; i++) statuses.push((await T.raw('PATCH', `/teacher/classes/${ids[2]}`, { name: `Rename ${i}` })).status())
      // (the lifecycle test's 404 probes of this teacher count too, so only the shape is fixed)
      const ok = statuses.indexOf(429)
      expect(ok, JSON.stringify(statuses)).toBeGreaterThanOrEqual(0)
      expect(ok).toBeLessThanOrEqual(17)
      expect(statuses.slice(0, ok).every((s) => s === 200), JSON.stringify(statuses)).toBe(true)
      expect(statuses.slice(ok).every((s) => s === 429), JSON.stringify(statuses)).toBe(true)
      await expectStatus(await T.raw('POST', `/teacher/classes/${ids[2]}/code`), 429, 'rate_limited')
      // reads still work
      await expectStatus(await T.raw('GET', `/teacher/classes/${ids[2]}`), 200)
    } finally {
      for (const a of [T, P3, P4]) await a.dispose()
    }
  })

  test('admin teacher toggle @deep', async () => {
    const meta = runMeta()
    const admin = ['claude_admin', 'suggest_admin', 'claude_a11y'].find((r) => meta.users[r]?.admin)
    const P = await as('deep_pupil_4')
    try {
      // non-admins can't toggle or list
      await expectStatus(await P.raw('GET', '/admin/teachers'), 403, 'forbidden')
      await expectStatus(await P.raw('PUT', `/admin/teachers/${runUser('deep_pupil_4').username}`), 403, 'forbidden')
      await expectStatus(await P.raw('DELETE', `/admin/teachers/${runUser('deep_teach_a').username}`), 403, 'forbidden')
      test.skip(!meta.admin || !admin, 'admin roles only exist with E2E_ADMIN=1 (CI)')
      const A = await as(admin!)
      const u = runUser('deep_pupil_4').username
      try {
        await expectStatus(await A.raw('PUT', '/admin/teachers/nobody_here_xyz'), 404, 'not_found')
        await expectStatus(await A.raw('DELETE', `/admin/teachers/${u}`), 404, 'not_found') // not a teacher
        const g = await A.json('PUT', `/admin/teachers/${u.toUpperCase()}`)
        expect(g.teacher).toMatchObject({ username: u, classes: 0 })
        expect((await A.json('PUT', `/admin/teachers/${u}`)).teacher.teacher_since).toBe(g.teacher.teacher_since)
        expect((await A.get('/admin/teachers')).teachers.map((t: any) => t.username)).toContain(u)
        expect((await P.get('/auth/me')).user.is_teacher).toBe(true)
        const c = (await P.json('POST', '/teacher/classes', { name: 'Toggle' })).class
        const T = await as('deep_teach_a')
        await expectStatus(await T.raw('POST', '/classes/join', { code: c.join_code, accept_privacy: true }), 201)
        await expectStatus(await A.raw('DELETE', `/admin/teachers/${u}`), 204)
        expect((await P.get('/auth/me')).user.is_teacher).toBe(false)
        await expectStatus(await P.raw('GET', '/teacher/classes'), 403, 'forbidden')
        // revoking archived the class: its pupils left
        expect((await T.get('/classes')).classes.map((x: any) => x.id)).not.toContain(c.id)
        await expectStatus(await T.raw('POST', '/classes/preview', { code: c.join_code }), 404, 'not_found')
        await T.dispose()
      } finally {
        await A.dispose()
      }
    } finally {
      await P.dispose()
    }
  })
})
