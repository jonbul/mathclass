import type { Page } from '@playwright/test'
import { test, expect, watchConsole } from '../../lib/fixtures'
import { AxeAudit, auditDialog, horizontalOverflow, tabStops } from '../../lib/a11y'
import { APP_PAGES, PUBLIC_PAGES } from '../../lib/pages'
import { skillIds } from '../../lib/api'
import { openPractice, settled } from '../../lib/nav'
import { answerQuestion, nextQuestion, QuestionFeed } from '../../lib/play'
import type { Q } from '../../lib/answers'

// axe (wcag2a/2aa/21aa/22aa) on every page and the key states, at 390 and 1280, light and dark:
// any serious/critical violation fails. Also: no sideways scroll at 390, keyboard focus rings,
// skip link first, dialogs trap focus and give it back on Esc.
// many axe scans per test: give them time (CI runners and a busy host are slow)
test.describe.configure({ timeout: 300_000 })

const COMBOS = [
  { id: '390l', width: 390, height: 844, scheme: 'light' as const },
  { id: '390d', width: 390, height: 844, scheme: 'dark' as const },
  { id: '1280l', width: 1280, height: 800, scheme: 'light' as const },
  { id: '1280d', width: 1280, height: 800, scheme: 'dark' as const },
]

async function overflowCheck(page: Page, width: number, state: string, sink: string[]) {
  if (width > 400) return
  const o = await horizontalOverflow(page)
  if (o > 0) sink.push(`${state}: page scrolls sideways by ${o}px at ${width}px`)
}

/** Answer questions (right, by tap) until the next one matches `want`; returns it (not answered). */
async function advanceTo(page: Page, feed: QuestionFeed, want: (q: Q) => boolean): Promise<Q> {
  for (let i = 0; i < 10; i++) {
    const q = await feed.next()
    if (want(q)) return q
    await answerQuestion(page, q)
    await nextQuestion(page)
    await expect(page.locator('.feedback')).toHaveCount(0)
  }
  throw new Error('wanted question kind not found in the session')
}

