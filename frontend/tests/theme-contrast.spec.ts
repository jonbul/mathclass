/// <reference types="node" />
/**
 * WCAG AA contrast of the colour tokens, computed from the real stylesheets in both themes
 * (cycle 9). Text pairs need 4.5:1; large text and UI parts 3:1.
 */
import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'

// Read as files: vitest does not hand CSS (even `?raw`) to tests.
const read = (p: string) => readFileSync(new URL(p, import.meta.url), 'utf8')
const mainCss = read('../src/styles/main.css')
const learnView = read('../src/views/LearnView.vue')

type RGB = [number, number, number, number]

function parseColor(v: string): RGB {
  const s = v.trim().toLowerCase()
  let m = s.match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/)
  if (m) {
    const h = m[1].length === 3 ? [...m[1]].map((c) => c + c).join('') : m[1]
    return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16)).concat(1) as RGB
  }
  m = s.match(/^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*(?:,\s*([\d.]+)\s*)?\)$/)
  if (m) return [Number(m[1]), Number(m[2]), Number(m[3]), m[4] == null ? 1 : Number(m[4])]
  throw new Error(`not a colour: ${v}`)
}

/** Composite a (possibly translucent) colour over an opaque background. */
function over(fg: RGB, bg: RGB): RGB {
  const a = fg[3]
  return [0, 1, 2].map((i) => fg[i] * a + bg[i] * (1 - a)).concat(1) as RGB
}

function luminance([r, g, b]: RGB): number {
  const f = (c: number) => {
    const x = c / 255
    return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4
  }
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
}

function contrast(a: RGB, b: RGB): number {
  const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p)
  return (x + 0.05) / (y + 0.05)
}

/** `--name: value;` declarations of the first block whose selector matches exactly. */
function block(css: string, selector: string): Record<string, string> {
  const start = css.indexOf(`${selector} {`)
  if (start < 0) throw new Error(`no block ${selector}`)
  const body = css.slice(css.indexOf('{', start) + 1, css.indexOf('}', start))
  const out: Record<string, string> = {}
  for (const m of body.matchAll(/--([\w-]+):\s*([^;]+);/g)) out[m[1]] = m[2].trim()
  return out
}

const light = block(mainCss, ':root')
const dark = { ...light, ...block(mainCss, ":root[data-theme='dark']") }
const THEMES = { light, dark }

/** Resolve a token (or literal colour) to an opaque colour; translucent ones over `base`. */
function color(tokens: Record<string, string>, name: string, base?: RGB): RGB {
  const raw = name.startsWith('#') ? name : tokens[name]
  if (!raw) throw new Error(`unknown token --${name}`)
  const c = parseColor(raw)
  return c[3] < 1 ? over(c, base ?? color(tokens, 'c-card')) : c
}

// [foreground, background, minimum ratio, where it is used]
const TEXT = 4.5
const LARGE = 3
const PAIRS: [string, string, number, string][] = [
  ['ink', 'bg', TEXT, 'body text'],
  ['ink', 'card', TEXT, 'card text'],
  ['ink', 'surface-2', TEXT, 'rows, leaderboard'],
  ['ink', 'input', TEXT, 'inputs'],
  ['ink', 'plate', TEXT, 'map node labels'],
  ['ink-soft', 'bg', TEXT, 'intro text'],
  ['ink-soft', 'card', TEXT, 'secondary text'],
  ['ink-soft', 'surface-2', TEXT, 'plan descriptions'],
  ['ink-soft', 'plate', TEXT, 'best times on the map'],
  ['ink-soft', 'locked-soft', TEXT, 'lock pill'],
  ['muted', 'bg', TEXT, 'hints on the page'],
  ['muted', 'card', TEXT, 'hints in cards'],
  ['muted', 'surface-2', TEXT, 'table headers'],
  ['muted', 'nav-bg', TEXT, 'tab bar'],
  ['primary-dark', 'card', TEXT, 'links'],
  ['primary-dark', 'bg', TEXT, 'links on the page'],
  ['primary-dark', 'primary-soft', TEXT, 'active tab, pills'],
  ['primary-dark', 'surface-2', TEXT, 'friend stats'],
  ['on-primary', 'primary', TEXT, 'primary buttons'],
  ['on-primary', 'green-strong', TEXT, 'green buttons'],
  ['on-primary', 'red-strong', TEXT, 'red buttons'],
  ['on-yellow', 'yellow', TEXT, 'yellow buttons, level pill'],
  ['yellow-ink', 'yellow-soft', TEXT, 'notices, XP tiles'],
  ['yellow-ink', 'card', TEXT, 'badge dates'],
  ['green-ink', 'green-soft', TEXT, 'correct feedback'],
  ['red-ink', 'red-soft', TEXT, 'wrong feedback, errors'],
  ['teal-ink', 'teal-soft', TEXT, 'tiles'],
  ['orange-ink', 'orange-soft', TEXT, 'streak tiles'],
  ['pink-ink', 'pink-soft', TEXT, 'tiles'],
  ['success', 'card', TEXT, 'saved messages'],
  ['success', 'bg', TEXT, 'saved messages'],
  ['success', 'green-soft', TEXT, 'score pill'],
  ['danger', 'card', TEXT, 'field errors'],
  ['danger', 'bg', TEXT, 'field errors'],
  ['danger', 'surface-2', TEXT, 'keypad delete'],
  ['card', 'ink', TEXT, 'skip link, selected scope, toast'],
  ['on-header', 'header-a', TEXT, 'header'],
  ['on-header', 'header-b', TEXT, 'header'],
  ['on-header', 'header-c', LARGE, 'header (gradient end, mostly off-screen)'],
  ['locked-ink', 'locked-soft', LARGE, 'locked node icon'],
]

