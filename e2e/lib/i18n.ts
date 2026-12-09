// i18n checks against the frontend's own message files (same repo): raw keys, English leaking
// into another language, <html lang>, Catalan apostrophes.
import type { Page } from '@playwright/test'
import en from '../../frontend/src/i18n/locales/en'
import es from '../../frontend/src/i18n/locales/es'
import eu from '../../frontend/src/i18n/locales/eu'
import ca from '../../frontend/src/i18n/locales/ca'
import gl from '../../frontend/src/i18n/locales/gl'

export const MESSAGES: Record<string, any> = { en, es, eu, ca, gl }
export type Lang = 'en' | 'es' | 'eu' | 'ca' | 'gl'

function flatten(o: any, prefix = '', out: Record<string, string> = {}) {
  for (const [k, v] of Object.entries(o ?? {})) {
    const key = prefix ? `${prefix}.${k}` : k
    if (v && typeof v === 'object') flatten(v, key, out)
    else if (typeof v === 'string') out[key] = v
  }
  return out
}

export const FLAT: Record<string, Record<string, string>> = Object.fromEntries(
  Object.entries(MESSAGES).map(([l, m]) => [l, flatten(m)]),
)
export const KEYS = new Set(Object.keys(FLAT.en))
const NAMESPACES = new Set(Object.keys(en))

const plain = (s: string) => !/[{}|@]/.test(s) && s.trim().length >= 4 && /[a-z]/i.test(s)
const norm = (s: string) => s.replace(/\s+/g, ' ').trim()

/** English texts that must not appear on a page in `lang` (keys translated differently there). */
export function englishOnlyTexts(lang: Lang): Map<string, string> {
  const out = new Map<string, string>()
  if (lang === 'en') return out
  const mine = new Set(Object.values(FLAT[lang]).map(norm))
  for (const [k, v] of Object.entries(FLAT.en)) {
    if (!plain(v)) continue
    const t = FLAT[lang][k]
    if (t !== undefined && norm(t) === norm(v)) continue
    if (mine.has(norm(v))) continue // same words used elsewhere in this language
    out.set(norm(v), k)
  }
  return out
}

/** Raw message keys rendered as text (`learn.title`, `practice.check` …). */
export function rawKeysIn(text: string): string[] {
  const found = new Set<string>()
  for (const m of text.matchAll(/\b[a-z][a-zA-Z0-9]*(?:\.[a-zA-Z0-9_]+)+\b/g)) {
    const k = m[0]
    if (KEYS.has(k) || NAMESPACES.has(k.split('.')[0])) found.add(k)
  }
  return [...found]
}

export type I18nIssue = { kind: string; detail: string }

/** Check the page currently shown for `lang`. */
export async function checkI18n(page: Page, lang: Lang): Promise<I18nIssue[]> {
  const issues: I18nIssue[] = []
  const data = await page.evaluate(() => {
    const visible = (e: Element) => {
      const r = (e as HTMLElement).getBoundingClientRect()
      const cs = getComputedStyle(e)
      return r.width > 0 && r.height > 0 && cs.visibility !== 'hidden' && cs.display !== 'none'
    }
    const texts = [...document.querySelectorAll('h1, h2, h3, button, a, label, legend, th, .btn, [role=tab], .nav-text')]
      .filter(visible)
      .map((e) => (e as HTMLElement).innerText)
    const attrs = [...document.querySelectorAll('[aria-label], [title], [placeholder], [alt]')]
      .map((e) => ['aria-label', 'title', 'placeholder', 'alt'].map((a) => e.getAttribute(a) ?? '').join(' | '))
    return {
      lang: document.documentElement.lang,
      body: document.body.innerText,
      texts,
      attrs,
      title: document.title,
    }
  })
  if (data.lang !== lang) issues.push({ kind: 'html-lang', detail: `<html lang="${data.lang}"> on a ${lang} page` })
  const all = [data.body, ...data.attrs, data.title].join('\n')
  for (const k of rawKeysIn(all)) issues.push({ kind: 'raw-key', detail: k })
  const english = englishOnlyTexts(lang)
  for (const t of [...data.texts, ...data.attrs.flatMap((a) => a.split(' | '))]) {
    const n = t.replace(/\s+/g, ' ').trim()
    // a text equal to an English message, or a line of it (buttons with icons)
    for (const line of new Set([n, ...t.split('\n').map((x) => x.trim())])) {
      const key = english.get(line)
      if (key) issues.push({ kind: 'english', detail: `"${line}" (${key})` })
    }
  }
  if (lang === 'ca') {
    for (const m of all.matchAll(/[A-Za-zÀ-ÿ]'[A-Za-zÀ-ÿ]/g)) {
      const at = m.index ?? 0
      issues.push({ kind: 'ca-apostrophe', detail: `…${all.slice(Math.max(0, at - 12), at + 12)}…` })
    }
  }
  // de-duplicate
  const seen = new Set<string>()
  return issues.filter((i) => (seen.has(i.kind + i.detail) ? false : (seen.add(i.kind + i.detail), true)))
}
