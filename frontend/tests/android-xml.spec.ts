import { describe, expect, it } from 'vitest'

/**
 * Guards the Android shell's XML (manifest, res/**) against mistakes that only show up in CI's
 * Gradle build (`:app:packageReleaseResources`), e.g. "--" inside a comment, which XML forbids.
 */
const files = import.meta.glob('../android/app/src/main/**/*.xml', {
  query: '?raw',
  import: 'default',
  eager: true,
}) as Record<string, string>

/** Problems of one XML document (empty = fine). */
export function xmlProblems(src: string): string[] {
  const problems: string[] = []
  // Comments: no "--" inside, and must not end with "-" ("--->").
  for (const m of src.matchAll(/<!--([\s\S]*?)-->/g)) {
    if (m[1].includes('--') || m[1].endsWith('-')) {
      const line = src.slice(0, m.index).split('\n').length
      problems.push(`line ${line}: "--" is not permitted within comments`)
    }
  }
  if (/<!--(?![\s\S]*?-->)/.test(src)) problems.push('unterminated comment')
  if (!/^(﻿)?<\?xml[^>]*\?>/.test(src) && !/^\s*</.test(src)) problems.push('does not start with markup')
  if (/^\s+<\?xml/.test(src)) problems.push('whitespace before the XML declaration')
  const doc = new DOMParser().parseFromString(src, 'application/xml')
  const err = doc.getElementsByTagName('parsererror')[0]
  if (err) problems.push(`not well-formed: ${err.textContent?.trim().slice(0, 200)}`)
  return problems
}

describe('Android XML resources', () => {
  const required = [
    '../android/app/src/main/AndroidManifest.xml',
    '../android/app/src/main/res/values/colors.xml',
    '../android/app/src/main/res/values/styles.xml',
    '../android/app/src/main/res/values/strings.xml',
    '../android/app/src/main/res/drawable/splash.xml',
    '../android/app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml',
  ]

  it('finds the committed XML files', () => {
    for (const f of required) expect(Object.keys(files), f).toContain(f)
  })

  it.each(Object.keys(files).sort())('%s is well-formed and has no "--" in comments', (path) => {
    expect(xmlProblems(files[path])).toEqual([])
  })

  it('the checker catches the bug that broke the first CI run, and other malformed XML', () => {
    const bad = '<?xml version="1.0" encoding="utf-8"?>\n<resources>\n    <!-- (main.css: --c-primary) -->\n</resources>\n'
    expect(xmlProblems(bad)[0]).toMatch(/line 3: "--" is not permitted/)
    expect(xmlProblems('<resources><!-- ends badly ---></resources>')).not.toEqual([])
    expect(xmlProblems('<resources><color name="a">#fff</resources>')).not.toEqual([])
    expect(xmlProblems('<resources><!-- never closed </resources>')).not.toEqual([])
    expect(xmlProblems('<a x="1" x="2"/>')).not.toEqual([])
    expect(xmlProblems('<?xml version="1.0"?>\n<resources><!-- fine - single dashes ok --></resources>')).toEqual([])
  })
})
