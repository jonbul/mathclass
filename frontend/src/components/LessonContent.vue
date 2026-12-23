<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Lesson } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import MathText from './MathText.vue'
import FigureView from './FigureView.vue'
import RealLifeCard from './RealLifeCard.vue'

/**
 * The body of a lesson: intro, numbered method, a worked example revealed one step at a time,
 * tips and common mistakes. Used by the lesson page (title = h1) and the practice overlay
 * (title = h2, `level` 2). Actions (Practise now / Back) go in the `actions` slot.
 */
const props = withDefaults(defineProps<{ lesson: Lesson; level?: 1 | 2; idPrefix?: string }>(), {
  level: 1,
  idPrefix: 'lesson',
})
const { t } = useI18n()
const { l, locale } = useL10n()

const titleTag = computed(() => `h${props.level}`)
const sectionTag = computed(() => `h${props.level + 1}`)
const id = (s: string) => `${props.idPrefix}-${s}`

const exSteps = computed(() => props.lesson.example.steps)
/** How many worked-example steps are visible (0 = only the expression). */
const revealed = ref(0)
const done = computed(() => revealed.value >= exSteps.value.length)
const mainBtn = ref<HTMLButtonElement | null>(null)

watch(
  () => props.lesson,
  () => (revealed.value = 0),
)

const mainLabel = computed(() =>
  done.value ? t('lesson.again') : revealed.value === 0 ? t('lesson.showFirst') : t('lesson.nextStep'),
)

function onMain() {
  if (done.value) revealed.value = 0
  else revealed.value++
}
function showAll() {
  revealed.value = exSteps.value.length
  // The "Show all" button disappears: keep keyboard focus on the main button.
  nextTick(() => mainBtn.value?.focus())
}
</script>

<template>
  <article class="lesson-content" :aria-labelledby="id('title')">
    <header class="lc-head">
      <p class="lc-kicker"><span aria-hidden="true">📖</span> {{ t('lesson.kicker') }}</p>
      <component :is="titleTag" :id="id('title')" class="lc-title" tabindex="-1">
        <MathText :text="l(lesson.title)" :locale="locale" />
      </component>
      <slot name="banner" />
      <p v-if="l(lesson.intro)" class="lc-intro"><MathText :text="l(lesson.intro)" :locale="locale" /></p>
    </header>

    <section v-if="lesson.steps.length" class="lc-section lc-method" :aria-labelledby="id('how')">
      <component :is="sectionTag" :id="id('how')" class="lc-h">{{ t('lesson.howTo') }}</component>
      <ol class="lc-method-list">
        <li v-for="(s, i) in lesson.steps" :key="i">
          <span class="lc-num" aria-hidden="true">{{ i + 1 }}</span>
          <span class="lc-step-text"><MathText :text="l(s)" :locale="locale" /></span>
        </li>
      </ol>
    </section>

    <section v-if="lesson.example.expression || exSteps.length" class="lc-section lc-example" :aria-labelledby="id('ex')">
      <component :is="sectionTag" :id="id('ex')" class="lc-h">{{ t('lesson.example') }}</component>
      <p v-if="lesson.example.prompt && l(lesson.example.prompt)" class="lc-ex-prompt" :class="{ story: !lesson.example.expression }">
        <MathText :text="l(lesson.example.prompt)" />
      </p>
      <FigureView v-if="lesson.example.figure" :figure="lesson.example.figure" :locale="locale" />
      <p v-if="lesson.example.expression" class="lc-ex-expr"><MathText :text="lesson.example.expression" :locale="locale" display /></p>

      <ol class="lc-ex-steps" aria-live="polite">
        <li v-for="(s, i) in exSteps.slice(0, revealed)" :key="i" class="lc-ex-step">
          <span class="lc-ex-num" aria-hidden="true">{{ i + 1 }}</span>
          <div class="lc-ex-body">
            <p class="sr-only">{{ t('lesson.stepOf', { n: i + 1, total: exSteps.length }) }}</p>
            <p class="lc-ex-text"><MathText :text="l(s.text)" :locale="locale" /></p>
            <p v-if="s.expression" class="lc-ex-math"><MathText :text="s.expression" :locale="locale" display /></p>
          </div>
        </li>
        <li v-if="done && lesson.example.answer" class="lc-ex-answer">
          <span class="lc-ex-check" aria-hidden="true">✓</span>
          <i18n-t keypath="lesson.answer" tag="span" scope="global">
            <template #answer><strong class="lc-answer-val"><MathText :text="lesson.example.answer" :locale="locale" /></strong></template>
          </i18n-t>
        </li>
      </ol>

      <div v-if="exSteps.length" class="lc-ex-controls">
        <p class="lc-progress" aria-hidden="true">
          <span
            v-for="i in exSteps.length"
            :key="i"
            class="lc-dot"
            :class="{ on: i <= revealed }"
          />
        </p>
        <div class="lc-ex-buttons">
          <button
            v-if="!done && revealed < exSteps.length - 1"
            type="button"
            class="btn btn-ghost lc-show-all"
            @click="showAll"
          >
            {{ t('lesson.showAll') }}
          </button>
          <button ref="mainBtn" type="button" class="btn lc-next" :class="done ? 'btn-ghost' : 'btn-yellow'" @click="onMain">
            {{ mainLabel }}
          </button>
        </div>
      </div>
    </section>

    <RealLifeCard :entries="lesson.real_life ?? []" :icon="lesson.real_life_icon" :level="level" :id-prefix="idPrefix" />

    <section v-if="lesson.tips.length" class="lc-section lc-tips" :aria-labelledby="id('tips')">
      <component :is="sectionTag" :id="id('tips')" class="lc-h"><span aria-hidden="true">💡</span> {{ t('lesson.tips') }}</component>
      <ul class="lc-list">
        <li v-for="(s, i) in lesson.tips" :key="i"><MathText :text="l(s)" :locale="locale" /></li>
      </ul>
    </section>

    <section v-if="lesson.common_mistakes.length" class="lc-section lc-mistakes" :aria-labelledby="id('mistakes')">
      <component :is="sectionTag" :id="id('mistakes')" class="lc-h"><span aria-hidden="true">⚠️</span> {{ t('lesson.mistakes') }}</component>
      <ul class="lc-list">
        <li v-for="(s, i) in lesson.common_mistakes" :key="i"><MathText :text="l(s)" :locale="locale" /></li>
      </ul>
    </section>

    <slot name="actions" />
  </article>
