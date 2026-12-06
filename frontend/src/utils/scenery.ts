import { MAP, nodeX, nodeY, pathHeight, segmentAtY, type MapScene } from './worlds'

/**
 * Layout of the decorative scenery behind a world's path (cycle 9). Pure and deterministic, so the
 * map looks the same on every visit and the SVG stays small: a few motifs per path step, placed in
 * the gutters beside the 300px path column. Coordinates are in the 600px-wide scene space (the
 * path column is its middle third, see MAP.SCENE_W).
 */
export interface Decor {
  kind: string
  x: number
  y: number
  /** Small variant number (e.g. how many counting stones, tree grid size). */
  v: number
  /** Mirror horizontally. */
  flip: boolean
}

/** A horizontal river (river scene) and the bridge where the path crosses it. */
export interface River {
  y: number
  /** River half-height. */
  h: number
  d: string
  bridge: { x: number; y: number; angle: number }
}

export interface SceneLayout {
  width: number
  height: number
  /** Node pads (scene space). */
  pads: { x: number; y: number }[]
  decor: Decor[]
  /** Night-only sparkles (fireflies, stars, lit windows…). */
  night: { x: number; y: number; v: number }[]
  rivers: River[]
  /** Sea level (mountain scene), else null. */
  seaY: number | null
}

const SHIFT = (MAP.SCENE_W - MAP.COL_W) / 2

/** Motifs per scene, cycled through the gutter slots. */
export const MOTIFS: Record<MapScene, string[]> = {
  meadow: ['stones', 'flower', 'tuft', 'bush', 'stones', 'mushroom', 'flower', 'tuft'],
  river: ['reeds', 'rock', 'tuft', 'reeds', 'duck', 'rock'],
  orchard: ['trees', 'field', 'fence', 'trees', 'basket', 'field'],
  bakery: ['house', 'pizza', 'cake', 'house', 'tart', 'bunting'],
  market: ['stall', 'scale', 'crate', 'tag', 'stall', 'lantern'],
  mountain: ['peak', 'cloud', 'bird', 'peak'],
  generic: ['hill', 'spark', 'cloud', 'spark'],
}
/** Below sea level (mountain scene). */
export const DEEP_MOTIFS = ['fish', 'weed', 'bubbles', 'coral', 'fish', 'jelly']

/** Tiny deterministic hash → [0, 1). */
function rand(n: number): number {
  const x = Math.sin(n * 12.9898 + 78.233) * 43758.5453
  return x - Math.floor(x)
}

/** Wavy band path from x=0 to x=width around `y` (half-height `h`). */
export function riverPath(y: number, h: number, width: number, seed: number): string {
  const a = 4 + rand(seed) * 4
  const top = `M 0 ${y - h} C ${width * 0.25} ${y - h - a}, ${width * 0.5} ${y - h + a}, ${width * 0.75} ${y - h} S ${width} ${y - h - a}, ${width} ${y - h}`
  const bottom = `L ${width} ${y + h} C ${width * 0.75} ${y + h + a}, ${width * 0.5} ${y + h - a}, ${width * 0.25} ${y + h} S 0 ${y + h + a}, 0 ${y + h} Z`
  return `${top} ${bottom}`
}

export function sceneLayout(scene: MapScene, count: number): SceneLayout {
  const n = Math.max(0, count)
  const height = pathHeight(Math.max(1, n))
  const width = MAP.SCENE_W
  const pads = Array.from({ length: n }, (_, i) => ({ x: nodeX(i) + SHIFT, y: nodeY(i) + 34 }))
  const seaY = scene === 'mountain' ? Math.round(height * 0.46) : null
  const motifs = MOTIFS[scene] ?? MOTIFS.generic

  const decor: Decor[] = []
  const night: SceneLayout['night'] = []
  let k = 0
  for (let i = 0; i < n; i++) {
    const y = nodeY(i)
    const odd = i % 2 === 1
    // Two gutter slots per step (always visible on a phone), two far slots (wide cards only).
    const slots = [
      { x: 168 + (rand(i * 7 + 1) - 0.5) * 24, y: y + (odd ? 46 : -6) },
      { x: 432 + (rand(i * 7 + 2) - 0.5) * 24, y: y + (odd ? -6 : 46) },
      { x: 66 + rand(i * 7 + 3) * 30, y: y + 20 + rand(i * 7 + 4) * 40 },
      { x: 534 - rand(i * 7 + 5) * 30, y: y - 10 + rand(i * 7 + 6) * 40 },
    ]
    for (const s of slots) {
      const deep = seaY != null && s.y > seaY + 30
      const list = deep ? DEEP_MOTIFS : motifs
      // Mountains only above the sea; keep the slot free right at the waterline.
      if (seaY != null && Math.abs(s.y - seaY) <= 30) {
        k++
        continue
      }
      const kind = list[(k + i) % list.length]
      decor.push({ kind, x: Math.round(s.x), y: Math.round(s.y), v: k % 5, flip: rand(k + 11) > 0.5 })
      k++
    }
    night.push({ x: Math.round(130 + rand(i * 5 + 9) * 90), y: Math.round(y - 30 + rand(i * 3 + 2) * 60), v: i % 3 })
    night.push({ x: Math.round(390 + rand(i * 5 + 4) * 90), y: Math.round(y + 10 + rand(i * 3 + 8) * 60), v: (i + 1) % 3 })
  }

  const rivers: River[] =
    scene === 'river'
      ? Array.from({ length: Math.max(0, n - 1) }, (_, i) => {
          // Between the label of node i and node i+1; alternate wide river / narrow stream.
          const ry = nodeY(i) + 106
          const h = i % 2 === 0 ? 17 : 12
          const p = segmentAtY(i, ry)
          return { y: ry, h, d: riverPath(ry, h, width, i + 1), bridge: { x: Math.round(p.x + SHIFT), y: ry, angle: Math.round(p.angle) } }
        })
      : []

  return { width, height, pads, decor, night, rivers, seaY }
}

/** SVG path of one pizza slice (`k` of `of`) of radius r, centred at 0,0. */
export function slicePath(k: number, of: number, r: number): string {
  const a0 = (k / of) * Math.PI * 2 - Math.PI / 2
  const a1 = ((k + 1) / of) * Math.PI * 2 - Math.PI / 2
  const p = (a: number) => `${(Math.cos(a) * r).toFixed(1)} ${(Math.sin(a) * r).toFixed(1)}`
  return `M 0 0 L ${p(a0)} A ${r} ${r} 0 0 1 ${p(a1)} Z`
}
