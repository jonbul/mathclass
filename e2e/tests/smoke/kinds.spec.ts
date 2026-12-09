import { test, expect } from '../../lib/fixtures'
import { answerQuestion, nextQuestion, QuestionFeed, type Mode } from '../../lib/play'
import { openPractice, skillId } from '../../lib/nav'
import { SMOKE_PROJECTS } from '../../seed/roles.mjs'

// One question of each kind (typed, choice, match, order, number line), answered by tap and by
// keyboard, all through the real practice screen; every answer must be judged right.
const CASES: { skill: string; kinds: string[] }[] = [
  { skill: 'count_to_20', kinds: ['numeric', 'choice', 'number_line'] },
  { skill: 'compare_numbers', kinds: ['order', 'choice'] },
  { skill: 'times_tables_2_5_10', kinds: ['match', 'numeric'] },
]

for (const c of CASES) {
  test(`${c.kinds.join(' + ')} by tap and keyboard (${c.skill}) @smoke`, async ({ page, loginAs, apiAs }, testInfo) => {
    const role = `kinds_${(SMOKE_PROJECTS as Record<string, string>)[testInfo.project.name] ?? 'c'}`
    await loginAs(role)
    const api = await apiAs(role)
    const feed = new QuestionFeed(page)
    await openPractice(page, await skillId(api, c.skill))
    const seen = new Map<string, Set<Mode>>()
    const q0 = await feed.next()
    for (let i = 0; i < feed.total; i++) {
      const q = i === 0 ? q0 : await feed.next()
      const modes = seen.get(q.kind) ?? new Set<Mode>()
      const mode: Mode = modes.has('tap') && !modes.has('keyboard') ? 'keyboard' : 'tap'
      const r = await answerQuestion(page, q, { mode })
      expect(r.solved, `answer finder knows ${q.kind} "${q.expression}"`).toBe(true)
      expect(r.correct, `${q.kind} "${q.expression}" answered right by ${mode}`).toBe(true)
      modes.add(mode)
      seen.set(q.kind, modes)
      await nextQuestion(page, mode)
      if (i < feed.total - 1) await expect(page.locator('.feedback')).toHaveCount(0)
    }
    await expect(page.locator('.results')).toBeVisible()
    for (const k of c.kinds) {
      expect([...(seen.get(k) ?? [])].sort(), `${k} answered by tap and keyboard`).toEqual(['keyboard', 'tap'])
    }
  })
}
