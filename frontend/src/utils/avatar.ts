import type { AvatarSpec } from '@/api/types'
import {
  ACCESSORIES,
  BACKGROUNDS,
  BODY,
  EYES,
  FRAMES,
  HAIR,
  HAIR_COLORS,
  HEAD,
  MOUTHS,
  SKIN_TONES,
  PLANET_WORLDS,
  planetBackground,
  type BackgroundArt,
  type Shape,
} from './avatarArt'

/** Size presets in CSS pixels. */
export const AVATAR_SIZES = { xs: 24, sm: 32, md: 44, lg: 72, xl: 120, xxl: 160 } as const
export type AvatarSize = keyof typeof AVATAR_SIZES

/** The avatar's slots, in the order the editor shows them. */
export const AVATAR_SLOTS = ['face', 'hair', 'hair_color', 'eyes', 'mouth', 'accessory', 'background', 'frame'] as const
export type AvatarSlot = (typeof AVATAR_SLOTS)[number]

/** Every part the renderer can draw, per slot (the server's catalogue may hold fewer). */
export const ART_PARTS: Record<AvatarSlot, string[]> = {
  face: Object.keys(SKIN_TONES),
  hair: Object.keys(HAIR),
  hair_color: Object.keys(HAIR_COLORS),
  eyes: Object.keys(EYES),
  mouth: Object.keys(MOUTHS),
  accessory: Object.keys(ACCESSORIES),
  background: [...Object.keys(BACKGROUNDS), ...PLANET_WORLDS.map((w) => `planet_${w}`)],
  frame: Object.keys(FRAMES),
}

const PLANET_RE = /^planet_([a-z0-9_]{1,40})$/

/** Parts a new face may start with: free ones only (never a locked accessory or a special background). */
const DEFAULT_POOL: Record<AvatarSlot, string[]> = {
  face: ART_PARTS.face,
  hair: ART_PARTS.hair.filter((h) => h !== 'none'),
  hair_color: ART_PARTS.hair_color,
  eyes: ART_PARTS.eyes,
  mouth: ART_PARTS.mouth,
  accessory: ['none'],
  background: Object.keys(BACKGROUNDS),
  frame: ['none'],
}

/** Small, stable string hash (FNV-1a), so the same seed always gives the same default. */
export function hashSeed(seed: string | number): number {
  const s = String(seed)
  let h = 0x811c9dc5
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i)
    h = Math.imul(h, 0x01000193)
  }
  return h >>> 0
}

/**
 * The default avatar for a seed. The server sends every user's avatar (its own deterministic
 * default when the player never chose); this is only the fallback when a payload carries none.
 */
export function defaultAvatar(seed: string | number = ''): AvatarSpec {
  let h = hashSeed(seed)
  const pick = (slot: AvatarSlot) => {
    const pool = DEFAULT_POOL[slot]
    const v = pool[h % pool.length]
    h = Math.imul(h ^ (h >>> 13), 0x5bd1e995) >>> 0
    return v
  }
  return {
    face: pick('face'),
    hair: pick('hair'),
    hair_color: pick('hair_color'),
    eyes: pick('eyes'),
    mouth: pick('mouth'),
    accessory: pick('accessory'),
    background: pick('background'),
    frame: pick('frame'),
  }
}

/** Can the renderer draw this part? */
export function hasArt(slot: AvatarSlot, id: string): boolean {
  if (slot === 'background' && PLANET_RE.test(id)) return true
  return ART_PARTS[slot].includes(id)
}

/** A complete, drawable avatar: missing or unknown parts fall back to the seed's default. */
export function resolveAvatar(a: Partial<AvatarSpec> | null | undefined, seed: string | number = ''): AvatarSpec {
  const d = defaultAvatar(seed)
  if (!a || typeof a !== 'object') return d
  const out = { ...d }
  for (const slot of AVATAR_SLOTS) {
    const v = a[slot]
    // a part this client cannot draw (a newer server): the category's first part (docs/API.md)
    if (typeof v === 'string') out[slot] = hasArt(slot, v) ? v : ART_PARTS[slot][0]
  }
  return out
}

function background(id: string): BackgroundArt {
  const m = PLANET_RE.exec(id)
  if (m) return planetBackground(m[1])
  return BACKGROUNDS[id] ?? BACKGROUNDS.sky
}

/** Swap the colour placeholders of a list of shapes. */
function paint(shapes: Shape[], colors: Record<string, string>): Shape[] {
  return shapes.map((s) => {
    const attrs: Record<string, string | number> = {}
    for (const [k, v] of Object.entries(s.attrs)) attrs[k] = typeof v === 'string' && v in colors ? colors[v] : v
    return { tag: s.tag, attrs }
  })
}

/** The avatar as layers of shapes, back to front: `clipped` inside the round background, `over` on top. */
export function avatarLayers(a: AvatarSpec): { clipped: Shape[]; over: Shape[] } {
  const bg = background(a.background)
  const [skin, skinShade] = SKIN_TONES[a.face] ?? SKIN_TONES.tone_2
  const [hair, hairShade] = HAIR_COLORS[a.hair_color] ?? HAIR_COLORS.brown
  const colors = { SKIN: skin, SKIN_SHADE: skinShade, HAIR: hair, HAIR_SHADE: hairShade, BG: bg.color, BG_SOFT: bg.soft, SHIRT: bg.shirt }
  const h = HAIR[a.hair] ?? HAIR.short
  const acc = ACCESSORIES[a.accessory] ?? ACCESSORIES.none
  const clipped: Shape[] = [
    { tag: 'rect', attrs: { x: 0, y: 0, width: 120, height: 120, fill: bg.color } },
    ...(bg.pattern ?? []),
    ...(acc.back ?? []),
    ...h.back,
    ...BODY,
    ...HEAD,
    ...EYES[a.eyes] ?? EYES.round,
    ...MOUTHS[a.mouth] ?? MOUTHS.smile,
    ...h.front,
    ...acc.front,
  ]
  return { clipped: paint(clipped, colors), over: paint(FRAMES[a.frame] ?? [], colors) }
}

/** Two avatars are the same look. */
export function sameAvatar(a: AvatarSpec, b: AvatarSpec): boolean {
  return AVATAR_SLOTS.every((s) => a[s] === b[s])
}

/**
 * Randomise: a random choice in each slot among the given (unlocked) options. `rand` is injectable
 * for tests. Slots with no options keep the current part.
 */
export function randomAvatar(
  options: Partial<Record<AvatarSlot, string[]>>,
  current: AvatarSpec,
  rand: () => number = Math.random,
): AvatarSpec {
  const out = { ...current }
  for (const slot of AVATAR_SLOTS) {
    const list = options[slot] ?? []
    if (list.length) out[slot] = list[Math.floor(rand() * list.length) % list.length]
  }
  return out
}
