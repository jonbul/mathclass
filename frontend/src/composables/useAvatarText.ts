import { useI18n } from 'vue-i18n'
import type { AvatarCondition } from '@/api/types'
import { useCurriculumStore } from '@/stores/curriculum'
import { useL10n } from './useL10n'
import { PLANET_WORLDS } from '@/utils/avatarArt'

/** Names of avatar parts and unlock conditions in the current language (cycle 40). */
export function useAvatarText() {
  const { t, te } = useI18n()
  const { l } = useL10n()
  const curriculum = useCurriculumStore()

  /** A world's title from the curriculum when loaded, else "world <n>" from the catalogue order. */
  function worldName(key: string): string {
    const w = curriculum.data?.worlds.find((x) => x.key === key)
    if (w) return l(w.title)
    const i = PLANET_WORLDS.indexOf(key)
    return t('avatar.worldN', { n: i >= 0 ? i + 1 : '?' })
  }

  function partName(slot: string, id: string): string {
    if (slot === 'background' && id.startsWith('planet_')) return t('avatar.planet', { world: worldName(id.slice(7)) })
    const key = `avatar.parts.${slot}.${id}`
    return te(key, 'en') ? t(key) : id
  }

  function conditionText(c: AvatarCondition | null | undefined): string {
    if (!c) return ''
    const n = typeof c.target === 'number' ? c.target : 0
    switch (c.kind) {
      case 'worlds_completed':
      case 'badges':
        return t(`avatar.conditions.${c.kind}`, { n }, n)
      case 'streak':
      case 'level':
        return t(`avatar.conditions.${c.kind}`, { n })
      case 'world_completed':
        return t('avatar.conditions.world_completed', { world: worldName(c.world_key ?? '') })
      default:
        return t('avatar.conditions.unknown')
    }
  }

  return { partName, conditionText, worldName }
}
