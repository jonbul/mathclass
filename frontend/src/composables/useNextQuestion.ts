import { useI18n } from 'vue-i18n'
import type { Question } from '@/api/types'
import { instructionKey, interactiveKind } from '@/utils/interactive'
import { announce, questionAnnouncement } from './useAnnouncer'
import { useL10n } from './useL10n'

/**
 * "Question 4 of 10…" for screen readers after Next. Typed questions put focus in the answer box:
 * the announcement also reads the question; interactive ones (focus on the question) add how to answer.
 */
export function useNextQuestion() {
  const { t } = useI18n()
  const { l, locale } = useL10n()
  return (q: Question | null, n: number, total: number) =>
    announce(
      questionAnnouncement(
        (k, p) => t(k, p ?? {}),
        n,
        total,
        q && interactiveKind(q)
          ? { locale: locale.value, instruction: t(instructionKey(q)!) }
          : q && q.kind !== 'choice'
            ? { prompt: l(q.prompt), expression: q.expression, locale: locale.value }
            : null,
      ),
    )
}
