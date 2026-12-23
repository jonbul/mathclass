<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import { ApiError } from '@/api/client'
import type { Lesson } from '@/api/types'
import { useCurriculumStore } from '@/stores/curriculum'
import { useLessonsStore } from '@/stores/lessons'
import { useOfflineStore } from '@/stores/offline'
import { isOffline, onReconnect } from '@/offline/connectivity'
import { useL10n } from '@/composables/useL10n'
import { errorKey } from '@/utils/errors'
import LessonContent from '@/components/LessonContent.vue'
import MathText from '@/components/MathText.vue'
import { lessonNav } from '@/utils/lessonNav'

/** `/lesson/:skillId` — opened from the map, from results, or automatically before a first practice (`?auto=1`). */
const props = defineProps<{ skillId: number }>()
const { t } = useI18n()
const { l } = useL10n()
const route = useRoute()
const curriculum = useCurriculumStore()
const lessons = useLessonsStore()
const offline = useOfflineStore()

const lesson = ref<Lesson | null>(null)
const loading = ref(true)
const error = ref<unknown>(null)
const auto = computed(() => route.query.auto === '1')
const skillTitle = computed(() => {
  const s = curriculum.findSkill(props.skillId)?.skill
  return s ? l(s.title) : ''
})
/** Previous / next lesson (cycle 17): from the lesson response, or the curriculum on older APIs. */
const nav = computed(() => lessonNav(props.skillId, lesson.value, curriculum.data))
const nextHint = computed(() =>
  nav.value.next?.reason === 'world' ? t('lesson.nextLockedWorld') : t('lesson.nextLockedStars'),
)
/** Related lessons (cycle 37), e.g. the angle sum from the trigonometry lesson. */
const related = computed(() => lesson.value?.related ?? [])
const isLocked = computed(() => error.value instanceof ApiError && error.value.code === 'forbidden')
const isMissing = computed(() => error.value instanceof ApiError && error.value.code === 'not_found')
/**
 * Offline with neither the lesson nor a session to play saved: "Practise now" would lead nowhere,
 * so say why instead.
 */
const notSaved = computed(() => isOffline.value && !!error.value && !isLocked.value && !isMissing.value && !offline.hasSkill(props.skillId))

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
    await offline.ready()
    error.value = e
    // A lesson that fails to load must not block practising (no redirect loop). Locked or unknown
    // skills (403/404) have nothing to practise, so the server isn't told anything.
    // Not saved for offline: there is no way to practise, so the lesson still opens first next time.
    if (!isLocked.value && !isMissing.value && !notSaved.value) lessons.markSeen(props.skillId)
  } finally {
    loading.value = false
  }
}

