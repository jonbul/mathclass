import { test, expect } from '../../lib/fixtures'
import { runUser } from '../../lib/users'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'

// Cycle 40: the avatar editor on the Profile (docs/API.md "Avatar & cosmetics", cycle-40-contract.md).
// Edit and save the avatar, a friend sees it on their friends list, a locked part can be neither
// chosen in the editor nor saved through the API, axe finds nothing on the editor, and no sideways
// scroll at 320 px.

test('avatar: edit, save, seen by a friend; locked parts stay locked; axe @full', async ({ page, loginAs, pageAs, apiAs }, info) => {
  await loginAs('avatar_a')
  const me = runUser('avatar_a').username
  await page.goto('/profile')
  await expect(page.getByTestId('profile-avatar')).toBeVisible()
  await expect(page.getByTestId('header-avatar')).toBeVisible()

  await page.getByTestId('avatar-edit').click()
  const editor = page.getByTestId('avatar-editor')
  await expect(editor.locator('[role="radiogroup"]')).toHaveCount(8)

  const axe = new AxeAudit(page, info)
  await axe.scan('avatar editor')

  // choose with the mouse and the keyboard
  const hair = editor.locator('.av-row[data-slot="hair"]')
  await hair.locator('[data-part="afro"]').click()
  await expect(hair.locator('[data-part="afro"]')).toHaveAttribute('aria-checked', 'true')
  const eyes = editor.locator('.av-row[data-slot="eyes"]')
  await eyes.locator('[role="radio"][tabindex="0"]').focus()
  await page.keyboard.press('End')
  await expect(eyes.locator('[data-part="sparkle"]')).toHaveAttribute('aria-checked', 'true')
  await expect(eyes.locator('[data-part="sparkle"]')).toBeFocused()
  await editor.locator('.av-row[data-slot="accessory"] [data-part="glasses"]').click()
  await editor.locator('.av-row[data-slot="background"] [data-part="night"]').click()

  // a locked part: a lock and its condition, never chosen
  const crown = editor.locator('.av-row[data-slot="accessory"] [data-part="crown"]')
  await expect(crown).toHaveAttribute('aria-disabled', 'true')
  await expect(crown).toHaveAttribute('aria-label', /Crown, locked: Finish 3 worlds/)
  await crown.click({ force: true })
  await expect(crown).toHaveAttribute('aria-checked', 'false')
  await expect(editor.getByTestId('avatar-locked-detail')).toContainText('Finish 3 worlds')
  await expect(editor.locator('.av-row[data-slot="accessory"] [data-part="glasses"]')).toHaveAttribute('aria-checked', 'true')
  await axe.scan('avatar editor, locked part tapped')

  // save
  const saved = page.waitForResponse((r) => r.url().endsWith('/api/me') && r.request().method() === 'PATCH')
  await editor.getByTestId('avatar-save').click()
  const res = await saved
  expect(res.status()).toBe(200)
  await expect(editor.getByTestId('avatar-saved')).toBeVisible()
  const look = (await res.json()).user.avatar
  expect(look).toMatchObject({ hair: 'afro', eyes: 'sparkle', accessory: 'glasses', background: 'night' })
  const key = ['face', 'hair', 'hair_color', 'eyes', 'mouth', 'accessory', 'background', 'frame'].map((k) => look[k]).join('.')
  await expect(page.getByTestId('header-avatar').locator('svg')).toHaveAttribute('data-avatar', key)

  // the server refuses a locked part too
  const api = await apiAs('avatar_a')
  const bad = await api.raw('PATCH', '/me', { avatar: { ...look, accessory: 'crown' } })
  expect(bad.status()).toBe(400)
  expect((await bad.json()).message).toBe('AVATAR_PART_LOCKED')

  // still the saved look after a reload
  await page.reload()
  await expect(page.getByTestId('profile-avatar')).toHaveAttribute('data-avatar', key)

  // no sideways scroll at 320 px with the editor open
  await page.setViewportSize({ width: 320, height: 700 })
  await page.getByTestId('avatar-edit').click()
  await expect(page.getByTestId('avatar-editor').locator('.av-row').first()).toBeVisible()
  expect(await horizontalOverflow(page), 'sideways scroll at 320 px').toBeLessThanOrEqual(0)

  // the friend sees the new avatar on their friends list
  const pb = await pageAs('avatar_b')
  await pb.goto('/friends')
  const row = pb.getByTestId('friends').locator('li', { hasText: me })
  await expect(row.locator('svg.avatar-svg').first()).toHaveAttribute('data-avatar', key)

  await axe.assertClean()
})
