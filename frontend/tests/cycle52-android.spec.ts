/// Cycle 52: what lets Android open /live/ links in the app — manifest, assetlinks.json, nginx and the service worker.
import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import manifest from '../android/app/src/main/AndroidManifest.xml?raw'
import liveLink from '../android/app/src/main/java/net/ddns/jonbul/mathclass/LiveLink.java?raw'
import gradle from '../android/app/build.gradle?raw'
import nginx from '../nginx.conf?raw'
import sw from '../pwa/sw.js?raw'
import capacitor from '../capacitor.config.json'
import { CODE_ALPHABET } from '@/utils/classroom'

const PATH = '/.well-known/assetlinks.json'

describe('Android App Links', () => {
  it('the manifest takes only https://mathclass.jaes.app/live/…, verified', () => {
    const doc = new DOMParser().parseFromString(manifest, 'application/xml')
    const filters = [...doc.getElementsByTagName('intent-filter')].filter((f) => f.getElementsByTagName('data').length)
    expect(filters).toHaveLength(1)
    const f = filters[0]
    expect(f.getAttribute('android:autoVerify')).toBe('true')
    const names = (tag: string) => [...f.getElementsByTagName(tag)].map((x) => x.getAttribute('android:name'))
    expect(names('action')).toEqual(['android.intent.action.VIEW'])
    expect(names('category')).toEqual(['android.intent.category.DEFAULT', 'android.intent.category.BROWSABLE'])
    const data = [...f.getElementsByTagName('data')].flatMap((d) => [...d.attributes].map((a) => `${a.name}=${a.value}`))
    expect(data.sort()).toEqual(['android:host=mathclass.jaes.app', 'android:pathPrefix=/live/', 'android:scheme=https'])
    expect((f.parentNode as Element).getAttribute('android:launchMode')).toBe('singleTask')
  })
  it('the app and the site agree on the address and the code', () => {
    expect(liveLink).toContain(`ORIGIN = "${capacitor.server.url}"`)
    const letters = /\/live\/\(\[([^\]]+)\]\{6\}\)/.exec(liveLink)![1]
    const one = new RegExp(`^[${letters}]$`)
    const accepted = [...'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'].filter((c) => one.test(c)).join('')
    expect([...accepted].sort()).toEqual([...CODE_ALPHABET].sort())
  })
  it('assetlinks.json names this app and one certificate', () => {
    const [entry, ...more] = JSON.parse(readFileSync(`public${PATH}`, 'utf8'))
    expect(more).toEqual([])
    expect(entry.relation).toEqual(['delegate_permission/common.handle_all_urls'])
    expect(entry.target.namespace).toBe('android_app')
    expect(gradle).toContain(`applicationId "${entry.target.package_name}"`)
    expect(entry.target.sha256_cert_fingerprints).toHaveLength(1)
    expect(entry.target.sha256_cert_fingerprints[0]).toMatch(/^([0-9A-F]{2}:){31}[0-9A-F]{2}$/)
  })
  it('nginx serves the file itself, never the app, and the service worker leaves it alone', () => {
    const start = nginx.indexOf(`location = ${PATH} {`)
    expect(start).toBeGreaterThan(0)
    const block = nginx.slice(start, nginx.indexOf('}', start))
    expect(block).toContain('try_files $uri =404;')
    expect(block).not.toMatch(/return 30|index\.html;/)
    expect(sw).toMatch(new RegExp(`BYPASS_PATHS = \\[[^\\]]*'${PATH.replace(/\./g, '\\.')}'`))
  })
})