</template>

<style scoped>
.lesson-content {
  display: grid;
  /* minmax(0, 1fr): a long equation scrolls inside its own box instead of widening the page (cycle 17) */
  grid-template-columns: minmax(0, 1fr);
  gap: 1rem;
  min-width: 0;
}
.lc-head {
  text-align: center;
}
.lc-kicker {
  margin: 0;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  font-size: 0.85rem;
  color: var(--c-primary-dark);
}
.lc-title {
  margin: 0.15rem 0 0.5rem;
  font-size: clamp(1.6rem, 6.5vw, 2.3rem);
  overflow-wrap: anywhere;
}
.lc-title:focus {
  outline: none;
}
.lc-title:focus-visible {
  box-shadow: var(--focus);
  border-radius: 10px;
}
.lc-intro {
  margin: 0.5rem auto 0;
  max-width: 34rem;
  font-size: 1.1rem;
  font-weight: 600;
  line-height: 1.5;
  color: var(--c-ink-soft);
}
.lc-section {
  background: var(--c-card);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  padding: 1.1rem 1rem 1.2rem;
  min-width: 0;
}
.lc-h {
  margin: 0 0 0.75rem;
  font-size: 1.25rem;
  display: flex;
  align-items: center;
  gap: 0.4rem;
}
.lc-method-list,
.lc-ex-steps,
.lc-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 0.7rem;
}
.lc-method-list li {
  display: flex;
  gap: 0.75rem;
  align-items: flex-start;
  line-height: 1.45;
  font-weight: 600;
}
.lc-num,
.lc-ex-num {
  flex: none;
  width: 2rem;
  height: 2rem;
  border-radius: 50%;
  display: grid;
  place-items: center;
  font-weight: 900;
  font-family: var(--font-num);
  background: var(--c-primary);
  color: #fff;
  box-shadow: 0 3px 0 var(--c-primary-shadow);
}
.lc-step-text {
  padding-top: 0.2rem;
  min-width: 0;
  overflow-wrap: anywhere;
}

