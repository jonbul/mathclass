// Renders the Android launcher icons from android-assets/*.svg (original artwork, no external assets).
//
//   npm install --no-save --prefix /tmp/resvg @resvg/resvg-js@2
//   RESVG_DIR=/tmp/resvg node scripts/android-icons.mjs
//
// Writes mipmap-*/ic_launcher.png, ic_launcher_round.png (legacy, pre-Android 8) and
// ic_launcher_foreground.png (adaptive icon foreground; the background is the theme colour).
import { readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const req = createRequire(process.env.RESVG_DIR ? join(process.env.RESVG_DIR, 'noop.js') : import.meta.url)
const { Resvg } = req('@resvg/resvg-js')

const res = join(root, 'android/app/src/main/res')
const icon = readFileSync(join(root, 'android-assets/icon.svg'), 'utf8')
const fg = readFileSync(join(root, 'android-assets/icon-foreground.svg'), 'utf8')
// Round legacy icon: the same art clipped to a circle.
const round = icon
  .replace('<rect width="512" height="512" rx="112" fill="url(#bg)" />', '<circle cx="256" cy="256" r="256" fill="url(#bg)" />')

const densities = { mdpi: 1, hdpi: 1.5, xhdpi: 2, xxhdpi: 3, xxxhdpi: 4 }

function png(svg, size) {
  return new Resvg(svg, { fitTo: { mode: 'width', value: size } }).render().asPng()
}

for (const [d, k] of Object.entries(densities)) {
  const dir = join(res, `mipmap-${d}`)
  writeFileSync(join(dir, 'ic_launcher.png'), png(icon, 48 * k))
  writeFileSync(join(dir, 'ic_launcher_round.png'), png(round, 48 * k))
  writeFileSync(join(dir, 'ic_launcher_foreground.png'), png(fg, 108 * k))
}
// A large preview for the README / store listing.
writeFileSync(join(root, 'android-assets/icon-512.png'), png(icon, 512))
console.log('icons written')
