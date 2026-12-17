import { test, expect } from '../../lib/fixtures'
import { skillId } from '../../lib/nav'
import { AxeAudit, horizontalOverflow } from '../../lib/a11y'

// Cycle 38: printable worksheets (docs/cycles/cycle-38.md, docs/API.md "Worksheets"). Opened from the
// triangle_angle_sum lesson: the preview shows the numbered questions (triangle figures in black and
// white, lettered true/false choices) and the answer key; the seed goes into the URL and reprints the
// same sheet; the printed PDF (Chromium) has 2+ pages and none of the app chrome; axe finds nothing.

/** Pages of a PDF made by Chromium (Skia writes one `/Type /Page` object per page). */
const pdfPages = (pdf: Buffer) => (pdf.toString('latin1').match(/\/Type\s*\/Page(?!s)/g) ?? []).length

test('worksheet from a lesson: preview, answer key, reprint by seed, PDF without chrome, axe @full', async ({ page, loginAs, apiAs }, info) => {
  await loginAs('worksheet')
  const id = await skillId(await apiAs('worksheet'), 'triangle_angle_sum')
  await page.goto(`/lesson/${id}`)
  await page.getByTestId('lesson-worksheet').click()
  await expect(page).toHaveURL(new RegExp(`/worksheet/${id}\\?count=10&seed=[A-Z0-9]{6}$`))
  const seed = new URL(page.url()).searchParams.get('seed')!

  // the preview: title, name / date / class, 10 numbered questions, the key with 10 answers
  const paper = page.getByTestId('ws-paper')
  await expect(paper).toBeVisible()
  await expect(page.getByTestId('ws-seed')).toHaveText(seed)
  await expect(paper.locator('.ws-fields')).toContainText('Name')
  const questions = paper.getByTestId('ws-question')
  await expect(questions).toHaveCount(10)
  await expect(paper.getByTestId('ws-key-item')).toHaveCount(10)
  await expect(paper.locator('.ws-foot').first()).toContainText(seed)
  for (let i = 0; i < 10; i++) {
    const q = questions.nth(i)
    await expect(q.locator('.ws-prompt')).not.toBeEmpty()
    const format = await q.getAttribute('data-format')
    if (format === 'choice') {
      await expect(q.locator('.ws-choice .ws-letter').first()).toHaveText('A')
      await expect(paper.getByTestId('ws-key-item').nth(i).locator('.ws-key-letters')).toHaveText(/^[A-Z]$/)
    } else {
      expect(format, `question ${i + 1}`).toBe('write')
      await expect(q.locator('.ws-answer')).toBeVisible()
      // the triangle prints black on white
      await expect(q.locator('[data-testid="figure"]')).toHaveClass(/fig-paper/)
    }
  }
  const sheetText = await paper.locator('[data-testid="ws-questions"]').innerText()

  // the key can be left out
  await page.getByTestId('ws-key-toggle').uncheck()
  await expect(page.getByTestId('ws-key')).toHaveCount(0)
  await page.getByTestId('ws-key-toggle').check()
  await expect(page.getByTestId('ws-key')).toBeVisible()

  // axe on the preview, and no sideways scroll at 320 px
  const axe = new AxeAudit(page, info)
  await axe.scan('worksheet preview')
  await page.setViewportSize({ width: 320, height: 700 })
  expect(await horizontalOverflow(page), 'sideways scroll at 320 px').toBeLessThanOrEqual(0)
  await page.setViewportSize({ width: 1280, height: 800 })

  // print: no app chrome, no options, the key on a page of its own
  await page.emulateMedia({ media: 'print' })
  await expect(page.locator('header.header')).toBeHidden()
  await expect(page.locator('footer.footer')).toBeHidden()
  await expect(page.getByTestId('ws-controls')).toBeHidden()
  await expect(paper).toBeVisible()
  expect(await page.getByTestId('ws-key').evaluate((el) => getComputedStyle(el).breakBefore)).toBe('page')
  expect(await page.evaluate(() => getComputedStyle(document.body).backgroundColor)).toBe('rgb(255, 255, 255)')
  const pdf = await page.pdf({ format: 'A4', printBackground: true })
  expect(pdfPages(pdf), 'questions + answer key pages').toBeGreaterThanOrEqual(2)
  await info.attach('worksheet.pdf', { body: pdf, contentType: 'application/pdf' })
  await page.emulateMedia({ media: 'screen' })

  // "New questions": another seed in the URL; the old link reprints the old sheet exactly
  await page.getByTestId('ws-new').click()
  await expect(page.getByTestId('ws-seed')).not.toHaveText(seed)
  await expect(page).toHaveURL(/seed=[A-Z0-9]{6}/)
  await page.goto(`/worksheet/${id}?count=10&seed=${seed}`)
  await expect(page.getByTestId('ws-question')).toHaveCount(10)
  expect(await page.getByTestId('ws-questions').innerText()).toBe(sheetText)

  await axe.assertClean()
})
