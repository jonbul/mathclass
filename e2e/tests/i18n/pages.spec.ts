import { test, expect } from '../../lib/fixtures'
import { checkI18n, type Lang } from '../../lib/i18n'
import { APP_PAGES, PUBLIC_PAGES } from '../../lib/pages'
import { skillIds } from '../../lib/api'
import { settled } from '../../lib/nav'
import { watchConsole } from '../../lib/fixtures'
import { LOCALES } from '../../seed/roles.mjs'

// Every page in every language: no raw keys, no English where a translation exists,
// <html lang> right, no vue-i18n warnings (console guard), Catalan without ASCII apostrophes.
for (const lang of LOCALES as Lang[]) {
  test.describe(`${lang}`, () => {
    test(`public pages in ${lang} @i18n`, async ({ browser, consoleProblems }) => {
      const ctx = await browser.newContext({ ignoreHTTPSErrors: true, locale: 'en-US' })
      await ctx.addInitScript((l) => localStorage.setItem('mc_locale', l), lang)
      const page = await ctx.newPage()
      watchConsole(page, consoleProblems)
      const problems: string[] = []
      for (const p of PUBLIC_PAGES) {
        await page.goto(p.path({}))
        await expect(page.locator(p.ready).first()).toBeVisible()
        await settled(page)
        for (const i of await checkI18n(page, lang)) problems.push(`${p.name}: [${i.kind}] ${i.detail}`)
      }
      await ctx.close()
      expect(problems).toEqual([])
    })

    test(`app pages in ${lang} @i18n`, async ({ page, loginAs, apiAs }) => {
      await loginAs(`i18n_${lang}`)
      const ids = await skillIds(await apiAs(`i18n_${lang}`))
      const problems: string[] = []
      for (const p of APP_PAGES) {
        await page.goto(p.path(ids))
        await expect(page.locator(p.ready).first()).toBeVisible()
        await settled(page)
        for (const i of await checkI18n(page, lang)) problems.push(`${p.name}: [${i.kind}] ${i.detail}`)
      }
      expect(problems).toEqual([])
    })
  })
}