onMounted(load)
onBeforeUnmount(
  onReconnect(() => {
    if (error.value) load()
  }),
)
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
        {{
          isLocked
            ? t('errors.skillLocked')
            : isMissing
              ? t('lesson.notFound')
              : notSaved
                ? t(offline.pack?.skills[skillId] ? 'offline.noSessionLeft' : 'offline.notInPack')
                : t(errorKey(error))
        }}
      </p>
      <div class="row">
        <RouterLink to="/learn" class="btn btn-ghost">{{ t('results.backToMap') }}</RouterLink>
        <button v-if="!isLocked && !isMissing" type="button" class="btn btn-ghost" @click="load">{{ t('common.retry') }}</button>
        <RouterLink v-if="!isLocked && !isMissing && !notSaved" :to="{ name: 'practice', params: { skillId } }" class="btn btn-green">
          {{ t('lesson.practise') }}
        </RouterLink>
      </div>
    </div>

    <LessonContent v-else :lesson="lesson" :level="1" id-prefix="lesson">
      <template #banner>
        <p v-if="auto" class="auto-banner" role="status"><span aria-hidden="true">✨</span> {{ t('lesson.autoIntro') }}</p>
        <!-- always first reachable: the map opens the lesson before practice, and a long lesson needs no scroll to start -->
        <p class="practise-top-wrap">
          <RouterLink :to="{ name: 'practice', params: { skillId } }" class="btn btn-lg btn-green practise-top" data-testid="lesson-practise-top">
            {{ t('lesson.practise') }} <span aria-hidden="true">→</span>
          </RouterLink>
        </p>
      </template>
      <template #actions>
        <div class="lesson-actions">
          <RouterLink to="/learn" class="btn btn-lg btn-ghost">{{ t('results.backToMap') }}</RouterLink>
          <RouterLink :to="{ name: 'practice', params: { skillId } }" class="btn btn-lg btn-green practise-now" data-testid="lesson-practise">
            {{ t('lesson.practise') }} <span aria-hidden="true">→</span>
          </RouterLink>
        </div>
        <p class="lesson-print">
          <RouterLink :to="`/worksheet/${skillId}`" class="btn btn-ghost" data-testid="lesson-worksheet">
            <span aria-hidden="true">🖨</span> {{ t('worksheet.open') }}
          </RouterLink>
        </p>
        <nav v-if="nav.prev?.unlocked || nav.next" class="lesson-nav" :aria-label="t('lesson.nav')" data-testid="lesson-nav">
          <RouterLink
            v-if="nav.prev?.unlocked"
            :to="{ name: 'lesson', params: { skillId: nav.prev.skill_id } }"
            class="ln-link ln-prev"
            data-testid="lesson-prev"
          >
            <span class="ln-dir"><span aria-hidden="true">←</span> {{ t('lesson.prev') }}</span>
            <span class="ln-title"><MathText :text="l(nav.prev.title)" /></span>
          </RouterLink>
          <RouterLink
            v-if="nav.next?.unlocked"
            :to="{ name: 'lesson', params: { skillId: nav.next.skill_id } }"
            class="ln-link ln-next"
            data-testid="lesson-next"
          >
            <span class="ln-dir">{{ t('lesson.next') }} <span aria-hidden="true">→</span></span>
            <span class="ln-title"><MathText :text="l(nav.next.title)" /></span>
          </RouterLink>
          <div v-else-if="nav.next" class="ln-locked">
            <button
              type="button"
              class="ln-link ln-next"
              disabled
              aria-describedby="lesson-next-hint"
              data-testid="lesson-next"
            >
              <span class="ln-dir"
                ><span aria-hidden="true">🔒</span> {{ t('lesson.next') }}
                <span class="sr-only">({{ t('lesson.locked') }})</span><span aria-hidden="true">→</span></span
              >
              <span class="ln-title"><MathText :text="l(nav.next.title)" /></span>
            </button>
            <p id="lesson-next-hint" class="ln-hint" data-testid="lesson-next-hint">{{ nextHint }}</p>
          </div>
        </nav>
        <nav v-if="related.length" class="lesson-nav lesson-related" :aria-label="t('lesson.related')" data-testid="lesson-related">
          <template v-for="r in related" :key="r.skill_id">
            <RouterLink
              v-if="r.unlocked"
              :to="{ name: 'lesson', params: { skillId: r.skill_id } }"
              class="ln-link ln-prev"
              data-testid="lesson-related-link"
            >
              <span class="ln-dir"><span aria-hidden="true">🔗</span> {{ t('lesson.relatedOne') }}</span>
              <span class="ln-title"><MathText :text="l(r.title)" /></span>
            </RouterLink>
            <button v-else type="button" class="ln-link ln-prev" disabled data-testid="lesson-related-link">
              <span class="ln-dir"
                ><span aria-hidden="true">🔒</span> {{ t('lesson.relatedOne') }} <span class="sr-only">({{ t('lesson.locked') }})</span></span
              >
              <span class="ln-title"><MathText :text="l(r.title)" /></span>
            </button>
          </template>
        </nav>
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
.practise-top-wrap {
  display: flex;
  justify-content: center;
  margin: 0.75rem 0 0;
}
.practise-top {
  min-height: 52px;
  min-width: min(100%, 16rem);
  justify-content: center;
}
.lesson-print {
  display: flex;
  justify-content: center;
  margin: -0.25rem 0 1rem;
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
/* previous / next lesson (cycle 17): secondary to "Practise now" */
.lesson-nav {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  margin: 0 0 1.5rem;
}
.ln-link,
.ln-locked {
  flex: 1 1 14rem;
  min-width: 0;
}
.ln-link {
  display: flex;
  flex-direction: column;
  gap: 0.15rem;
  padding: 0.7rem 1rem;
  border-radius: var(--radius-sm);
  border: 2px solid var(--c-line);
  background: var(--c-card);
  color: var(--c-ink);
  text-decoration: none;
  font: inherit;
  text-align: left;
  cursor: pointer;
}
.ln-locked .ln-link {
  width: 100%;
}
a.ln-link:hover {
  border-color: var(--c-primary);
}
.ln-link:focus-visible {
  outline: none;
  box-shadow: var(--focus);
}
.ln-next {
  align-items: flex-end;
  text-align: right;
  margin-left: auto;
}
.ln-dir {
  font-weight: 900;
  color: var(--c-primary-dark);
}
.ln-title {
  font-weight: 700;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
}
.ln-link:disabled {
  cursor: not-allowed;
  border-style: dashed;
  background: transparent;
}
.ln-link:disabled .ln-dir,
.ln-link:disabled .ln-title {
  color: var(--c-muted);
}
.ln-hint {
  margin: 0.4rem 0 0;
  font-size: 0.9rem;
  font-weight: 700;
  color: var(--c-ink-soft);
  text-align: right;
}
</style>