for (const c of COMBOS) {
  test.describe(`${c.id}`, () => {
    test.use({ viewport: { width: c.width, height: c.height }, colorScheme: c.scheme })

    test(`pages at ${c.width} ${c.scheme} @a11y`, async ({ page, browser, loginAs, apiAs, consoleProblems }, info) => {
      const axe = new AxeAudit(page, info)
      const sideways: string[] = []
      // logged out
      const ctx = await browser.newContext({ ignoreHTTPSErrors: true, viewport: { width: c.width, height: c.height }, colorScheme: c.scheme })
      await ctx.addInitScript(() => localStorage.setItem('mc_locale', 'en'))
      const anon = await ctx.newPage()
      watchConsole(anon, consoleProblems)
      const anonAxe = new AxeAudit(anon, info)
      for (const p of PUBLIC_PAGES) {
        await anon.goto(p.path({}))
        await expect(anon.locator(p.ready).first()).toBeVisible()
        await settled(anon)
        await anonAxe.scan(`public ${p.name}`)
        await overflowCheck(anon, c.width, p.name, sideways)
      }
      // language menu open
      await anon.locator('.lang-toggle').click()
      await expect(anon.locator('.lang-menu')).toBeVisible()
      await anonAxe.scan('language menu open')
      await ctx.close()
      // logged in
      const role = `a11y_${c.id}`
      await loginAs(role)
      const ids = await skillIds(await apiAs(role))
      for (const p of APP_PAGES) {
        await page.goto(p.path(ids))
        await expect(page.locator(p.ready).first()).toBeVisible()
        await settled(page)
        await axe.scan(p.name)
        await overflowCheck(page, c.width, p.name, sideways)
      }
      // profile: delete form open (the danger zone state)
      await page.goto('/profile')
      await page.getByTestId('delete-start').click()
      await expect(page.getByTestId('delete-form')).toBeVisible()
      await axe.scan('profile delete form')
      axe.failing.push(...anonAxe.failing)
      axe.other.push(...anonAxe.other)
      axe.scans += anonAxe.scans
      expect.soft(sideways).toEqual([])
      await axe.assertClean()
    })

    test(`question states, feedback, dialogs, results at ${c.width} ${c.scheme} @a11y`, async ({ page, loginAs, apiAs }, info) => {
      const role = `a11y_${c.id}`
      await loginAs(role)
      const api = await apiAs(role)
      const ids = await skillIds(api)
      const axe = new AxeAudit(page, info)
      const sideways: string[] = []
      const scan = async (state: string) => {
        await axe.scan(state)
        await overflowCheck(page, c.width, state, sideways)
      }

      // count_to_20: typed, choice, number line; right and wrong feedback; results (+ badges dialog)
      let feed = new QuestionFeed(page)
      await openPractice(page, ids.count_to_20)
      let wrongDone = false
      for (let i = 0; i < 10; i++) {
        const q = await feed.next()
        await scan(`question ${q.kind}`)
        const wrong: boolean = !wrongDone && q.kind === 'choice'
        await answerQuestion(page, q, { correct: !wrong })
        if (i < 3 || wrong) await scan(`feedback ${wrong ? 'wrong' : 'right'} ${q.kind}`)
        wrongDone ||= wrong
        if (i === 4) {
          // lesson dialog from the question screen
          await nextQuestion(page)
          await expect(page.locator('.feedback')).toHaveCount(0)
          await page.locator('.lesson-btn').click()
          await expect(page.locator('dialog.lesson-dialog[open]')).toBeVisible()
          await scan('lesson dialog')
          await page.keyboard.press('Escape')
          await expect(page.locator('dialog.lesson-dialog[open]')).toHaveCount(0)
          continue
        }
        await nextQuestion(page)
        if (i < 9) await expect(page.locator('.feedback')).toHaveCount(0)
      }
      await expect(page.locator('.results')).toBeVisible()
      const dlg = page.locator('dialog[open]')
      if (await dlg.isVisible().catch(() => false)) {
        await scan('new badges dialog')
        await page.keyboard.press('Escape')
      }
      await scan('results')

      // times tables: match question, paired state, wrong arrangement feedback, quit dialog
      feed = new QuestionFeed(page)
      await openPractice(page, ids.times_tables_2_5_10)
      let q = await advanceTo(page, feed, (x) => x.kind === 'match')
      await scan('question match')
      await page.locator('[data-left="0"]').click()
      await scan('match item selected')
      await answerQuestion(page, q, { correct: false }).catch(async () => {
        // the selection above may already have paired; answer from a clean state
        await page.getByTestId('match-reset').click()
        await answerQuestion(page, q, { correct: false })
      })
      await scan('feedback wrong match (arrangement)')
      await nextQuestion(page)
      await page.locator('button.quit').click()
      await expect(page.locator('dialog[open]')).toBeVisible()
      await scan('quit confirm dialog')
      await page.keyboard.press('Escape')

      // compare numbers: order question, grabbed state, wrong feedback
      feed = new QuestionFeed(page)
      await openPractice(page, ids.compare_numbers)
      q = await advanceTo(page, feed, (x) => x.kind === 'order')
      await scan('question order')
      await page.locator('[data-item]').first().focus()
      await page.keyboard.press('Space')
      await scan('order item grabbed')
      await page.keyboard.press('Space')
      await answerQuestion(page, q, { correct: false })
      await scan('feedback wrong order')

      expect.soft(sideways).toEqual([])
      await axe.assertClean()
    })
  })
}

// Cycle 23: the admin-only /claude page and its tabs (each panel, Done expanded), 390/1280 × light/dark.
test('claude tabs at 390 and 1280, light and dark @a11y', async ({ page, loginAs }, info) => {
  test.skip(process.env.E2E_ADMIN !== '1', 'the /claude page needs the CI-only admin test account (E2E_ADMIN=1)')
  await loginAs('claude_a11y')
  const axe = new AxeAudit(page, info)
  const sideways: string[] = []
  for (const c of COMBOS) {
    await page.setViewportSize({ width: c.width, height: c.height })
    await page.emulateMedia({ colorScheme: c.scheme })
    await page.goto('/claude')
    await expect(page.getByRole('tablist')).toBeVisible()
    await settled(page)
    for (const id of ['status', 'roadmap', 'suggestions', 'history', 'teachers']) {
      await page.locator(`#ctab-${id}`).click()
      await expect(page.locator(`#cpanel-${id}`)).toBeVisible()
      await axe.scan(`claude ${id} ${c.id}`)
      await overflowCheck(page, c.width, `claude ${id} ${c.id}`, sideways)
    }
    const done = page.locator('#cpanel-roadmap details[data-group="done"] summary')
    await page.locator('#ctab-roadmap').click()
    if (await done.count()) {
      await done.click()
      await axe.scan(`claude roadmap done open ${c.id}`)
      await overflowCheck(page, c.width, `claude roadmap done open ${c.id}`, sideways)
    }
  }
  expect.soft(sideways).toEqual([])
  await axe.assertClean()
})