describe('colour tokens: WCAG AA in both themes', () => {
  it('parses both palettes from main.css', () => {
    expect(Object.keys(light).length).toBeGreaterThan(40)
    expect(dark['c-bg']).not.toBe(light['c-bg'])
    expect(dark['c-ink']).not.toBe(light['c-ink'])
    expect(contrast(parseColor('#000'), parseColor('#fff'))).toBeCloseTo(21, 5)
    expect(contrast(parseColor('#777'), parseColor('#fff'))).toBeCloseTo(4.48, 2)
  })

  for (const [theme, tokens] of Object.entries(THEMES)) {
    it.each(PAIRS)(`${theme}: --c-%s on --c-%s ≥ %s (%s)`, (fg, bg, min) => {
      const b = color(tokens, `c-${bg}`)
      const f = color(tokens, `c-${fg}`, b)
      expect(contrast(f, b)).toBeGreaterThanOrEqual(min)
    })
  }

  it('the dark theme is really dark (not just a few swapped colours)', () => {
    expect(luminance(color(dark, 'c-bg'))).toBeLessThan(0.03)
    expect(luminance(color(dark, 'c-card'))).toBeLessThan(0.05)
    expect(luminance(color(dark, 'c-ink'))).toBeGreaterThan(0.8)
    expect(dark['c-primary-soft']).not.toBe(light['c-primary-soft'])
    expect(mainCss).toMatch(/:root\[data-theme='dark'\] \{[^}]*color-scheme: dark;/)
  })
})

// ---------------------------------------------------------------- world map colours
function worldBlock(themeName: string, isDark: boolean): Record<string, string> {
  const re = isDark
    ? new RegExp(`:root\\[data-theme='dark'\\] \\.theme-${themeName} \\{([^}]*)\\}`)
    : new RegExp(`\\n\\.theme-${themeName} \\{([^}]*)\\}`)
  const m = learnView.match(re)
  if (!m) throw new Error(`no ${isDark ? 'dark ' : ''}block for ${themeName}`)
  const out: Record<string, string> = {}
  for (const d of m[1].matchAll(/--([\w-]+):\s*([^;]+);/g)) out[d[1]] = d[2].trim()
  return out
}

describe('world map colours: AA in both themes', () => {
  const NAMES = ['violet', 'teal', 'orange', 'pink', 'green', 'blue', 'plum', 'ochre', 'crimson', 'cyan', 'indigo', 'magenta', 'navy', 'copper', 'olive', 'slate']
  for (const isDark of [false, true]) {
    const tokens = isDark ? dark : light
    it.each(NAMES)(`${isDark ? 'dark' : 'light'} %s: node numbers, kicker and lesson icon`, (name) => {
      const w = worldBlock(name, isDark)
      const card = color(tokens, 'c-card')
      // node number: white, 1.8rem bold = large text
      expect(contrast(parseColor('#ffffff'), parseColor(w['w-node']))).toBeGreaterThanOrEqual(LARGE)
      // "World n" kicker on the soft header and the card
      expect(contrast(parseColor(w['w-dark']), parseColor(w['w-soft']))).toBeGreaterThanOrEqual(TEXT)
      expect(contrast(parseColor(w['w-dark']), card)).toBeGreaterThanOrEqual(TEXT)
    })
  }
})
