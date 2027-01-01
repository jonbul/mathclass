import { test, expect } from '../../lib/fixtures'
import { answerQuestion, nextQuestion, QuestionFeed } from '../../lib/play'
import { startFromLessonIfShown } from '../../lib/nav'
import { freshUsername, runPassword } from '../../lib/users'
import { SMOKE_PROJECTS } from '../../seed/roles.mjs'

const code = (name: string) => (SMOKE_PROJECTS as Record<string, string>)[name] ?? 'x'

test('register, lesson, practice to results, XP/stars on the map, language, logout/login @smoke', async ({ page }, testInfo) => {
  const username = freshUsername(`r${code(testInfo.project.name)}`)
  const password = runPassword()

  await test.step('register', async () => {
    await page.goto('/register')
    await page.getByTestId('age-14plus').check()
    await page.locator('#email').fill(`${username}@example.com`)
    await page.locator('#username').fill(username)
    const pw = page.locator('input[autocomplete="new-password"]')
    await pw.nth(0).fill(password)
    await pw.nth(1).fill(password)
    await page.locator('form button[type=submit]').click()
    await expect(page).toHaveURL(/\/learn$/)
    await expect(page.locator('h1')).toContainText(username)
  })

  const skill = await page.request.get('/api/curriculum').then((r) => r.json())
  const first = skill.worlds[0].skills[0]
  expect(first.key).toBe('count_to_20')
  expect(first.lesson_seen).toBe(false)

  const feed = new QuestionFeed(page)
  await test.step('open the first skill: its lesson comes first', async () => {
    // cycle 34: Learn opens the planet overview; world 1's planet opens its map
    await page.locator('[data-testid="planet"][href="/learn/world/numbers"]').click()
    await expect(page).toHaveURL(/\/learn\/world\/numbers$/)
    // a map node always opens its lesson first; the Practise button then starts the questions
    await page.locator(`a.node[data-skill-id="${first.id}"]`).click()
    await expect(page).toHaveURL(new RegExp(`/lesson/${first.id}$`))
    await expect(page.locator('.qcard')).toHaveCount(0)
    await expect(page.locator('#main h1, #main h2').first()).not.toBeEmpty()
    await expect(page.getByTestId('lesson-practise-top')).toBeVisible()
    await page.getByTestId('lesson-practise').click()
    await expect(page).toHaveURL(new RegExp(`/practice/${first.id}$`))
    await startFromLessonIfShown(page)
  })

  let finish: any
  await test.step('practice all questions right → results', async () => {
    const finishResp = page.waitForResponse((r) => /\/api\/sessions\/[^/]+\/finish$/.test(r.url()) && r.request().method() === 'POST', { timeout: 0 })
    const q0 = await feed.next()
    for (let i = 0; i < feed.total; i++) {
      const q = i === 0 ? q0 : await feed.next()
      const r = await answerQuestion(page, q, { mode: i % 2 ? 'keyboard' : 'tap' })
      expect(r.solved, `answer finder knows question ${i}: ${q.kind} ${q.expression}`).toBe(true)
      expect(r.correct, `server accepts the right answer to ${q.kind} "${q.expression}"`).toBe(true)
      await nextQuestion(page)
      if (i < feed.total - 1) await expect(page.locator('.feedback')).toHaveCount(0)
    }
    finish = await (await finishResp).json()
    await expect(page.locator('.results')).toBeVisible()
    await expect(page.locator('.results .res-score')).toContainText(`${feed.total}`)
    expect(finish.stars).toBe(3)
    expect(finish.xp_gained).toBeGreaterThan(0)
    // first session → "New badges" dialog; Esc closes it
    const dlg = page.locator('dialog[open]')
    await expect(dlg).toBeVisible()
    await expect(dlg).toContainText(/first/i)
    await page.keyboard.press('Escape')
    await expect(dlg).toHaveCount(0)
  })

  await test.step('XP and stars show on the map', async () => {
    await page.locator('.results a[href="/learn"]').last().click()
    await expect(page).toHaveURL(/\/learn$/)
    await expect(page.locator('[data-testid="planet"][href="/learn/world/numbers"]')).toHaveAttribute('aria-label', /^World 1, .+, 3 of \d+ stars/)
    await page.goto('/learn/world/numbers')
    const node = page.locator(`a.node[data-skill-id="${first.id}"]`)
    await expect(node).toHaveAttribute('aria-label', /3/)
    await expect(page.locator('.lvl')).toHaveAttribute('title', `${finish.total_xp} XP`)
    const cur = await page.request.get('/api/curriculum').then((r) => r.json())
    expect(cur.worlds[0].skills[0].stars).toBe(3)
    expect(cur.worlds[0].skills[1].unlocked).toBe(true)
  })

  await test.step('switch language → saved on the server', async () => {
    await page.locator('.lang-toggle').click()
    await page.locator('.lang-item[lang="es"]').click()
    await expect(page.locator('html')).toHaveAttribute('lang', 'es')
    await expect.poll(async () => (await (await page.request.get('/api/auth/me')).json()).user.locale).toBe('es')
    await page.reload()
    await expect(page.locator('html')).toHaveAttribute('lang', 'es')
  })

  await test.step('logout and log back in', async () => {
    await page.locator('header button.hdr-btn').click()
    await expect(page.locator('header a.hdr-btn[href="/login"]')).toBeVisible()
    expect((await page.request.get('/api/auth/me')).status()).toBe(401)
    await page.goto('/learn')
    await expect(page).toHaveURL(/\/login/)
    await page.locator('#login').fill(username)
    await page.locator('input[autocomplete="current-password"]').fill(password)
    await page.locator('form button[type=submit]').click()
    await expect(page).toHaveURL(/\/learn$/)
    await expect(page.locator('html')).toHaveAttribute('lang', 'es') // the account's language comes back
  })
})
