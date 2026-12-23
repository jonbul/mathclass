import { test, expect } from '@playwright/test'
import { releaseGuardReason, assertSafeTarget } from '../../lib/guard.mjs'
import { solve, value, type Q } from '../../lib/answers'
import { readFileSync } from 'node:fs'
import { rawKeysIn, englishOnlyTexts } from '../../lib/i18n'
import { plan, newRunId, RUN_ID_RE, cleanupSql } from '../../seed/plan.mjs'

test.describe('release guard @unit', () => {
  test('allows QA and CI targets', () => {
    for (const u of ['https://localhost:10010', 'https://127.0.0.1:10010/', 'https://jonbul.ddns.net:10010', 'https://jaes.app:10010', 'https://localhost:10443', 'http://localhost:8080'])
      expect(releaseGuardReason(u), u).toBeNull()
  })
  test('refuses release', () => {
    for (const u of ['https://localhost:10000', 'https://127.0.0.1:10000/learn', 'https://jonbul.ddns.net', 'https://jonbul.ddns.net:443', 'https://mathclass.jaes.app', 'https://jaes.app', 'https://www.jonbul.ddns.net:10000', 'ftp://localhost:10010', 'not a url'])
      expect(releaseGuardReason(u), u).not.toBeNull()
    expect(() => assertSafeTarget('https://localhost:10000')).toThrow(/release guard/)
  })
})

const q = (o: Partial<Q>): Q => ({ id: 'x', kind: 'numeric', prompt: { en: '' }, expression: '', ...o }) as Q

test.describe('answer finder @unit', () => {
  // The exam test (modes.spec.ts) answers with this finder: a typed place-value question ("How many
  // tens …", expression `47`) once got the whole number (`47`) and failed the 12/12 pass by chance.
  test('place value: the digit asked for, never the whole number', () => {
    expect(solve(q({ prompt: { en: 'How many tens does this number have?' }, expression: '47' }))).toBe('4')
    expect(solve(q({ prompt: { en: 'How many ones does this number have?' }, expression: '83' }))).toBe('3')
    expect(solve(q({ prompt: { en: 'How many hundreds does this number have?' }, expression: '519' }))).toBe('5')
    expect(solve(q({ prompt: { en: 'What is the tens digit of 963?' }, expression: '963' }))).toBe('6')
    expect(solve(q({ prompt: { en: 'How many tens does this number have?' }, expression: '21', kind: 'choice', choices: ['3', '1', '4', '2'] }))).toBe('2')
    // unknown wording / shape: the finder says "unknown" instead of guessing
    expect(solve(q({ prompt: { en: 'How many tens does this number have?' }, expression: '4.7' }))).toBeNull()
  })
  test('every captured world 1 question (all kinds) is solved right', () => {
    const cases = JSON.parse(readFileSync(new URL('../deep/fixtures/solver-cases.json', import.meta.url), 'utf8')) as (Q & { skill: string; answer: string })[]
    const w1 = ['count_to_20', 'before_after', 'compare_numbers', 'place_value', 'skip_counting']
    const bad: string[] = []
    let n = 0
    for (const c of cases.filter((x) => w1.includes(x.skill) && (x.kind === 'numeric' || x.kind === 'choice'))) {
      n++
      const got = solve(c)
      if (got === null || Number(got) !== Number(c.answer.replace('−', '-'))) if (got !== c.answer) bad.push(`${c.skill}: ${c.prompt.en} | ${c.expression} → ${got} (server: ${c.answer})`)
    }
    expect(n).toBeGreaterThan(30)
    expect(bad).toEqual([])
  })
  test('arithmetic values', () => {
    expect(value('7 × 8')).toBe(56)
    expect(value('3/4')).toBe(0.75)
    expect(value('−3 + 5')).toBe(2)
    expect(value('2^3')).toBe(8)
    expect(value('√49')).toBe(7)
    expect(value('25%')).toBe(0.25)
    expect(value('4 × (−2)')).toBe(-8)
  })
  test('typed and choice questions', () => {
    expect(solve(q({ expression: '★★★★★ ★★' }))).toBe('7')
    expect(solve(q({ expression: '47 + 38 = ?' }))).toBe('85')
    expect(solve(q({ expression: '52 − ? = 27' }))).toBe('25')
    expect(solve(q({ expression: '? × 5 = 35' }))).toBe('7')
    expect(solve(q({ expression: '9, ?' }))).toBe('10')
    expect(solve(q({ expression: '?, 10' }))).toBe('9')
    expect(solve(q({ expression: '4, ?, 6' }))).toBe('5')
    expect(solve(q({ expression: '2, 4, 6, ?' }))).toBe('8')
    expect(solve(q({ kind: 'choice', expression: '12 ? 9', choices: ['<', '=', '>'] }))).toBe('>')
    expect(solve(q({ kind: 'choice', prompt: { en: 'Which number is the biggest?' }, expression: '', choices: ['3', '17', '9', '12'] }))).toBe('17')
    expect(solve(q({ kind: 'choice', expression: '6 × 7 = ?', choices: ['40', '42', '48', '36'] }))).toBe('42')
    expect(solve(q({ expression: 'x = 3 → 2x + 5 = ?' }))).toBeNull() // not for this finder
  })
  test('interactive questions', () => {
    expect(solve(q({ kind: 'match', match: { left: ['7 × 8', '6 × 9', '4 × 7'], right: ['54', '28', '56'] } }))).toBe('2,0,1')
    expect(solve(q({ kind: 'order', order: { items: ['3/4', '1/2', '5/6', '1/3'], direction: 'asc' } }))).toBe('3,1,0,2')
    expect(solve(q({ kind: 'order', order: { items: ['3', '10', '7'], direction: 'desc' } }))).toBe('1,2,0')
    expect(solve(q({ kind: 'number_line', expression: '★★★', number_line: { min: '0', max: '10', step: '1', labels: ['0', '10'] } }))).toBe('3')
    expect(solve(q({ kind: 'number_line', expression: '■■■□', number_line: { min: '0', max: '1', step: '1/4', labels: ['0', '1'] } }))).toBe('0.75')
  })
})

