import { ref } from 'vue'
import type { Question, ReviewQuestion } from '@/api/types'
import { enrichReview } from '@/utils/interactive'

/** The review after a session. While it loads, or if it fails or comes empty, `review` stays null: show the answers kept on this screen. */
export function useReview(fetch: (id: string) => Promise<{ questions: ReviewQuestion[] }>, asked: () => Question[] | undefined) {
  const review = ref<ReviewQuestion[] | null>(null)
  const reviewLoading = ref(false)
  async function loadReview(id: string) {
    reviewLoading.value = true
    try {
      const r = await fetch(id)
      if (r.questions.length) review.value = enrichReview(r.questions, asked() ?? [])
    } catch {
      /* the answers given on this device are shown instead */
    } finally {
      reviewLoading.value = false
    }
  }
  return { review, reviewLoading, loadReview }
}
