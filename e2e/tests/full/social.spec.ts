import { test, expect } from '../../lib/fixtures'
import { playSession, QuestionFeed } from '../../lib/play'
import { runUser } from '../../lib/users'
import { skillId } from '../../lib/nav'

test('friends: request, accept, remove @full', async ({ page, loginAs, pageAs }) => {
  await loginAs('friend_a')
  const b = runUser('friend_b')
  await page.goto('/friends')
  await page.locator('#fr-username').fill(b.username)
  await page.locator('form.add-form button[type=submit]').click()
  await expect(page.getByTestId('outgoing')).toContainText(b.username)

  const pb = await pageAs('friend_b')
  await pb.goto('/friends')
  await expect(pb.getByTestId('friend-requests-badge')).toBeVisible()
  const incoming = pb.getByTestId('incoming')
  await expect(incoming).toContainText(runUser('friend_a').username)
  await incoming.locator('[data-action=accept]').first().click()
  await expect(pb.getByTestId('friends')).toContainText(runUser('friend_a').username)

  await page.reload()
  const list = page.getByTestId('friends')
  await expect(list).toContainText(b.username)
  await list.locator('[data-action=remove]').first().click()
  const dlg = page.locator('dialog[open]')
  await expect(dlg).toBeVisible()
  await dlg.locator('button.btn-red').click()
  await expect(page.getByTestId('friends')).toHaveCount(0)
  await pb.reload()
  await expect(pb.getByTestId('friends')).toHaveCount(0)
})

test('duel: challenge, accept, both play the same questions, result @full', async ({ page, loginAs, pageAs, apiAs }) => {
  await loginAs('duel_a')
  const bName = runUser('duel_b').username
  const sid = await skillId(await apiAs('duel_a'), 'count_to_20')

  // A challenges B from the friends list
  await page.goto('/friends')
  await page.locator('[data-action=challenge]').first().click()
  const dlg = page.getByTestId('challenge-dialog')
  await expect(dlg).toBeVisible()
  await dlg.locator(`.skill[data-skill="${sid}"]`).click()
  const created = page.waitForResponse((r) => r.url().endsWith('/api/duels') && r.request().method() === 'POST')
  await dlg.getByTestId('challenge-send').click()
  const duel = await (await created).json()
  const duelId: string = duel.duel?.id ?? duel.id
  expect(duelId).toBeTruthy()

  // B accepts from the duels list
  const pb = await pageAs('duel_b')
  await pb.goto('/duels')
  const row = pb.locator(`[data-duel="${duelId}"]`)
  await expect(row).toBeVisible()
  await row.locator('[data-action=accept]').click()
  await expect(row.locator('[data-action=play]')).toBeVisible()

  // both play
  const play = async (p: typeof page) => {
    const feed = new QuestionFeed(p)
    await p.goto(`/duels/${duelId}`)
    await p.getByTestId('duel-start').click()
    await playSession(p, feed)
    return feed.bodies[0].questions.map((q: any) => [q.kind, q.expression, JSON.stringify(q.prompt), JSON.stringify(q.choices ?? q.match ?? q.order ?? q.number_line ?? null)])
  }
  const qa = await play(page)
  await expect(page.getByTestId('waiting')).toBeVisible()
  const qb = await play(pb)
  expect(qb, 'both players get identical questions').toEqual(qa)

  for (const p of [page, pb]) {
    await p.goto(`/duels/${duelId}`)
    await expect(p.locator('section[data-result]')).toBeVisible()
    await expect(p.getByTestId('versus')).toBeVisible()
  }
  await expect(page.getByTestId('versus')).toContainText(bName)
})