test.describe('i18n helpers @unit', () => {
  test('raw keys are detected, ordinary text is not', () => {
    expect(rawKeysIn('Hello practice.check and learn.title')).toEqual(['practice.check', 'learn.title'])
    expect(rawKeysIn('e.g. 0.75 or www.example.com')).toEqual([])
  })
  test('english-only texts exclude identical translations', () => {
    const es = englishOnlyTexts('es')
    expect(es.size).toBeGreaterThan(100)
    expect(es.has('MathClass')).toBe(false)
  })
})

test.describe('seed planner @unit', () => {
  test('run ids and usernames', async () => {
    for (let i = 0; i < 20; i++) expect(newRunId()).toMatch(RUN_ID_RE)
    const { meta, sql } = await plan({ runId: 'abc123' })
    for (const u of Object.values(meta.users) as any[]) {
      expect(u.username).toMatch(/^e2eabc123_[a-z0-9_]+$/)
      expect(u.username.length).toBeLessThanOrEqual(24)
    }
    expect((meta.users as Record<string, unknown>).suggest_admin).toBeUndefined() // admin roles only with E2E_ADMIN=1
    expect(sql).toContain('BEGIN;')
    expect(sql).not.toMatch(/jonbul/i)
    // every statement only touches this run's users
    for (const line of sql.split('\n').filter((l) => /^(INSERT|UPDATE|DELETE)/.test(l))) expect(line).toContain('e2eabc123_')
    await expect(plan({ runId: 'BAD' })).rejects.toThrow()
  })
  test('cleanup only matches e2e users', () => {
    const s = cleanupSql(24)
    expect(s).toContain("username ~ '^e2e[0-9a-z]{6}_[a-z0-9_]+$'")
    expect(s).not.toMatch(/DELETE FROM users WHERE created_at/)
  })
})
