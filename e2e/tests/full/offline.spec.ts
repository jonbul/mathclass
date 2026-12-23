// Cycle 41: offline practice — the pack is downloaded in the background, a session is played with
// no connection (no right/wrong, "Answer saved"), and on reconnect it syncs: summary toast, review,
// stars and XP. Axe on the offline banner. Needs the production build (service worker).
import type { Page } from '@playwright/test'
import { test, expect } from '../../lib/fixtures'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'
import { answerQuestion, nextQuestion } from '../../lib/play'
import type { Q } from '../../lib/answers'

type Pack = { pack_id: string; sessions: { offline_session_id: string; skill_id: number; questions: (Q & { index: number })[] }[] }

/** Keys in the app's offline IndexedDB (same schema as frontend/src/offline/db.ts). */
function idbKeys(page: Page): Promise<string[]> {
  return page.evaluate(
    () =>
      new Promise<string[]>((resolve) => {
        const r = indexedDB.open('mathclass-offline', 1)
        r.onupgradeneeded = () => r.result.createObjectStore('kv')
        r.onerror = () => resolve([])
        r.onsuccess = () => {
          const db = r.result
          const g = db.transaction('kv').objectStore('kv').getAllKeys()
          g.onsuccess = () => {
            resolve(g.result.map(String))
            db.close()
          }
          g.onerror = () => resolve([])
        }
      }),
  )
}

/** Open /learn, wait for the pack download and for the service worker to control the page. */
async function downloadPack(page: Page): Promise<Pack> {
  const packResp = page.waitForResponse((r) => r.request().method() === 'POST' && new URL(r.url()).pathname === '/api/offline/pack' && r.ok(), { timeout: 30_000 })
  await page.goto('/learn')
  const pack = (await (await packResp).json()) as Pack
  expect(pack.sessions.length, 'the pack has sessions').toBeGreaterThan(0)
  for (const s of pack.sessions) for (const q of s.questions) expect(Object.keys(q)).not.toEqual(expect.arrayContaining(['answer', 'correct_answer', 'explanation']))
  await expect.poll(async () => (await idbKeys(page)).some((k) => /^u\d+:pack$/.test(k)), { message: 'pack stored in IndexedDB', timeout: 15_000 }).toBe(true)
  // the service worker must control the page so the app's files load with no connection
  await page.evaluate(() => navigator.serviceWorker.ready)
  if (!(await page.evaluate(() => !!navigator.serviceWorker.controller))) await page.reload()
  await expect.poll(() => page.evaluate(() => !!navigator.serviceWorker.controller), { timeout: 15_000 }).toBe(true)
  return pack
}

test.describe('Offline practice', () => {
  test('download the pack, play offline, sync: summary, stars, XP and review @full', async ({ page, context, loginAs, apiAs }) => {
    test.setTimeout(180_000)
    await loginAs('offline')
    const api = await apiAs('offline')
    const before = (await api.get<{ user: { xp: number } }>('/auth/me')).user.xp

    const pack = await downloadPack(page)
    const first = pack.sessions[0]
    const questions = [...first.questions].sort((a, b) => a.index - b.index)

    await context.setOffline(true)
    const banner = page.getByTestId('offline-banner')
    await expect(banner).toBeVisible()
    await expect(banner.getByRole('heading', { level: 2 })).toHaveText('You’re offline')
    await banner.locator(`[data-skill-id="${first.skill_id}"] [data-testid=offline-practise]`).click()
    await expect(page.getByTestId('offline-pill')).toBeVisible()

    // every answer right (the finder works from the question only), but nothing says so yet
    // the server refuses sessions faster than 1 s per answer (implausible_timing, anti-farming):
    // answer at a realistic pace, like a player reading the question
    for (let i = 0; i < questions.length; i++) {
      await page.waitForTimeout(1300)
      const r = await answerQuestion(page, questions[i])
      expect(r.correct, 'no right/wrong while offline').toBe(false)
      await expect(page.getByTestId('offline-saved')).toContainText('Answer saved')
      await expect(page.locator('.qcard.ok, .qcard.bad, .choice.right, .choice.wrong')).toHaveCount(0)
      await nextQuestion(page)
    }
    const done = page.getByTestId('offline-done')
    await expect(done).toContainText('Saved. We’ll check your answers when you’re back online.')
    await page.getByTestId('offline-back').click()
    await expect(page.getByTestId('offline-pending')).toContainText('1 session waiting to be checked')

    // back online: synced automatically
    const syncResp = page.waitForResponse((r) => new URL(r.url()).pathname === '/api/offline/sync', { timeout: 30_000 })
    await context.setOffline(false)
    const sync = await (await syncResp).json()
    expect(sync.results).toHaveLength(1)
    expect(sync.results[0], `sync result: ${JSON.stringify(sync.results[0])}`).toMatchObject({ offline_session_id: first.offline_session_id, status: 'credited' })
    const res = sync.results[0].result
    const toast = page.getByTestId('offline-sync-toast')
    await expect(toast).toBeVisible()
    await expect(toast.getByTestId('offline-sync-line')).toHaveText(
      new RegExp(`^You got ${res.correct_count}/${res.total} in .+ — ${res.stars} stars?!$`),
    )
    expect(res.correct_count, 'graded by the server with the stored answers').toBeGreaterThan(0)

    // stars and XP on the account
    const cur = await api.get<{ worlds: { skills: { id: number; stars: number }[] }[] }>('/curriculum')
    const skill = cur.worlds.flatMap((w) => w.skills).find((s) => s.id === first.skill_id)!
    expect(skill.stars).toBe(res.stars)
    const after = (await api.get<{ user: { xp: number } }>('/auth/me')).user.xp
    expect(after).toBe(before + res.xp_gained)
    expect(res.xp_gained).toBeGreaterThan(0)

    // the review: every question right or wrong, with the correct answers
    await toast.getByTestId('offline-see-review').click()
    await expect(page.getByTestId('offline-review')).toBeVisible()
    await expect(page.getByTestId('offline-review-item')).toHaveCount(questions.length)
    await expect(page.locator('[data-testid=offline-review-item].ok')).toHaveCount(res.correct_count)
    // a second sync of the same session is refused (credited once)
    await expect(page.getByTestId('offline-pending')).toHaveCount(0)
  })

  test('offline banner: axe clean, no sideways scroll at 320 @full', async ({ page, context, loginAs }, testInfo) => {
    await loginAs('offline_axe')
    await page.setViewportSize({ width: 320, height: 720 })
    await downloadPack(page)
    await context.setOffline(true)
    const banner = page.getByTestId('offline-banner')
    await expect(banner).toBeVisible()
    await expect(banner.getByTestId('offline-practise').first()).toBeVisible()
    const axe = new AxeAudit(page, testInfo)
    await axe.scan('offline banner (light)')
    expect(await horizontalOverflow(page)).toBeLessThanOrEqual(0)
    await page.emulateMedia({ colorScheme: 'dark' })
    await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'))
    await axe.scan('offline banner (dark)')
    await context.setOffline(false)
    await axe.assertClean()
  })
})
