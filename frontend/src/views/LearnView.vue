<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import { useL10n } from '@/composables/useL10n'
import type { Skill, World } from '@/api/types'
import StarRow from '@/components/StarRow.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import { playTargetSkillId, scrollTargetSkillId, shouldMoveFocus, worldTheme } from '@/utils/worlds'
import { durationParts, formatDuration } from '@/utils/format'

const { t } = useI18n()
const { l } = useL10n()
const auth = useAuthStore()
const store = useCurriculumStore()

const hint = ref('')
let hintTimer: ReturnType<typeof setTimeout> | undefined

onMounted(async () => {
  await store.load(true)
  await nextTick()
  scrollToNext()
})

/** Bring the next pending skill into view (once per visit) so advanced players skip finished worlds. */
function scrollToNext() {
  const id = scrollTargetSkillId(worlds.value)
  if (id == null) return
  const el = document.querySelector<HTMLElement>(`.node[data-skill-id="${id}"]`)
  if (!el) return
  const reduce = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
  const r = el.getBoundingClientRect()
  const header = document.querySelector('.header')?.getBoundingClientRect().bottom ?? 0
  const visible = r.top >= header + 8 && r.bottom <= window.innerHeight - 80
  if (!visible && typeof el.scrollIntoView === 'function') {
    el.scrollIntoView({ block: 'center', behavior: reduce ? 'auto' : 'smooth' })
  }
  if (shouldMoveFocus(document.activeElement, document.body)) {
    el.focus({ preventScroll: true })
  } else {
    // Chrome starts sequential Tab navigation near the scrolled-to content; reset the starting
    // point to the top of the document so the first Tab still lands on the skip link.
    const body = document.body
    const had = body.hasAttribute('tabindex')
    if (!had) body.setAttribute('tabindex', '-1')
    body.focus({ preventScroll: true })
    if (!had) body.removeAttribute('tabindex')
  }
}

const worlds = computed<World[]>(() => store.data?.worlds ?? [])

/** The skill the learner should play next (first without stars, else the one blocking progress). */
const nextSkillId = computed(() => playTargetSkillId(worlds.value))

const themes = computed(() => worlds.value.map((w, i) => worldTheme(w.key, i)))

// Winding path geometry (px, within a fixed 300px column).
const COL_W = 300
const STEP = 150
const TOP = 56
const OFFSETS = [0, 72, 0, -72]
const nodeX = (i: number) => COL_W / 2 + OFFSETS[i % OFFSETS.length]
const nodeY = (i: number) => TOP + i * STEP
const pathHeight = (n: number) => TOP + (n - 1) * STEP + 110

function segment(i: number): string {
  const x0 = nodeX(i)
  const y0 = nodeY(i)
  const x1 = nodeX(i + 1)
  const y1 = nodeY(i + 1)
  return `M ${x0} ${y0} C ${x0} ${y0 + STEP / 2}, ${x1} ${y1 - STEP / 2}, ${x1} ${y1}`
}

function worldStars(w: World) {
  return w.skills.reduce((a, s) => a + (s.stars || 0), 0)
}

function showLocked(kind: 'skill' | 'world') {
  hint.value = kind === 'skill' ? t('learn.lockedSkill') : t('learn.lockedWorld')
  clearTimeout(hintTimer)
  hintTimer = setTimeout(() => (hint.value = ''), 4000)
}

function lockedKind(w: World): 'skill' | 'world' {
  return w.unlocked ? 'skill' : 'world'
}

function skillAria(s: Skill): string {
  if (!s.unlocked) return `${l(s.title)} — ${t('learn.locked')}`
  const stars = t('learn.stars', { n: s.stars })
  if (s.best_time_ms == null) return `${l(s.title)} — ${stars}`
  return `${l(s.title)} — ${stars}, ${t('learn.bestTime', { time: t('time.spoken', durationParts(s.best_time_ms)) })}`
}
</script>