.lc-example {
  background: linear-gradient(180deg, var(--c-yellow-soft), var(--c-card) 70%);
  border: 3px solid var(--c-yellow-line);
}
.lc-ex-prompt {
  margin: 0 0 0.4rem;
  text-align: center;
  font-weight: 800;
  color: var(--c-ink-soft);
}
/* an everyday word problem (cycle 45): the story is the example, there is no expression line */
.lc-ex-prompt.story {
  margin-bottom: 1rem;
  text-align: start;
  font-weight: 700;
  line-height: 1.45;
  color: var(--c-ink);
}
.lc-ex-expr {
  margin: 0 0 1rem;
  text-align: center;
  font-family: var(--font-num);
  font-weight: 900;
  font-size: clamp(1.8rem, 9vw, 2.6rem);
  background: var(--c-card);
  border-radius: var(--radius-sm);
  border: 2px dashed var(--c-yellow-line);
  padding: 0.6rem 0.5rem;
  min-width: 0;
}
.lc-ex-step {
  display: flex;
  gap: 0.75rem;
  align-items: flex-start;
  animation: lc-reveal 0.35s ease both;
}
.lc-ex-num {
  background: #ffb800;
  color: var(--c-on-yellow);
  box-shadow: 0 3px 0 var(--c-yellow-shadow);
}
.lc-ex-body {
  min-width: 0;
  flex: 1;
}
.lc-ex-text {
  margin: 0.2rem 0 0;
  font-weight: 600;
  line-height: 1.45;
  overflow-wrap: anywhere;
}
.lc-ex-math {
  margin: 0.35rem 0 0;
  /* a block (not inline-block): the expression inside sizes itself to this box (cycle 17) */
  display: block;
  max-width: 100%;
  font-family: var(--font-num);
  font-weight: 900;
  font-size: 1.35rem;
  background: var(--c-card);
  border-radius: 10px;
  padding: 0.2rem 0.6rem;
  border: 2px solid var(--c-line);
}
.lc-ex-answer {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.6rem;
  background: var(--c-green-soft);
  color: var(--c-green-ink);
  border-radius: var(--radius-sm);
  padding: 0.6rem 0.8rem;
  font-weight: 800;
  font-size: 1.15rem;
  animation: lc-pop 0.45s cubic-bezier(0.3, 1.5, 0.5, 1) both;
}
.lc-ex-check {
  display: inline-grid;
  place-items: center;
  width: 2rem;
  height: 2rem;
  border-radius: 50%;
  background: var(--c-green-strong);
  color: #fff;
}
.lc-answer-val {
  font-family: var(--font-num);
  font-size: 1.4rem;
}
.lc-ex-controls {
  margin-top: 1rem;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}
.lc-progress {
  margin: 0;
  display: flex;
  gap: 0.35rem;
  flex-wrap: wrap;
}
.lc-dot {
  width: 0.7rem;
  height: 0.7rem;
  border-radius: 50%;
  background: var(--c-yellow-line);
  transition: background 0.2s ease, transform 0.2s ease;
}
.lc-dot.on {
  background: #ffb800;
  transform: scale(1.15);
}
.lc-ex-buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-left: auto;
}

.lc-tips {
  background: var(--c-green-soft);
}
.lc-mistakes {
  background: var(--c-red-soft);
}
.lc-list li {
  position: relative;
  padding-left: 1.4rem;
  line-height: 1.45;
  font-weight: 600;
  overflow-wrap: anywhere;
}
.lc-list li::before {
  content: '';
  position: absolute;
  left: 0.2rem;
  top: 0.5em;
  width: 0.55rem;
  height: 0.55rem;
  border-radius: 50%;
  background: var(--c-green);
}
.lc-mistakes .lc-list li::before {
  background: var(--c-red);
}

@keyframes lc-reveal {
  from {
    opacity: 0;
    transform: translateY(8px);
  }
  to {
    opacity: 1;
    transform: none;
  }
}
@keyframes lc-pop {
  0% {
    transform: scale(0.85);
    opacity: 0;
  }
  100% {
    transform: scale(1);
    opacity: 1;
  }
}
@media (prefers-reduced-motion: reduce) {
  .lc-ex-step,
  .lc-ex-answer {
    animation: none;
  }
}
@media (max-width: 420px) {
  .lc-section {
    padding: 1rem 0.8rem 1.1rem;
  }
  .lc-ex-buttons {
    width: 100%;
  }
  .lc-ex-buttons .btn {
    flex: 1 1 auto;
  }
}
</style>
