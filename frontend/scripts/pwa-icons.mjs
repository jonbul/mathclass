// Renders the web app (PWA) icons into public/icons/ from android-assets/icon.svg — the same original
// artwork as the Android launcher icon (no external assets). The PNGs are committed, so the Docker
// build (which does not see android-assets/) needs no native renderer.
//
//   npm install --no-save --prefix /tmp/resvg @resvg/resvg-js@2
//   RESVG_DIR=/tmp/resvg node scripts/pwa-icons.mjs
//
// icon-192/512:        the rounded-square icon on a transparent background (purpose "any").
// maskable-192/512:    full-bleed gradient, art shrunk to stay inside the 80% safe circle (purpose "maskable").
// apple-touch-icon:    180px full-bleed (iOS rounds the corners itself).
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const req = createRequire(process.env.RESVG_DIR ? join(process.env.RESVG_DIR, 'noop.js') : import.meta.url)
const { Resvg } = req('@resvg/resvg-js')

const icon = readFileSync(join(root, 'android-assets/icon.svg'), 'utf8')
const square = icon.replace('<rect width="512" height="512" rx="112" fill="url(#bg)" />', '<rect width="512" height="512" fill="url(#bg)" />')
// The sparkle reaches ~37.5 units from the centre: × 5.0 = 188px < 204.8px (0.4 × 512) safe radius.
const maskable = square.replace('scale(5.4)', 'scale(5.0)')
if (square === icon || maskable === square) throw new Error('icon.svg changed: update the replacements in pwa-icons.mjs')

const out = join(root, 'public/icons')
mkdirSync(out, { recursive: true })
const png = (svg, size) => new Resvg(svg, { fitTo: { mode: 'width', value: size } }).render().asPng()

writeFileSync(join(out, 'icon-192.png'), png(icon, 192))
writeFileSync(join(out, 'icon-512.png'), png(icon, 512))
writeFileSync(join(out, 'maskable-192.png'), png(maskable, 192))
writeFileSync(join(out, 'maskable-512.png'), png(maskable, 512))
writeFileSync(join(out, 'apple-touch-icon.png'), png(maskable, 180))
console.log('pwa icons written')