<template>
  <div class="learn">
    <header class="learn-head">
      <h1>{{ auth.user ? t('learn.greeting', { name: auth.user.username }) : t('learn.title') }}</h1>
      <p class="intro">{{ t('learn.intro') }}</p>
    </header>

    <div class="toast-wrap" aria-live="polite">
      <Transition name="toast">
        <p v-if="hint" class="toast" role="status">
          <span aria-hidden="true">🔒</span> {{ hint }}
        </p>
      </Transition>
    </div>

    <div v-if="store.loading && !store.data" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <ErrorAlert v-else-if="store.error && !store.data" :error="store.error" retry @retry="store.load(true)" />
    <p v-else-if="worlds.length === 0" class="card">{{ t('learn.empty') }}</p>

    <div class="worlds">
      <section
        v-for="(w, wi) in worlds"
        :key="w.id"
        class="world"
        :class="[`theme-${themes[wi].name}`, { locked: !w.unlocked }]"
        :aria-labelledby="`world-${w.id}`"
      >
        <header class="world-head" :data-icon="themes[wi].icon">
          <div class="world-badge" :class="{ 'badge-long': themes[wi].icon.length > 2 }" aria-hidden="true">
            {{ themes[wi].icon }}
          </div>
          <div class="world-text">
            <p class="world-kicker">
              {{ t('learn.world', { n: wi + 1 }) }}
              <span v-if="!w.unlocked" class="pill lock-pill">🔒 {{ t('learn.locked') }}</span>
            </p>
            <h2 :id="`world-${w.id}`">{{ l(w.title) }}</h2>
            <p class="world-desc">{{ l(w.description) }}</p>
            <p class="world-stars">
              <span aria-hidden="true">★</span>
              {{ t('learn.worldStars', { n: worldStars(w), total: w.skills.length * 3 }) }}
            </p>
            <p v-if="!w.unlocked" class="world-locked-hint">{{ t('learn.lockedWorld') }}</p>
          </div>
        </header>

        <div class="path" :style="{ width: `${COL_W}px`, height: `${pathHeight(w.skills.length)}px` }">
          <svg
            class="path-svg"
            :width="COL_W"
            :height="pathHeight(w.skills.length)"
            :viewBox="`0 0 ${COL_W} ${pathHeight(w.skills.length)}`"
            aria-hidden="true"
          >
            <template v-for="(s, si) in w.skills.slice(0, -1)" :key="s.id">
              <path :d="segment(si)" class="seg-bg" />
              <path :d="segment(si)" class="seg" :class="{ done: w.skills[si + 1]?.unlocked }" />
            </template>
          </svg>

          <ol class="nodes">
            <li
              v-for="(s, si) in w.skills"
              :key="s.id"
              class="node-wrap"
              :style="{ left: `${nodeX(si)}px`, top: `${nodeY(si) - 38}px` }"
            >
              <RouterLink
                v-if="s.unlocked"
                :to="{ name: 'practice', params: { skillId: s.id } }"
                class="node"
                :class="{ next: s.id === nextSkillId, mastered: s.stars >= 3 }"
                :data-skill-id="s.id"
                :aria-label="skillAria(s)"
              >
                <span class="node-num" aria-hidden="true">{{ si + 1 }}</span>
                <span v-if="s.id === nextSkillId" class="next-tag" aria-hidden="true">{{ t('learn.play') }}</span>
              </RouterLink>
              <RouterLink
                v-if="s.unlocked"
                :to="{ name: 'lesson', params: { skillId: s.id } }"
                class="lesson-link"
                :data-lesson-id="s.id"
                :aria-label="t('lesson.openFor', { skill: l(s.title) })"
                :title="t('lesson.open')"
              >
                <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true">
                  <path
                    d="M12 6.5C10 5 7 4.5 3.5 5v13.5C7 18 10 18.5 12 20c2-1.5 5-2 8.5-1.5V5C17 4.5 14 5 12 6.5zM12 6.5V20"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linejoin="round"
                  />
                </svg>
              </RouterLink>
              <button
                v-else
                type="button"
                class="node node-locked"
                :data-skill-id="s.id"
                :aria-label="skillAria(s)"
                @click="showLocked(lockedKind(w))"
              >
                <svg viewBox="0 0 24 24" width="28" height="28" aria-hidden="true">
                  <rect x="5" y="10" width="14" height="10" rx="2.5" fill="currentColor" />
                  <path d="M8 10V7.5a4 4 0 0 1 8 0V10" fill="none" stroke="currentColor" stroke-width="2.4" />
                </svg>
              </button>
              <div class="node-label" aria-hidden="true">
                <span class="node-title">{{ l(s.title) }}</span>
                <span class="node-meta">
                  <StarRow :stars="s.stars" :size="18" />
                  <span v-if="s.best_time_ms != null" class="node-time">⏱ {{ formatDuration(s.best_time_ms) }}</span>
                </span>
              </div>
            </li>
          </ol>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.learn-head {
  text-align: center;
  margin: 0.5rem 0 1rem;
}
.intro {
  color: var(--c-ink-soft);
  max-width: 34rem;
  margin: 0 auto;
}
.toast-wrap {
  position: fixed;
  left: 0;
  right: 0;
  bottom: calc(1rem + env(safe-area-inset-bottom));
  display: flex;
  justify-content: center;
  pointer-events: none;
  z-index: 30;
  padding: 0 1rem;
}
/* Above the bottom tab bar on small screens. */
@media (max-width: 759px) {
  .toast-wrap {
    bottom: calc(4.75rem + env(safe-area-inset-bottom));
  }
}
.toast {
  margin: 0;
  max-width: 28rem;
  background: var(--c-ink);
  color: #fff;
  padding: 0.75rem 1.1rem;
  border-radius: 14px;
  font-weight: 700;
  box-shadow: 0 10px 30px rgba(29, 22, 64, 0.3);
}
.toast-enter-active,
.toast-leave-active {
  transition: all 0.25s ease;
}
.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateY(20px);
}

