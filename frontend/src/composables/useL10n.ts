import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { L10n, Locale } from '@/api/types'
import { pickL10n } from '@/utils/l10n'

/** Current locale + helper to pick text from API `{en,es,eu}` objects. */
export function useL10n() {
  const { locale } = useI18n()
  const current = computed(() => locale.value as Locale)
  const l = (v: Partial<L10n> | null | undefined) => pickL10n(v, current.value)
  return { locale: current, l }
}
