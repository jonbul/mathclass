<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { ReviewQuestion } from '@/api/types'
import ReviewItems from './ReviewItems.vue'

/** "Review your mistakes" on the results of a practice, an exam or a daily. `empty`: what to say when there are none. */
defineProps<{ items: ReviewQuestion[]; loading: boolean }>()
defineSlots<{ empty?: () => unknown; default?: () => unknown }>()
const { t } = useI18n()
</script>

<template>
  <section class="review" aria-labelledby="review-title">
    <h2 id="review-title" class="review-title">{{ t('review.title') }}</h2>
    <div v-if="loading && !items.length" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <slot v-else-if="!items.length && $slots.empty" name="empty" />
    <ReviewItems v-else :items="items" />
    <slot />
  </section>
</template>

<style scoped>
.review {
  margin: 0.5rem 0 1rem;
  text-align: left;
}
.review-title {
  text-align: center;
  font-size: 1.35rem;
  margin: 0 0 0.75rem;
}
.review .review-list {
  margin-bottom: 0.75rem;
}
</style>
