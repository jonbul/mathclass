/** level = floor(sqrt(xp / 100)) + 1  (docs/API.md) */
export function levelForXp(xp: number): number {
  return Math.floor(Math.sqrt(Math.max(0, xp) / 100)) + 1
}

/** Minimum XP needed to reach `level`. */
export function xpForLevel(level: number): number {
  const l = Math.max(1, level) - 1
  return 100 * l * l
}

/** Progress (0..1) from the current level threshold to the next one. */
export function levelProgress(xp: number): { level: number; from: number; to: number; ratio: number; remaining: number } {
  const level = levelForXp(xp)
  const from = xpForLevel(level)
  const to = xpForLevel(level + 1)
  const ratio = to > from ? Math.min(1, Math.max(0, (xp - from) / (to - from))) : 0
  return { level, from, to, ratio, remaining: Math.max(0, to - xp) }
}

/** XP for one correct answer (docs/API.md): 10, or 2 when replaying a skill that already had 3 stars. */
export const XP_PER_CORRECT = 10
export const XP_PER_CORRECT_MASTERED = 2
export function xpPerCorrect(starsBeforeSession: number): number {
  return starsBeforeSession >= 3 ? XP_PER_CORRECT_MASTERED : XP_PER_CORRECT
}
