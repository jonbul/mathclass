/** Visual identity of each world on the map: a colour theme (CSS class) and a badge symbol. */
export interface WorldTheme {
  /** CSS class suffix: `.world.theme-<name>` sets --w-main / --w-soft / --w-dark. */
  name: string
  /** Short symbol shown in the world badge (decorative, aria-hidden). */
  icon: string
}

export const WORLD_THEMES: WorldTheme[] = [
  { name: 'violet', icon: '123' },
  { name: 'teal', icon: '+−' },
  { name: 'orange', icon: '×÷' },
  { name: 'pink', icon: '½' },
  { name: 'green', icon: '%' },
  { name: 'blue', icon: '±' },
]

const BY_KEY: Record<string, number> = {
  numbers: 0,
  addition_subtraction: 1,
  multiplication_division: 2,
  fractions_decimals: 3,
  percent_ratio: 4,
  integers_powers: 5,
}

/** Theme for a world: by its key, or by its position for worlds this build doesn't know yet. */
export function worldTheme(key: string, index: number): WorldTheme {
  const i = BY_KEY[key] ?? index
  return WORLD_THEMES[((i % WORLD_THEMES.length) + WORLD_THEMES.length) % WORLD_THEMES.length]
}
