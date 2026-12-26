import { useCurriculumStore } from '@/stores/curriculum'
import { negativesPossible } from '@/utils/answer'
import { useL10n } from './useL10n'

/** Names of a room's topics, from the curriculum the player already has. */
export function useLiveTopics() {
  const curriculum = useCurriculumStore()
  const { l } = useL10n()
  void curriculum.load()
  const topicName = (id: number) => {
    const f = curriculum.findSkill(id)
    return f ? l(f.skill.title) : ''
  }
  /**
   * A live question does not say its topic: offer the minus key when any of the room's topics can
   * have negative answers (and while the curriculum is not here).
   */
  const negatives = (skillIds: number[], expression: string) =>
    skillIds.some((id) => {
      const f = curriculum.findSkill(id)
      return !f || negativesPossible(f.world.key, expression, f.skill.key)
    })
  /** Only a room with one topic knows the question's. */
  const onlySkillKey = (skillIds: number[]) => (skillIds.length === 1 ? curriculum.findSkill(skillIds[0])?.skill.key : undefined)
  return { curriculum, topicName, negatives, onlySkillKey }
}