test.describe('keyboard', () => {
  for (const c of [COMBOS[2], COMBOS[1]]) {
    test(`skip link first, focus rings everywhere, dialogs trap focus at ${c.width} ${c.scheme} @a11y`, async ({ page, loginAs, apiAs }) => {
      await page.setViewportSize({ width: c.width, height: c.height })
      await page.emulateMedia({ colorScheme: c.scheme })
      const role = `a11y_${c.id}`
      await loginAs(role)
      const ids = await skillIds(await apiAs(role))
      const problems: string[] = []
      for (const path of ['/learn', '/friends', '/profile', '/leaderboard', `/practice/${ids.count_to_20}`]) {
        await page.goto(path)
        await settled(page)
        if (path.startsWith('/practice')) await expect(page.locator('.qcard')).toBeVisible()
        const stops = await tabStops(page, 45)
        if (!stops.length) problems.push(`${path}: nothing focusable by Tab`)
        else if (!/skip-link/.test(stops[0].el)) problems.push(`${path}: first Tab stop is ${stops[0].el}, not the skip link`)
        for (const s of stops.filter((x) => !x.ring)) problems.push(`${path}: no focus ring on ${s.el} (${s.why})`)
      }
      // skip link moves focus to main
      await page.goto('/learn')
      await settled(page)
      await page.keyboard.press('Tab')
      await page.keyboard.press('Enter')
      expect(await page.evaluate(() => document.activeElement?.id)).toBe('main')

      // dialogs: lesson (practice), quit confirm, challenge (friends), language menu Esc
      const feed = new QuestionFeed(page)
      await openPractice(page, ids.count_to_20)
      await answerQuestion(page, await feed.next()) // quitting only asks once something was answered
      await nextQuestion(page)
      await expect(page.locator('.feedback')).toHaveCount(0)
      const lessonBtn = page.locator('.lesson-btn')
      let r = await auditDialog(page, lessonBtn, async () => {
        await lessonBtn.focus()
        await page.keyboard.press('Enter')
      })
      problems.push(...r.escapes.map((e) => `lesson dialog: ${e}`))
      if (!r.returned) problems.push('lesson dialog: focus not returned to the Lesson button on Esc')
      const quit = page.locator('button.quit')
      r = await auditDialog(page, quit, async () => {
        await quit.focus()
        await page.keyboard.press('Enter')
      })
      problems.push(...r.escapes.map((e) => `quit dialog: ${e}`))
      if (!r.returned) problems.push('quit dialog: focus not returned to the quit button on Esc')

      await page.goto('/friends')
      const challenge = page.locator('[data-action=challenge]').first()
      await expect(challenge).toBeVisible()
      r = await auditDialog(page, challenge, async () => {
        await challenge.focus()
        await page.keyboard.press('Enter')
      })
      problems.push(...r.escapes.map((e) => `challenge dialog: ${e}`))
      if (!r.returned) problems.push('challenge dialog: focus not returned on Esc')

      const lang = page.locator('.lang-toggle')
      await lang.focus()
      await page.keyboard.press('Enter')
      await expect(page.locator('.lang-menu')).toBeVisible()
      await page.keyboard.press('Escape')
      await expect(page.locator('.lang-menu')).toHaveCount(0)
      if (!(await lang.evaluate((e) => e === document.activeElement))) problems.push('language menu: focus not returned on Esc')

      expect(problems).toEqual([])
    })
  }
})
