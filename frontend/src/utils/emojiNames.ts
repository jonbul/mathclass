import type { L10n, Locale } from '@/api/types'
import { pickL10n } from '@/utils/l10n'

/**
 * Names of the emoji the generators use as chart categories, bag counters and spinner labels
 * (the same table as backend `generators/world12.rs` `name_of`). On a black-and-white printout a
 * colour is lost (🔴 / 🟦 / 💚 …), so worksheets (cycle 38) print a small key with these names.
 */
const T = (en: string, es: string, eu: string, ca: string, gl: string): L10n => ({ en, es, eu, ca, gl })
export const EMOJI_NAMES: Record<string, L10n> = {
  '🍎': T('apple', 'manzana', 'sagarra', 'poma', 'mazá'),
  '🍌': T('banana', 'plátano', 'banana', 'plàtan', 'plátano'),
  '🍇': T('grapes', 'uvas', 'mahatsa', 'raïm', 'uvas'),
  '🍓': T('strawberry', 'fresa', 'marrubia', 'maduixa', 'amorodo'),
  '🍊': T('orange', 'naranja', 'laranja', 'taronja', 'laranxa'),
  '🍐': T('pear', 'pera', 'udarea', 'pera', 'pera'),
  '🐱': T('cat', 'gato', 'katua', 'gat', 'gato'),
  '🐶': T('dog', 'perro', 'txakurra', 'gos', 'can'),
  '🐰': T('rabbit', 'conejo', 'untxia', 'conill', 'coello'),
  '🐟': T('fish', 'pez', 'arraina', 'peix', 'peixe'),
  '🐦': T('bird', 'pájaro', 'txoria', 'ocell', 'paxaro'),
  '🚲': T('bike', 'bicicleta', 'bizikleta', 'bicicleta', 'bicicleta'),
  '🚌': T('bus', 'autobús', 'autobusa', 'autobús', 'autobús'),
  '🚗': T('car', 'coche', 'autoa', 'cotxe', 'coche'),
  '🚶': T('on foot', 'a pie', 'oinez', 'a peu', 'a pé'),
  '🛴': T('scooter', 'patinete', 'patinetea', 'patinet', 'patinete'),
  '🔴': T('red circle', 'círculo rojo', 'borobil gorria', 'cercle roig', 'círculo vermello'),
  '🟢': T('green circle', 'círculo verde', 'borobil berdea', 'cercle verd', 'círculo verde'),
  '🟦': T('blue square', 'cuadrado azul', 'lauki urdina', 'quadrat blau', 'cadrado azul'),
  '⭐': T('star', 'estrella', 'izarra', 'estrella', 'estrela'),
  '💚': T('green heart', 'corazón verde', 'bihotz berdea', 'cor verd', 'corazón verde'),
  '🔶': T('orange diamond', 'rombo naranja', 'erronbo laranja', 'rombe taronja', 'rombo laranxa'),
  '🎲': T('die', 'dado', 'dadoa', 'dau', 'dado'),
  '🪙': T('coin', 'moneda', 'txanpona', 'moneda', 'moeda'),
}

/** Every emoji of the table that occurs in `texts`, in order of first appearance. */
export function emojiIn(texts: (string | null | undefined)[]): string[] {
  const found: { e: string; at: number }[] = []
  const all = texts.filter(Boolean).join('\n')
  for (const e of Object.keys(EMOJI_NAMES)) {
    const at = all.indexOf(e)
    if (at >= 0) found.push({ e, at })
  }
  return found.sort((a, b) => a.at - b.at).map((f) => f.e)
}

/** `[{ emoji, name }]` in `locale` for the emoji in `texts` (`extra` names win, e.g. a figure's own). */
export function emojiKey(texts: (string | null | undefined)[], locale: Locale, extra: Record<string, Partial<L10n>> = {}) {
  return emojiIn(texts).map((e) => ({ emoji: e, name: pickL10n(extra[e] ?? EMOJI_NAMES[e], locale) }))
}
