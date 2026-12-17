import { ref } from 'vue'

/**
 * Cosmetics unlocked by the last session finish (cycle 40): the server announces each unlock once
 * (`new_cosmetics`), the app shows one "New look unlocked!" toast for it (CosmeticToast in App.vue).
 */
export const newCosmetics = ref<string[]>([])

/** A finish answered `new_cosmetics`: show the toast (a non-empty list only). */
export function announceCosmetics(ids: unknown) {
  if (!Array.isArray(ids)) return
  const list = ids.filter((x): x is string => typeof x === 'string' && x !== '')
  if (list.length) newCosmetics.value = [...new Set([...newCosmetics.value, ...list])]
}

export function dismissCosmetics() {
  newCosmetics.value = []
}

/** The slot a lockable part id belongs to (ids of lockable parts are unique across slots). */
export function slotOfPart(id: string): 'accessory' | 'background' | 'frame' | null {
  if (id.startsWith('planet_')) return 'background'
  if (id === 'gold') return 'frame'
  if (['headphones', 'crown', 'star_clip', 'glasses', 'sunglasses', 'bow', 'cap', 'flower'].includes(id)) return 'accessory'
  return null
}
