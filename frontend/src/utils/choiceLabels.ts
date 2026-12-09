import type { L10n, Locale } from '@/api/types'
import { pickL10n } from '@/utils/l10n'

/**
 * Choice labels (cycle 24, docs/API.md "Choice labels"): a choice question may carry
 * `choice_labels` (L10n, same order as `choices`). The button shows the label in the user's
 * language, but the raw choice string is what is sent and what `correct_answer` / `your_answer`
 * contain — so every place that shows an answer maps it back here. The likelihood keys of
 * `probability_basic` also have the client's own words, for answers shown without the labels
 * (an older review payload).
 */
export const LIKELIHOOD_KEYS = ['impossible', 'unlikely', 'even_chance', 'likely', 'certain'] as const

export interface ChoiceLabelled {
  choices?: string[] | null
  choice_labels?: (Partial<L10n> | null)[] | null
}

type T = (key: string) => string

/** The label to show for the raw choice `raw` (null = show the raw text as maths). */
export function choiceLabel(q: ChoiceLabelled | null | undefined, raw: string | null | undefined, locale: Locale, t?: T): string | null {
  if (raw == null) return null
  const i = q?.choices?.indexOf(raw) ?? -1
  const lab = i >= 0 ? q?.choice_labels?.[i] : null
  if (lab) {
    const s = pickL10n(lab, locale).trim()
    if (s) return s
  }
  if (t && (LIKELIHOOD_KEYS as readonly string[]).includes(raw)) return t(`likelihood.${raw}`)
  return null
}
