<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import { ApiError } from '@/api/client'
import type { Lesson } from '@/api/types'
import { useCurriculumStore } from '@/stores/curriculum'
import { useLessonsStore } from '@/stores/lessons'
import { useL10n } from '@/composables/useL10n'
import { errorKey } from '@/utils/errors'
import LessonContent from '@/components/LessonContent.vue'

/** `/lesson/:skillId` — opened from the map, from results, or automatically before a first practice (`?auto=1`). */
const props = defineProps<{ skillId: number }>()
const { t } = useI18n()
const { l } = useL10n()
const route = useRoute()
const curriculum = useCurriculumStore()
const lessons = useLessonsStore()

const lesson = ref<Lesson | null>(null)
const loading = ref(true)
const error = ref<unknown>(null)
const auto = computed(() => route.query.auto === '1')
const skillTitle = computed(() => {
  const s = curriculum.findSkill(props.skillId)?.skill
  return s ? l(s.title) : ''
})
const isLocked = computed(() => error.value instanceof ApiError && error.value.code === 'forbidden')
const isMissing = computed(() => error.value instanceof ApiError && error.value.code === 'not_found')

async function load() {
  loading.value = true
  error.value = null
  lesson.value = null
  curriculum.load().catch(() => null)
  try {
    lesson.value = await lessons.load(props.skillId)
    lessons.markSeen(props.skillId)
    loading.value = false
    await nextTick()
    // Move focus to the title so keyboard / screen-reader users start at the top of the lesson.
    document.getElementById('lesson-title')?.focus({ preventScroll: true })
  } catch (e) {
    error.value = e
    // A lesson that fails to load must not block practising (no redirect loop). Locked or unknown
    // skills (403/404) have nothing to practise, so the server isn't told anything.
    if (!isLocked.value && !isMissing.value) lessons.markSeen(props.skillId)
  } finally {
    loading.value = false
  }
}

onMounted(load)
watch(
  () => props.skillId,
  (n, o) => {
    if (n !== o) load()
  },
)
</script>

<template>
  <div class="lesson-page">
    <div v-if="loading" class="loading"><span class="spinner" />{{ t('lesson.loading') }}</div>

    <div v-else-if="error || !lesson" class="card center">
      <p class="big-emoji" aria-hidden="true">{{ isLocked ? '🔒' : '📖' }}</p>
      <h1 class="err-title">{{ (!isMissing && skillTitle) || t('lesson.kicker') }}</h1>
      <p role="alert" class="err-text">
        {{ isLocked ? t('errors.skillLocked') : isMissing ? t('lesson.notFound') : t(errorKey(error)) }}
      </p>
      <div class="row">
        <RouterLink to="/learn" class="btn btn-ghost">{{ t('results.backToMap') }}</RouterLink>
        <button v-if="!isLocked && !isMissing" type="button" class="btn btn-ghost" @click="load">{{ t('common.retry') }}</button>
        <RouterLink v-if="!isLocked && !isMissing" :to="{ name: 'practice', params: { skillId } }" class="btn btn-green">
          {{ t('lesson.practise') }}
        </RouterLink>
      </div>
    </div>

    <LessonContent v-else :lesson="lesson" :level="1" id-prefix="lesson">
      <template v-if="auto" #banner>
        <p class="auto-banner" role="status"><span aria-hidden="true">✨</span> {{ t('lesson.autoIntro') }}</p>
      </template>
      <template #actions>
        <div class="lesson-actions">
          <RouterLink to="/learn" class="btn btn-lg btn-ghost">{{ t('results.backToMap') }}</RouterLink>
          <RouterLink :to="{ name: 'practice', params: { skillId } }" class="btn btn-lg btn-green practise-now">
            {{ t('lesson.practise') }} <span aria-hidden="true">→</span>
          </RouterLink>
        </div>
      </template>
    </LessonContent>
  </div>
</template>

<style scoped>
.lesson-page {
  max-width: 680px;
  margin: 0 auto;
}
.center {
  text-align: center;
}
.big-emoji {
  font-size: 3rem;
  margin: 0;
}
.err-title {
  font-size: 1.5rem;
  margin: 0.25rem 0;
}
.err-text {
  font-weight: 700;
}
.row {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.75rem;
  margin-top: 1rem;
}
.auto-banner {
  display: inline-block;
  margin: 0.25rem auto 0;
  padding: 0.5rem 1rem;
  border-radius: 999px;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  font-weight: 800;
}
.lesson-actions {
  display: flex;
  flex-wrap: wrap-reverse;
  justify-content: center;
  gap: 0.75rem;
  margin: 0.5rem 0 1rem;
}
@media (max-width: 420px) {
  .lesson-actions .btn {
    flex: 1 1 100%;
  }
}
</style>
