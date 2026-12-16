import { test, expect } from '../../lib/fixtures'

// Cycle 23: the admin-only /claude page — tab menu (Status · Roadmap · Suggestions · History),
// hash deep links, keyboard, and the roadmap groups built from plans.json (file order).
// The CI stack seeds e2e/ci/claude-state/*.json; expectations are derived from the API so the
// test also holds for whatever plans another stack has.

type Plan = { id: string | null; status: string }
const group = (s: string) => {
  const k = String(s ?? '').trim().toLowerCase().replace(/[\s-]+/g, '_')
  return k === 'in_progress' ? 'now' : k === 'planned' ? 'next' : k === 'done' ? 'done' : 'ideas'
}

test('claude: tab menu, deep links and roadmap groups @full', async ({ page, loginAs, apiAs }) => {
  test.skip(process.env.E2E_ADMIN !== '1', 'admin flows need the CI-only admin test account (E2E_ADMIN=1)')
  await loginAs('claude_admin')
  const api = await apiAs('claude_admin')
  const data = await api.get('/claude/status')
  const plans: Plan[] = data.plans ?? []
  const ids = (g: string) => plans.filter((p) => group(p.status) === g).map((p) => String(p.id ?? ''))

  await page.goto('/claude')
  const tabs = page.getByRole('tablist')
  await expect(tabs).toBeVisible()
  await expect(page.getByRole('tab')).toHaveText([/Status/, /Roadmap/, /Suggestions/, /History/, /Teachers/])
  // Status first and selected; the team status is on it
  await expect(page.locator('#ctab-status')).toHaveAttribute('aria-selected', 'true')
  await expect(page.locator('#cpanel-status')).toBeVisible()
  await expect(page.locator('#cpanel-status .agent')).toHaveCount(5)
  await expect(page.locator('#cpanel-status .agent')).toContainText([/Manager/, /Backend/, /Frontend/, /Tester/, /Infra/])
  await expect(page.locator('#cpanel-roadmap')).toBeHidden()

  // click → hash; each tab shows only its panel
  for (const id of ['roadmap', 'suggestions', 'history', 'status']) {
    await page.locator(`#ctab-${id}`).click()
    await expect(page).toHaveURL(new RegExp(`/claude#${id}$`))
    await expect(page.locator(`#cpanel-${id}`)).toBeVisible()
    await expect(page.locator('[role=tabpanel]:visible')).toHaveCount(1)
  }
  // back / forward
  await page.goBack()
  await expect(page.locator('#ctab-history')).toHaveAttribute('aria-selected', 'true')
  await page.goForward()
  await expect(page.locator('#ctab-status')).toHaveAttribute('aria-selected', 'true')

  // keyboard: arrows move focus and selection, End/Home jump
  await page.locator('#ctab-status').focus()
  await page.keyboard.press('ArrowRight')
  await expect(page.locator('#ctab-roadmap')).toBeFocused()
  await expect(page.locator('#ctab-roadmap')).toHaveAttribute('aria-selected', 'true')
  await page.keyboard.press('End')
  await expect(page.locator('#ctab-teachers')).toBeFocused()
  await page.keyboard.press('Home')
  await expect(page.locator('#ctab-status')).toHaveAttribute('aria-selected', 'true')

  // deep link to the roadmap
  await page.goto('/claude#roadmap')
  const panel = page.locator('#cpanel-roadmap')
  await expect(panel).toBeVisible()
  await expect(page.locator('#ctab-roadmap')).toHaveAttribute('aria-selected', 'true')
  await expect(panel.locator('.rm-note')).toContainText('tentative')
  if (!plans.length) {
    await expect(panel.getByTestId('roadmap-empty')).toBeVisible()
  } else {
    const groups = ['now', 'next', 'ideas', ...(ids('done').length ? ['done'] : [])]
    await expect(panel.locator('[data-group]')).toHaveCount(groups.length)
    expect(await panel.locator('[data-group]').evaluateAll((els) => els.map((e) => e.getAttribute('data-group')))).toEqual(groups)
    for (const g of ['now', 'next', 'ideas']) {
      const shown = await panel.locator(`[data-group="${g}"] .plan`).evaluateAll((els) => els.map((e) => e.getAttribute('data-plan-id') ?? ''))
      expect(shown, `${g}: plans.json order`).toEqual(ids(g))
    }
    // "≈ cycle N" counts up from the cycle after status.cycle (in progress or last finished)
    const cycle = Number(data.status?.cycle ?? 0)
    if (cycle > 0 && ids('next').length) {
      const first = cycle + 1
      const want = ids('next').map((_, i) => `≈ cycle ${first + i}`)
      await expect(panel.locator('[data-group="next"] [data-testid=estimate]')).toHaveText(want)
    }
    await expect(panel.getByTestId('ideas-label')).toHaveText(/Not fixed — may change or be dropped/)
    await expect(page.locator('#ctab-roadmap .ctab-badge')).toHaveCount(ids('next').length ? 1 : 0)
    if (ids('done').length) {
      const done = panel.locator('details[data-group="done"]')
      await expect(done).not.toHaveAttribute('open', '')
      await expect(done.locator('summary')).toHaveText(`Done (${ids('done').length})`)
      await expect(done.locator('.plan').first()).toBeHidden()
      await done.locator('summary').click()
      const shown = await done.locator('.plan').evaluateAll((els) => els.map((e) => e.getAttribute('data-plan-id') ?? ''))
      expect(shown, 'done: newest first').toEqual(ids('done').reverse())
    }
  }

  // unknown hash → Status
  await page.goto('/claude#nope')
  await expect(page.locator('#ctab-status')).toHaveAttribute('aria-selected', 'true')
  await expect(page.locator('#cpanel-status')).toBeVisible()
})