.worlds {
  display: grid;
  gap: 1.5rem;
}
/* World colour themes (classes, not inline styles: CSP style-src 'self'). */
.world,
.theme-violet {
  --w-main: #5b3df5;
  --w-soft: #ece8ff;
  --w-dark: #3a22b8;
}
.theme-teal {
  --w-main: #0fb5a6;
  --w-soft: #dcf6f3;
  --w-dark: #0a7d73;
}
.theme-orange {
  --w-main: #ff8a1f;
  --w-soft: #fff0e0;
  --w-dark: #b65a00;
}
.theme-pink {
  --w-main: #ff4f8b;
  --w-soft: #ffe4ee;
  --w-dark: #b3164f;
}
.theme-green {
  --w-main: #12a150;
  --w-soft: #dcf8e7;
  --w-dark: #0b6b35;
}
.theme-blue {
  --w-main: #1f7ae0;
  --w-soft: #e0eeff;
  --w-dark: #1456a3;
}
.world {
  background: #fff;
  border-radius: 24px;
  border: 3px solid var(--w-soft);
  box-shadow: var(--shadow);
  overflow: hidden;
}
.world-head {
  position: relative;
  overflow: hidden;
  display: flex;
  gap: 1rem;
  padding: 1.25rem;
  background: linear-gradient(135deg, var(--w-soft), #fff 85%);
  border-bottom: 3px dashed var(--w-soft);
}
.world-head::after {
  /* big faint world symbol as a watermark */
  content: attr(data-icon);
  position: absolute;
  right: -0.1em;
  bottom: -0.25em;
  font-family: var(--font-num);
  font-size: 6.5rem;
  font-weight: 900;
  line-height: 1;
  color: var(--w-main);
  opacity: 0.09;
  pointer-events: none;
}
.world-text {
  position: relative;
  z-index: 1;
  min-width: 0;
}
.world-badge {
  flex: none;
  width: 56px;
  height: 56px;
  border-radius: 18px;
  display: grid;
  place-items: center;
  font-size: 1.7rem;
  font-weight: 900;
  color: #fff;
  background: var(--w-main);
  box-shadow: 0 4px 0 var(--w-dark);
}
.world-badge.badge-long {
  font-size: 1.15rem;
  letter-spacing: -0.02em;
}
.world-kicker {
  margin: 0;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  font-size: 0.8rem;
  color: var(--w-dark);
  display: flex;
  gap: 0.5rem;
  align-items: center;
  flex-wrap: wrap;
}
.lock-pill {
  text-transform: none;
  letter-spacing: 0;
  background: #eeedf3;
  color: var(--c-ink-soft);
}
.world-head h2 {
  margin: 0.1rem 0 0.25rem;
}
.world-desc {
  color: var(--c-ink-soft);
  margin: 0 0 0.35rem;
}
.world-stars {
  margin: 0;
  font-weight: 800;
  color: #8a6100;
}
.world-stars span {
  color: var(--c-yellow);
}
.world-locked-hint {
  margin: 0.5rem 0 0;
  font-size: 0.92rem;
  color: var(--c-ink-soft);
}
.world.locked .world-badge {
  background: var(--c-locked);
  box-shadow: 0 4px 0 #9590ab;
}

.path {
  position: relative;
  margin: 0 auto;
}
.path-svg {
  position: absolute;
  inset: 0;
}
.seg-bg {
  fill: none;
  stroke: #efedf7;
  stroke-width: 18;
  stroke-linecap: round;
}
.seg {
  fill: none;
  stroke: #cfcadf;
  stroke-width: 6;
  stroke-linecap: round;
  stroke-dasharray: 2 14;
}
.seg.done {
  stroke: var(--w-main);
  stroke-dasharray: none;
}
.nodes {
  list-style: none;
  margin: 0;
  padding: 0;
}
.node-wrap {
  position: absolute;
  /* the circle (76px) is centered on the path point; the label hangs below */
  transform: translateX(-50%);
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 150px;
}
.node {
  position: relative;
  /* keep the sticky header from covering a node scrolled into view */
  scroll-margin-top: 96px;
  scroll-margin-bottom: 96px;
  width: 76px;
  height: 76px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  background: var(--w-main);
  color: #fff;
  border: 4px solid #fff;
  box-shadow: 0 6px 0 var(--w-dark), 0 8px 18px rgba(29, 22, 64, 0.18);
  text-decoration: none;
  font-weight: 900;
  font-size: 1.8rem;
  cursor: pointer;
  transition: transform 0.12s ease, box-shadow 0.12s ease;
  font-family: var(--font-num);
}
.node:hover {
  transform: translateY(-3px) scale(1.04);
}
.node:active {
  transform: translateY(4px);
  box-shadow: 0 2px 0 var(--w-dark);
}
.node:focus-visible {
  box-shadow: 0 6px 0 var(--w-dark), var(--focus);
  border-radius: 50%;
}
.node.mastered {
  background: radial-gradient(circle at 35% 30%, #ffe27a, var(--c-yellow) 60%);
  color: var(--c-ink);
  box-shadow: 0 6px 0 #c48f00, 0 8px 18px rgba(29, 22, 64, 0.18);
}
.node.next {
  animation: pulse-ring 1.6s ease-out infinite;
}
.next-tag {
  position: absolute;
  top: -14px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--c-yellow);
  color: var(--c-ink);
  font-size: 0.75rem;
  font-weight: 900;
  padding: 0.05rem 0.55rem;
  border-radius: 999px;
  white-space: nowrap;
  box-shadow: 0 2px 0 #c48f00;
  font-family: var(--font);
}
.lesson-link {
  position: absolute;
  top: -4px;
  left: calc(50% + 26px);
  width: 40px;
  height: 40px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  background: #fff;
  color: var(--w-dark);
  border: 2px solid var(--w-soft);
  box-shadow: 0 3px 0 var(--w-soft), 0 4px 10px rgba(29, 22, 64, 0.12);
  text-decoration: none;
  z-index: 2;
  transition: transform 0.12s ease;
}
.lesson-link:hover {
  transform: scale(1.08);
  background: var(--w-soft);
}
.lesson-link:focus-visible {
  box-shadow: var(--focus);
}
.node-locked {
  background: #e7e5ef;
  color: #8f8aa8;
  box-shadow: 0 6px 0 #c6c2d6;
  border-color: #fff;
  font: inherit;
}
.node-locked:hover {
  transform: none;
  animation: shake 0.4s ease;
}
.node-label {
  margin-top: 0.5rem;
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.1rem;
  background: rgba(255, 255, 255, 0.92);
  border-radius: 10px;
  padding: 0.1rem 0.4rem;
}
.node-title {
  font-weight: 800;
  font-size: 0.92rem;
  line-height: 1.2;
}
.node-meta {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
}
.node-time {
  font-family: var(--font-num);
  font-size: 0.8rem;
  font-weight: 800;
  color: var(--c-ink-soft);
  white-space: nowrap;
}
.world.locked .node-title {
  color: var(--c-muted);
}

@media (min-width: 900px) {
  .worlds {
    grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
    align-items: start;
  }
}
</style>
