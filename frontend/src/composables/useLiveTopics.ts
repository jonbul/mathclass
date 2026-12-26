import { watch } from 'vue'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import { useLiveStore } from '@/stores/live'
import { negativesPossible } from '@/utils/answer'
import { useL10n } from './useL10n'

/**
 * Names of a room's topics, from the curriculum the player already has. Without an account there is
 * no curriculum to ask for: the room says its topics (cycle 52).
 */
export function useLiveTopics() {
  const curriculum = useCurriculumStore()
  const auth = useAuthStore()
  const live = useLiveStore()
  const { l } = useL10n()
  watch(
    () => auth.isLoggedIn,
    (on) => {
      if (on) void curriculum.load()
    },
    { immediate: true },
  )
  const find = (id: number) => {
    const s = live.skills?.find((x) => x.id === id)
    if (s) return { title: s.title, key: s.key, world: s.world_key }
    const f = curriculum.findSkill(id)
    return f && { title: f.skill.title, key: f.skill.key, world: f.world.key }
  }
  const topicName = (id: number) => l(find(id)?.title)
  /**
   * A live question does not say its topic: offer the minus key when any of the room's topics can
   * have negative answers (and while the curriculum is not here).
   */
  const negatives = (skillIds: number[], expression: string) =>
    skillIds.some((id) => {
      const f = find(id)
      return !f || negativesPossible(f.world, expression, f.key)
    })
  /** Only a room with one topic knows the question's. */
  const onlySkillKey = (skillIds: number[]) => (skillIds.length === 1 ? find(skillIds[0])?.key : undefined)
  return { curriculum, topicName, negatives, onlySkillKey }
}
