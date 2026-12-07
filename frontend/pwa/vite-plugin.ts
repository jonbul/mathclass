import { createHash } from 'node:crypto'
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { join, relative, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import type { Plugin } from 'vite'

/**
 * Build-time part of the service worker (cycle 18). On `vite build` it:
 *  - copies the web offline page (pwa/offline.*) and the kill switch (pwa/sw-kill.js) into dist/;
 *  - writes dist/sw.js from pwa/sw.js with this build's version and its hashed /assets/ files.
 * With `kill: true` (env MC_SW_KILL=1) dist/sw.js is the kill switch instead.
 */
export const BUILD_MARKER = "/*@MC_BUILD@*/ { version: 'dev', assets: [] }"
/** Unhashed files the worker precaches (must match STATIC_FILES in pwa/sw.js; a test checks it). */
export const STATIC_FILES = ['/index.html', '/offline.html', '/offline.css', '/offline.js', '/icons/icon-192.png', '/favicon.svg', '/theme-init.js']
const COPIED = ['offline.html', 'offline.css', 'offline.js', 'sw-kill.js']

export type SwBuild = { version: string; assets: string[] }

/** Hashed build files to precache: everything under /assets/ except source maps, sorted. */
export function precacheAssets(files: string[]): string[] {
  return files
    .map((f) => '/' + f.replace(/\\/g, '/').replace(/^\/+/, ''))
    .filter((f) => f.startsWith('/assets/') && !f.endsWith('.map'))
    .sort()
}

/** Version = hash of the worker source and every precached file's path + content. */
export function buildVersion(template: string, entries: [path: string, content: Uint8Array | string][]): string {
  const h = createHash('sha256').update(template)
  for (const [p, c] of [...entries].sort((a, b) => (a[0] < b[0] ? -1 : 1))) h.update('\0' + p + '\0').update(c)
  return h.digest('hex').slice(0, 12)
}

export function renderSw(template: string, build: SwBuild): string {
  if (!template.includes(BUILD_MARKER)) throw new Error('pwa/sw.js: build marker not found')
  return template.replace(BUILD_MARKER, JSON.stringify(build))
}

function listFiles(dir: string): string[] {
  const out: string[] = []
  const walk = (d: string) => {
    for (const f of readdirSync(d)) {
      const p = join(d, f)
      if (statSync(p).isDirectory()) walk(p)
      else out.push(relative(dir, p))
    }
  }
  walk(dir)
  return out
}

export function pwaPlugin(opts: { kill?: boolean } = {}): Plugin {
  const src = fileURLToPath(new URL('.', import.meta.url))
  let outDir = ''
  return {
    name: 'mathclass-pwa',
    apply: 'build',
    configResolved(c) {
      outDir = resolve(c.root, c.build.outDir)
    },
    generateBundle() {
      for (const f of COPIED) this.emitFile({ type: 'asset', fileName: f, source: readFileSync(join(src, f)) })
    },
    closeBundle() {
      if (!outDir || !existsSync(join(outDir, 'index.html'))) return
      const template = readFileSync(join(src, 'sw.js'), 'utf8')
      if (opts.kill) {
        writeFileSync(join(outDir, 'sw.js'), readFileSync(join(src, 'sw-kill.js')))
        return
      }
      const assets = precacheAssets(listFiles(outDir))
      const entries = [...STATIC_FILES, ...assets].map((p): [string, Buffer] => {
        const file = join(outDir, p.slice(1))
        if (!existsSync(file)) throw new Error(`service worker: precached file missing from the build: ${p}`)
        return [p, readFileSync(file)]
      })
      writeFileSync(join(outDir, 'sw.js'), renderSw(template, { version: buildVersion(template, entries), assets }))
    },
  }
}
