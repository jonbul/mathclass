// Cycle 55: a room shown in the list of open rooms, found and joined by a stranger; names hidden until shown.
import { test, expect } from '../../lib/fixtures'
import { skillId } from '../../lib/nav'
import { runUser } from '../../lib/users'

test('open rooms: found in the list, names hidden until shown, off the list @full', async ({ page, loginAs, pageAs, apiAs }) => {
  const sid = await skillId(await apiAs('live_open_host'), 'before_after')
  const name = runUser('live_open_host').username
  await loginAs('live_open_host')
  await page.goto('/live')
  await page.getByTestId('live-create').click()
  const form = page.getByTestId('live-settings')
  await form.locator(`[data-skill="${sid}"]`).check()
  await expect(form.getByTestId('live-open-new')).not.toBeChecked()
  await form.getByTestId('live-open-new').check()
  await page.getByTestId('live-settings-submit').click()
  await expect(page.getByTestId('live-listed')).toBeVisible()
  const code = new URL(page.url()).pathname.slice(-6)

  const other = await pageAs('live_open_finder')
  await other.goto('/live')
  const row = other.locator(`[data-room="${code}"]`)
  await expect(row).toBeVisible()
  await expect(row).not.toContainText(name)
  await row.getByRole('link').click()
  await expect(other.getByTestId('live-preview')).not.toContainText(name)
  await other.getByTestId('live-join').click()
  const players = other.getByTestId('live-players').locator('[data-player]')
  await expect(players).toHaveCount(2)
  await expect(other.locator('body')).not.toContainText(name)

  // the host shows their name; the other one stays P2
  await page.getByTestId('live-show-name').click()
  await expect(players.first()).toContainText(name)
  await expect(page.getByTestId('live-players')).not.toContainText(runUser('live_open_finder').username)

  // off the list, for somebody who looks for one
  const third = await pageAs('live_open_third')
  await third.goto('/live')
  await expect(third.locator(`[data-room="${code}"]`)).toBeVisible()
  await page.getByTestId('live-open').click()
  await expect(page.getByTestId('live-listed')).toHaveCount(0)
  await third.getByTestId('live-rooms-refresh').click()
  await expect(third.locator(`[data-room="${code}"]`)).toHaveCount(0)
})
