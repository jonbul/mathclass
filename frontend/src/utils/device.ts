/** Media query for touch-first devices (phones/tablets): no keyboard hints, on-screen keypad. */
export const COARSE_POINTER_QUERY = '(pointer: coarse)'

export function isCoarsePointer(): boolean {
  return typeof window !== 'undefined' && typeof window.matchMedia === 'function'
    ? window.matchMedia(COARSE_POINTER_QUERY).matches
    : false
}
