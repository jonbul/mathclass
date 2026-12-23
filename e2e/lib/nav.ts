// Navigation helpers shared by the suites.
import { expect, type Page } from '@playwright/test'
import type { Api } from './api'
import { skillIds } from './api'

let idsCache: Record<string, number> | null = null
export async function skillId(api: Api, key: string): Promise<number> {
  idsCache = idsCache ?? (await skillIds(api))
  const id = idsCache[key]
  if (!id) throw new Error(`unknown skill key ${key}`)
  return id
}

/** Open /practice/<id> and get to the first question (clicks "Practise now" if a lesson shows first). */
export async function openPractice(page: Page, id: number) {
  await page.goto(`/practice/${id}`)
  await startFromLessonIfShown(page)
}

export async function startFromLessonIfShown(page: Page) {
  const q = page.locator('.qcard')
  const go = page.locator('.practise-now')
  await expect(q.or(go).first()).toBeVisible({ timeout: 20_000 })
  // The lesson may already be fading out (its button was just clicked): then the button goes away
  // under this click, which is fine. What counts is that a question shows.
  if (!(await q.isVisible()) && (await go.first().isVisible())) await go.first().click({ timeout: 5_000 }).catch(() => {})
  await expect(q).toBeVisible({ timeout: 20_000 })
}

/** Wait until the SPA has rendered a page (main has content, no spinner). */
export async function settled(page: Page) {
  await expect(page.locator('#main')).not.toBeEmpty()
  await expect(page.locator('#main .spinner')).toHaveCount(0, { timeout: 15_000 })
}

/**
 * Cycle 34: the Learn page shows the planet overview by default once 3 worlds are reached. Tests
 * about the long map pick it on the account first (PATCH /me `learn_view`, like the "Map" switch).
 */
export async function useLearnView(api: Api, view: 'planets' | 'map' | null) {
  const u = await api.json<{ user: { learn_view?: string | null } }>('PATCH', '/me', { learn_view: view })
  expect(u.user.learn_view ?? null, 'the account remembers the Learn view').toBe(view)
}
