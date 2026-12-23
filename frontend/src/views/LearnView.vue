<script setup lang="ts">
import { prefersReducedMotion } from '@/utils/motion'
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch, watchEffect } from 'vue'
import { useI18n } from 'vue-i18n'
import { onBeforeRouteLeave, useRoute, useRouter } from 'vue-router'
import { api } from '@/api/client'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import { useL10n } from '@/composables/useL10n'
import type { ContentUpdate, LearnViewPref, Skill, World } from '@/api/types'
import StarRow from '@/components/StarRow.vue'
import RewardIcon from '@/components/RewardIcon.vue'
import { rewardFor } from '@/utils/rewards'
import ErrorAlert from '@/components/ErrorAlert.vue'
import {
  MAP,
  nodeCol,
  pathHeight,
  playTargetSkillId,
  scrollTargetSkillId,
  segment,
  shouldMoveFocus,
  worldScene,
  worldTheme,
} from '@/utils/worlds'
import WorldScenery from '@/components/WorldScenery.vue'
import WorldBanner from '@/components/WorldBanner.vue'
import ExamCard from '@/components/ExamCard.vue'
import DailyCard from '@/components/DailyCard.vue'
import MistakesCard from '@/components/MistakesCard.vue'
import SuggestionNotice from '@/components/SuggestionNotice.vue'
import ContentUpdateNotice from '@/components/ContentUpdateNotice.vue'
import AssignedStrip from '@/components/AssignedStrip.vue'
import WeeklyGoalCard from '@/components/WeeklyGoalCard.vue'
import ShieldNotice from '@/components/ShieldNotice.vue'
import OfflineBanner from '@/components/OfflineBanner.vue'
import OfflinePill from '@/components/OfflinePill.vue'
import { isOffline } from '@/offline/connectivity'
import { pickNotice, updateTarget, type NoticeKind, type NoticeState } from '@/utils/contentUpdates'
import { durationParts, formatDuration } from '@/utils/format'
import { moveNoticeOpen } from '@/utils/native'
import PlanetArt from '@/components/PlanetArt.vue'
import {
  currentWorldIndex,
  decoFor,
  effectiveLearnView,
  onLeft,
  planetInfo,
  planetReturn,
  planetSize,
  spaceSlot,
  swipeDirection,
  trailSegments,
  worldNeighbours,
  worldScrollTarget,
  type PlanetInfo,
} from '@/utils/planets'

/**
 * Cycle 34 (player suggestion #15): `/learn` shows either the planet overview (one planet per
 * world) or the full long map, by the account's `learn_view` choice (automatic: planets once ≥3
 * worlds are reached). `/learn/world/<key>` (the `worldKey` prop) shows that one world's map, with
 * a way back to the overview and to the previous / next world.
 */
const props = defineProps<{ worldKey?: string }>()

const { t } = useI18n()
const { l } = useL10n()
const auth = useAuthStore()
const store = useCurriculumStore()
const route = useRoute()
const router = useRouter()

const hint = ref('')
let hintTimer: ReturnType<typeof setTimeout> | undefined

/**
 * Notices at the top of the page (cycle 19 suggestion status, cycle 24 "New in MathClass"):
 * auto-scrolling to the next lesson would push them off-screen before the player sees them. So
 * wait (briefly) for both unseen requests to settle and skip the auto-scroll when one is shown.
 * Only one notice is on screen at a time (utils/contentUpdates `pickNotice`): the other waits.
 */
const NOTICE_WAIT_MS = 2500
const noticeStates = reactive<{ suggestion: NoticeState; content: NoticeState }>({ suggestion: 'pending', content: 'pending' })
const noticeWaited = ref(false)
const currentNotice = ref<NoticeKind | null>(null)
watchEffect(() => {
  currentNotice.value = pickNotice(currentNotice.value, noticeStates.suggestion, noticeStates.content, noticeWaited.value)
})
let noticeShown = false
const settled: Record<NoticeKind, (shown: boolean) => void> = { suggestion: () => undefined, content: () => undefined }
const noticeSettled = Promise.all(
  (['suggestion', 'content'] as const).map(
    (k) =>
      new Promise<boolean>((resolve) => {
        settled[k] = (shown) => {
          if (shown) noticeShown = true
          noticeStates[k] = shown ? 'shown' : 'none'
          resolve(shown)
        }
      }),
  ),
).then((all) => all.some(Boolean))
function onNoticeSettled(kind: NoticeKind, shown: boolean) {
  settled[kind](shown)
}
function onNoticeClosed(kind: NoticeKind) {
  noticeStates[kind] = 'none'
}
function waitForNotice(): Promise<boolean> {
  if (!auth.user) return Promise.resolve(false)
  return Promise.race([
    noticeSettled,
    new Promise<boolean>((r) =>
      setTimeout(() => {
        noticeWaited.value = true
        r(false)
      }, NOTICE_WAIT_MS),
    ),
  ])
}

onMounted(async () => {
  await store.load(true)
  await nextTick()
  if (view.value === 'world') {
    enterWorld()
    return
  }
  // after an exam pass (`/learn?world=<key>`) the overview opens that world's own map
  if (view.value === 'planets' && typeof route.query.world === 'string' && worlds.value.some((w) => w.key === route.query.world)) {
    router.replace({ name: 'learn-world', params: { worldKey: route.query.world } })
    return
  }
  if (view.value === 'planets') {
    await nextTick()
    layoutTrail()
    if (returnToPlanet()) return
  }
  if ((await waitForNotice()) || noticeShown || moveNoticeOpen()) return
  if (view.value === 'planets') keepPlanetInView()
  else if (!scrollToWorld()) scrollToNext()
})

/** "Take me there" (cycle 24): bring the new world (or its first new skill) into view and focus it. */
function goToUpdate(u: ContentUpdate) {
  const target = updateTarget(u, worlds.value)
  if (!target) return
  // the world was "opened" by going there (docs/API.md: POST /content-updates/opened): its New
  // badge clears at once (not only after a reload); skill badges clear when a skill is opened
  const w = worlds.value.find((x) => x.id === target.worldId)
  if (u.kind === 'world' && w) {
    w.is_new = false
    api.markContentOpened({ world_keys: [w.key] }).catch(() => undefined)
  }
  if (view.value === 'planets' && w) {
    // the overview has no nodes: open the world's own map at the new skill
    router.push({ name: 'learn-world', params: { worldKey: w.key }, query: target.skillId != null ? { skill: String(target.skillId) } : {} })
    return
  }
  nextTick(() => {
    const node = target.skillId != null ? document.querySelector<HTMLElement>(`.node[data-skill-id="${target.skillId}"]`) : null
    if (node) {
      if (typeof node.scrollIntoView === 'function') node.scrollIntoView({ block: 'center', behavior: prefersReducedMotion() ? 'auto' : 'smooth' })
      node.focus({ preventScroll: true })
      return
    }
    scrollToWorldId(target.worldId)
  })
}

/** After passing a world's exam (`/learn?world=<key>`): bring that world's header into view. */
function scrollToWorld(): boolean {
  const key = typeof route.query.world === 'string' ? route.query.world : ''
  const i = key ? worlds.value.findIndex((w) => w.key === key) : -1
  if (i < 0) return false
  return scrollToWorldId(worlds.value[i].id)
}

/** Scroll a world's header to just below the sticky header and focus its heading. */
function scrollToWorldId(id: number): boolean {
  const el = document.getElementById(`world-${id}`)
  const section = el?.closest<HTMLElement>('.world')
  if (!el || !section) return false
  const reduce = prefersReducedMotion()
  // just below the sticky header (the world badge rises ~2.4rem above the section)
  const header = document.querySelector('.header')?.getBoundingClientRect().bottom ?? 0
  const top = section.getBoundingClientRect().top + window.scrollY - header - 48
  if (typeof window.scrollTo === 'function') window.scrollTo({ top: Math.max(0, top), behavior: reduce ? 'auto' : 'smooth' })
  el.focus({ preventScroll: true })
  return true
}

/** 1-based number of the world with this key (null when unknown). */
function worldNumberOf(key: string | undefined): number | null {
  const i = key ? worlds.value.findIndex((w) => w.key === key) : -1
  return i < 0 ? null : i + 1
}

/** Bring the next pending skill into view (once per visit) so advanced players skip finished worlds. */
function scrollToNext() {
  const id = scrollTargetSkillId(worlds.value)
  if (id == null) return
  const el = document.querySelector<HTMLElement>(`.node[data-skill-id="${id}"]`)
  if (!el) return
  const reduce = prefersReducedMotion()
  const r = el.getBoundingClientRect()
  const header = document.querySelector('.header')?.getBoundingClientRect().bottom ?? 0
  const visible = r.top >= header + 8 && r.bottom <= window.innerHeight - 80
  if (!visible && typeof el.scrollIntoView === 'function') {
    el.scrollIntoView({ block: 'center', behavior: reduce ? 'auto' : 'smooth' })
  }
  if (shouldMoveFocus(document.activeElement, document.body)) {
    el.focus({ preventScroll: true })
  } else {
    resetTabStart()
  }
}

/**
 * Chrome starts sequential Tab navigation near the scrolled-to content; reset the starting point
 * to the top of the document so the first Tab still lands on the skip link.
 */
function resetTabStart() {
  const body = document.body
  const had = body.hasAttribute('tabindex')
  if (!had) body.setAttribute('tabindex', '-1')
  body.focus({ preventScroll: true })
  if (!had) body.removeAttribute('tabindex')
}

const worlds = computed<World[]>(() => store.data?.worlds ?? [])

/** The skill the learner should play next (first without stars, else the one blocking progress). */
const nextSkillId = computed(() => playTargetSkillId(worlds.value))

// ---------------------------------------------------------------- views (cycle 34)
/** `world` = one world's map; `planets` / `map` by the account's choice; null until known. */
const view = computed<LearnViewPref | 'world'>(() => (props.worldKey ? 'world' : effectiveLearnView(auth.user?.learn_view)))
function setView(v: LearnViewPref) {
  if (view.value !== v) auth.setLearnView(v)
}

/** The world of `/learn/world/<key>` and its neighbours (unknown key: index -1). */
const around = computed(() => worldNeighbours(worlds.value, props.worldKey ?? ''))
const shownWorld = computed(() => (around.value.index >= 0 ? worlds.value[around.value.index] : null))
function showWorld(wi: number): boolean {
  if (view.value === 'map') return true
  return view.value === 'world' && wi === around.value.index
}

/** Where the rocket is: the furthest reached world neither completed nor skipped. */
const currentIndex = computed(() => currentWorldIndex(worlds.value))
const planets = computed<PlanetInfo[]>(() => worlds.value.map((w, i) => planetInfo(w, i === currentIndex.value)))

// ---------------------------------------------------------------- the space map's flight path
/** Measured from the planets on screen (labels may wrap): one dotted curve per hop. */
const spaceList = ref<HTMLElement | null>(null)
const trail = reactive<{ w: number; h: number; segs: { d: string; done: boolean }[] }>({ w: 0, h: 0, segs: [] })
function layoutTrail() {
  const ol = spaceList.value
  if (!ol) return
  const box = ol.getBoundingClientRect()
  const pts = Array.from(ol.querySelectorAll<HTMLElement>('.planet-figure')).map((f) => {
    const r = f.getBoundingClientRect()
    return { x: r.left + r.width / 2 - box.left, y: r.top + r.height / 2 - box.top }
  })
  trail.w = Math.round(box.width)
  trail.h = Math.round(box.height)
  trail.segs = trailSegments(pts).map((d, i) => ({ d, done: planets.value[i + 1]?.state !== 'locked' }))
}
let resizeObs: ResizeObserver | null = null
watch(spaceList, (el) => {
  resizeObs?.disconnect()
  if (!el) return
  nextTick(layoutTrail)
  if (typeof ResizeObserver === 'function') {
    resizeObs = new ResizeObserver(() => layoutTrail())
    resizeObs.observe(el)
  }
})
watch(planets, () => nextTick(layoutTrail))
onBeforeUnmount(() => resizeObs?.disconnect())

// "All worlds" (and any way back to the overview): give focus back to the planet of that world
onBeforeRouteLeave((to) => {
  if (props.worldKey && to.name === 'learn') planetReturn.key = props.worldKey
})
/** Focus (and show) the planet of the world the player came back from; true when done. */
function returnToPlanet(): boolean {
  const key = planetReturn.key
  planetReturn.key = null
  const el = key ? document.querySelector<HTMLElement>(`.planet[data-world-key="${key}"] .planet-link`) : null
  if (!el) return false
  if (typeof el.scrollIntoView === 'function') el.scrollIntoView({ block: 'center', behavior: 'auto' })
  el.focus({ preventScroll: true })
  return true
}

/** "World 5, Percentages and ratios, 12 of 18 stars, current world" (+ what the planet shows). */
function planetLabel(w: World, wi: number): string {
  const p = planets.value[wi]
  const parts = [t('learn.world', { n: wi + 1 }), l(w.title), t('planets.starsOf', { n: p.stars, total: p.maxStars })]
  if (p.state === 'current') parts.push(t('planets.stateCurrent'))
  else if (p.state === 'completed') parts.push(t('planets.stateCompleted'))
  else if (p.state === 'locked') parts.push(t('planets.stateLocked'))
  if (p.skipped) parts.push(t('exam.unlockedPill'))
  if (p.isNew) parts.push(t('learn.newPill'))
  let label = parts.join(', ')
  if (p.state === 'current') label += `. ${t('planets.continue')}`
  else if (p.state === 'locked') label += `. ${lockedHint(wi)}`
  if (p.state !== 'locked' && examOpen(wi)) label += `. ${t('planets.examHint')}`
  return label
}
/** "Finish world 4 to get here" / "… or skip it with its exam" (when that exam can be taken now). */
function lockedHint(wi: number): string {
  const prev = worlds.value[wi - 1]
  if (!prev) return t('learn.lockedWorld')
  return prev.exam?.available ? t('planets.lockedHintExam', { n: wi }) : t('planets.lockedHint', { n: wi })
}
/** The world can be skipped with its exam right now (reached, not completed, no cooldown). */
function examOpen(wi: number): boolean {
  return planets.value[wi]?.state !== 'locked' && !!worlds.value[wi]?.exam?.available
}
function neighbourLabel(kind: 'prev' | 'next', w: World): string {
  const n = worlds.value.indexOf(w) + 1
  return t(kind === 'prev' ? 'planets.prevLabel' : 'planets.nextLabel', { n, name: l(w.title) })
}

/** Overview: bring the current planet into view (centred, instantly) when it is not on screen. */
function scrollToPlanet(): boolean {
  const el = document.querySelector<HTMLElement>('.planet[data-state="current"] .planet-link')
  if (!el) return false
  const r = el.getBoundingClientRect()
  const header = document.querySelector('.header')?.getBoundingClientRect().bottom ?? 0
  const bar = document.querySelector('.header .nav')?.getBoundingClientRect()
  const bottom = bar && bar.height > 0 && bar.top > window.innerHeight / 2 ? bar.top : window.innerHeight
  const visible = r.top >= header + 8 && r.bottom <= bottom - 8
  if (!visible && typeof window.scrollTo === 'function') {
    const mid = header + (bottom - header) / 2
    window.scrollTo({ top: Math.max(0, window.scrollY + r.top + r.height / 2 - mid), behavior: 'auto' })
  }
  return true
}

/**
 * Keep the current planet in view while the content above the map settles: the daily challenge
 * card, the assigned strip and the mistakes card load on their own and push the map down. Each
 * time the page's size changes the planet is brought back, until the player scrolls, touches,
 * clicks or presses a key (never fight them), or after a few seconds.
 */
const KEEP_PLANET_MS = 6000
const USER_MOVES = ['wheel', 'touchstart', 'pointerdown', 'keydown'] as const
let stopKeeping: (() => void) | null = null
function keepPlanetInView() {
  stopKeeping?.()
  if (!scrollToPlanet()) return
  if (shouldMoveFocus(document.activeElement, document.body)) {
    document.querySelector<HTMLElement>('.planet[data-state="current"] .planet-link')?.focus({ preventScroll: true })
  } else resetTabStart()
  const root = document.querySelector('.learn')
  const ro = root && typeof ResizeObserver === 'function' ? new ResizeObserver(() => scrollToPlanet()) : null
  ro?.observe(root as Element)
  const stop = () => {
    ro?.disconnect()
    clearTimeout(timer)
    for (const e of USER_MOVES) window.removeEventListener(e, stop)
    stopKeeping = null
  }
  for (const e of USER_MOVES) window.addEventListener(e, stop, { passive: true })
  const timer = setTimeout(stop, KEEP_PLANET_MS)
  stopKeeping = stop
}
onBeforeUnmount(() => stopKeeping?.())

/**
 * A world's own map: scroll to the skill asked for (`?skill=<id>`, "Take me there") or the next
 * playable one, focus it, and mark a new world opened (going there opens it, like "Take me there").
 */
function enterWorld() {
  const w = shownWorld.value
  if (!w) return
  if (w.is_new) {
    w.is_new = false
    api.markContentOpened({ world_keys: [w.key] }).catch(() => undefined)
  }
  const asked = Number(route.query.skill)
  const id = Number.isInteger(asked) && w.skills.some((s) => s.id === asked) ? asked : worldScrollTarget(w, nextSkillId.value)
  const node = id != null ? document.querySelector<HTMLElement>(`.node[data-skill-id="${id}"]`) : null
  if (!node) {
    document.getElementById('world-nav-title')?.focus({ preventScroll: true })
    return
  }
  // The world's header and skip-exam card come first: stay at the top when the skill already shows
  // on the first screen, or scroll just enough to show the card's button when the skill is within a
  // screen after the card; else ("Take me there" too) bring the skill just below the sticky header
  // (the floating exam chip keeps the exam reachable then).
  const r = node.getBoundingClientRect()
  const header = document.querySelector('.header')?.getBoundingClientRect().bottom ?? 0
  const card = document.querySelector('.world .exam-card')?.getBoundingClientRect()
  const btn = document.querySelector('.world .exam-card .btn')?.getBoundingClientRect()
  // the visible bottom: above the phone tab bar when it is there (a fixed bar at the bottom)
  const bar = document.querySelector('.header .nav')?.getBoundingClientRect()
  const vh = bar && bar.top > window.innerHeight / 2 && bar.height > 0 ? bar.top : window.innerHeight
  const y0 = window.scrollY
  let top: number | null = null // page offset to scroll to; null = stay
  const askedFor = route.query.skill != null
  if (!askedFor && r.bottom <= vh - 80) top = null // the skill already shows: stay at the top
  else if (!askedFor && card && r.top - card.bottom < vh) {
    // the skill is within a screen after the card: keep the header and card, show the card's button
    if (btn && btn.bottom > vh - 16) top = y0 + Math.min(btn.bottom - vh + 24, card.top - header - 8)
  } else if (askedFor || r.bottom > vh - 80) top = y0 + r.top - header - 72 // far down: bring the skill up (the exam chip floats)
  if (top != null && top > 0 && typeof window.scrollTo === 'function') {
    window.scrollTo({ top, behavior: prefersReducedMotion() ? 'auto' : 'smooth' })
  }
  // every way in (a planet, a deep link, the post-exam redirect, "Take me there"): on the skill
  node.focus({ preventScroll: true })
}

/**
 * "Skip this world with an exam" stays reachable on a world's map: a floating chip while the exam
 * card is out of view (always, where IntersectionObserver is missing).
 */
const examCardShown = ref(false)
const examChip = computed(() => view.value === 'world' && !!shownWorld.value?.exam?.available && !examCardShown.value)
let examObs: IntersectionObserver | null = null
watch(
  () => [view.value, shownWorld.value?.key, store.data] as const,
  () =>
    nextTick(() => {
      examObs?.disconnect()
      const card = view.value === 'world' ? document.querySelector('.world .exam-card') : null
      if (!card || typeof IntersectionObserver !== 'function') return
      examObs = new IntersectionObserver((es) => (examCardShown.value = es.some((e) => e.isIntersecting)))
      examObs.observe(card)
    }),
  { immediate: true },
)
onBeforeUnmount(() => examObs?.disconnect())

/** Swipe left / right on a world's map: next / previous world. */
let touch: { x: number; y: number } | null = null
function onTouchStart(e: TouchEvent) {
  const p = e.touches[0]
  touch = e.touches.length === 1 && p ? { x: p.clientX, y: p.clientY } : null
}
function onTouchEnd(e: TouchEvent) {
  const p = e.changedTouches[0]
  if (!touch || !p) return
  const dir = swipeDirection(p.clientX - touch.x, p.clientY - touch.y)
  touch = null
  const to = dir < 0 ? around.value.prev : dir > 0 ? around.value.next : null
  if (to) router.push({ name: 'learn-world', params: { worldKey: to.key } })
}

const themes = computed(() => worlds.value.map((w, i) => worldTheme(w.key, i)))
/** Illustrated map per world (generic for worlds this build doesn't know). */
const scenes = computed(() => worlds.value.map((w) => worldScene(w.key)))
const COL_W = MAP.COL_W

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
/** A map node's name starts with what it shows (its number, "Lesson"), so voice control users can say it (WCAG 2.5.3). */
function nodeAria(s: Skill, si: number): string {
  const play = s.unlocked && s.id === nextSkillId.value ? `${t('lesson.open')}: ` : ''
  const fresh = s.is_new ? `${t('learn.newSkill')}: ` : ''
  return `${si + 1}. ${play}${fresh}${skillAria(s)}`
}
</script>

<template>
  <div class="learn" :class="{ 'learn-one': view === 'world' }" :data-view="view ?? undefined">
    <!-- the banner is at the top and the page is usually scrolled far below it -->
    <OfflinePill />
    <template v-if="view !== 'world'">
      <header class="learn-head">
        <h1>{{ auth.user ? t('learn.greeting', { name: auth.user.username }) : t('learn.title') }}</h1>
        <p class="intro">{{ t('learn.intro') }}</p>
      </header>

      <!-- cycle 41: offline practice (no connection, or results waiting to be checked) -->
      <OfflineBanner />

      <!-- cycle 36: the weekly goal (from the session user: renders with the page, no late push) -->
      <WeeklyGoalCard v-if="auth.user" />

      <!-- cycle 34: "Planets | Map", remembered on the account -->
      <div v-if="view && worlds.length" class="view-switch" role="group" :aria-label="t('planets.switchLabel')" data-testid="view-switch">
        <button type="button" class="vs-btn" :aria-pressed="view === 'planets'" data-testid="view-planets" @click="setView('planets')">
          <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
            <circle cx="12" cy="12" r="6.5" fill="currentColor" />
            <ellipse cx="12" cy="12" rx="11" ry="3.6" fill="none" stroke="currentColor" stroke-width="1.8" transform="rotate(-18 12 12)" />
          </svg>
          {{ t('planets.viewPlanets') }}
        </button>
        <button type="button" class="vs-btn" :aria-pressed="view === 'map'" data-testid="view-map" @click="setView('map')">
          <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
            <path d="M3 6l6-2.5 6 2.5 6-2.5v14.5l-6 2.5-6-2.5-6 2.5z M9 3.5v14.5 M15 6v14.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" />
          </svg>
          {{ t('planets.viewMap') }}
        </button>
      </div>

      <!-- cycle 33: open assignments from the pupil's classes -->
      <AssignedStrip v-if="auth.user" />
      <template v-if="auth.user">
        <SuggestionNotice
          :hold="currentNotice !== 'suggestion'"
          @settled="onNoticeSettled('suggestion', $event)"
          @closed="onNoticeClosed('suggestion')"
        />
        <ContentUpdateNotice
          :hold="currentNotice !== 'content'"
          @settled="onNoticeSettled('content', $event)"
          @closed="onNoticeClosed('content')"
          @go="goToUpdate"
        />
      </template>
      <DailyCard />
      <MistakesCard />
    </template>

    <!-- cycle 34: one world's map, `/learn/world/<key>` -->
    <template v-else>
      <div class="world-nav">
        <RouterLink :to="{ name: 'learn' }" class="btn btn-ghost wn-back" data-testid="world-back">
          <span aria-hidden="true">←</span> {{ t('planets.back') }}
        </RouterLink>
        <h1 id="world-nav-title" class="wn-title" tabindex="-1">
          {{ shownWorld ? t('planets.worldOf', { n: around.index + 1, total: worlds.length }) : t('learn.title') }}
        </h1>
      </div>
      <nav v-if="shownWorld" class="world-steps" :aria-label="t('planets.navLabel')">
        <RouterLink
          v-if="around.prev"
          :to="{ name: 'learn-world', params: { worldKey: around.prev.key } }"
          class="btn btn-ghost ws-btn ws-prev"
          :aria-label="neighbourLabel('prev', around.prev)"
          data-testid="world-prev"
        >
          <span aria-hidden="true">‹</span> {{ t('learn.world', { n: around.index }) }}
        </RouterLink>
        <RouterLink
          v-if="around.next"
          :to="{ name: 'learn-world', params: { worldKey: around.next.key } }"
          class="btn btn-ghost ws-btn ws-next"
          :aria-label="neighbourLabel('next', around.next)"
          data-testid="world-next"
        >
          {{ t('learn.world', { n: around.index + 2 }) }} <span aria-hidden="true">›</span>
        </RouterLink>
      </nav>
      <OfflineBanner />
      <p v-if="store.data && !shownWorld" class="card" data-testid="world-not-found">{{ t('planets.notFound') }}</p>
      <div v-if="examChip && shownWorld" class="exam-chip-wrap">
        <RouterLink :to="{ name: 'exam', params: { worldKey: shownWorld.key } }" class="exam-chip" data-testid="world-exam-chip">
          <span aria-hidden="true">🎓</span> {{ t('exam.cardTitle') }}
        </RouterLink>
      </div>
    </template>

    <!-- cycle 36: "your shield saved your streak", once (floats: never moves the planets) -->
    <ShieldNotice v-if="auth.user" />

    <div class="toast-wrap" aria-live="polite">
      <Transition name="toast">
        <p v-if="hint" class="toast" role="status">
          <span aria-hidden="true">🔒</span> {{ hint }}
        </p>
      </Transition>
    </div>

    <div v-if="store.loading && !store.data" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <ErrorAlert v-else-if="store.error && !store.data && !isOffline" :error="store.error" retry @retry="store.load(true)" />
    <p v-else-if="worlds.length === 0 && !isOffline" class="card">{{ t('learn.empty') }}</p>

    <!-- cycle 34: the overview, a space map with one planet per world along a flight path -->
    <section v-if="view === 'planets' && worlds.length" class="space" aria-labelledby="planets-title" data-testid="planets">
      <h2 id="planets-title" class="sr-only">{{ t('planets.gridTitle') }}</h2>
      <div class="space-inner">
        <svg v-if="trail.segs.length" class="space-trail" :width="trail.w" :height="trail.h" :viewBox="`0 0 ${trail.w} ${trail.h}`" aria-hidden="true" focusable="false">
          <path v-for="(sg, i) in trail.segs" :key="`g${i}`" :d="sg.d" class="trail-glow" :class="{ done: sg.done }" />
          <path v-for="(sg, i) in trail.segs" :key="`t${i}`" :d="sg.d" class="trail" :class="{ done: sg.done }" data-testid="trail-seg" />
        </svg>
        <ol ref="spaceList" class="space-list">
          <li
            v-for="(w, wi) in worlds"
            :key="w.id"
            class="planet"
            :class="[`theme-${themes[wi].name}`, `planet-${planets[wi].state}`, `slot-${spaceSlot(wi)}`, `size-${planetSize(wi, planets[wi].state)}`]"
            :data-state="planets[wi].state"
            :data-world-key="w.key"
          >
            <RouterLink
              :to="{ name: 'learn-world', params: { worldKey: w.key } }"
              class="planet-link"
              :aria-label="planetLabel(w, wi)"
              data-testid="planet"
            >
              <span class="planet-figure">
                <PlanetArt :scene="scenes[wi]" :state="planets[wi].state" :percent="planets[wi].percent" :rocket="planets[wi].state === 'current'" />
                <span v-if="planets[wi].state === 'locked'" class="planet-badge planet-lock" data-testid="planet-lock">
                  <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">
                    <rect x="5" y="10" width="14" height="10" rx="2.5" fill="currentColor" />
                    <path d="M8 10V7.5a4 4 0 0 1 8 0V10" fill="none" stroke="currentColor" stroke-width="2.4" />
                  </svg>
                </span>
                <span v-else-if="planets[wi].state === 'completed'" class="planet-badge planet-medal" :title="t('planets.completed')" data-testid="planet-medal">
                  <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true" focusable="false">
                    <path d="M7 2h4l2 6H9zM13 2h4l-2 6h-4z" fill="#e0344f" />
                    <circle cx="12" cy="15" r="7" fill="#ffc61a" stroke="#c48f00" stroke-width="1.6" />
                    <path d="M12 11l1.2 2.5 2.7.3-2 1.8.6 2.7-2.5-1.4-2.5 1.4.6-2.7-2-1.8 2.7-.3z" fill="#fff6cc" />
                  </svg>
                </span>
              </span>
              <span class="planet-label">
                <span v-if="planets[wi].isNew || planets[wi].skipped" class="planet-pills">
                  <span v-if="planets[wi].isNew" class="pill new-pill" data-testid="planet-new">{{ t('learn.newPill') }}</span>
                  <span v-if="planets[wi].skipped" class="pill exam-pill" data-testid="planet-skipped">🎓 {{ t('exam.unlockedPill') }}</span>
                </span>
                <span class="planet-num">{{ t('learn.world', { n: wi + 1 }) }}</span>
                <span class="planet-name">{{ l(w.title) }}</span>
                <span class="planet-stars">
                  <span aria-hidden="true">★</span> {{ t('planets.starsShort', { n: planets[wi].stars, total: planets[wi].maxStars }) }}
                </span>
                <span v-if="planets[wi].state === 'current'" class="planet-tag" data-testid="planet-continue">{{ t('planets.continue') }}</span>
                <span v-if="planets[wi].state === 'locked'" class="planet-hint">{{ lockedHint(wi) }}</span>
                <span v-else-if="examOpen(wi)" class="planet-hint" data-testid="planet-exam-hint">{{ t('planets.examHint') }}</span>
              </span>
            </RouterLink>
            <span v-if="decoFor(wi)" class="space-deco" :class="[`deco-${decoFor(wi)}`, onLeft(wi) ? 'deco-right' : 'deco-left']" aria-hidden="true" data-testid="space-deco">
              <svg viewBox="0 0 80 60" width="80" height="60" focusable="false">
                <g v-if="decoFor(wi) === 'galaxy'">
                  <ellipse cx="40" cy="30" rx="34" ry="12" class="gx-halo" transform="rotate(-20 40 30)" />
                  <path d="M40 30c10-8 22-4 24 2M40 30c-10 8-22 4-24-2M40 30c4-9 0-15-8-16M40 30c-4 9 0 15 8 16" class="gx-arm" transform="rotate(-20 40 30)" />
                  <circle cx="40" cy="30" r="4" class="gx-core" />
                </g>
                <g v-else-if="decoFor(wi) === 'comet'">
                  <path d="M6 52 L58 18 L62 24 Z" class="cm-tail" />
                  <circle cx="62" cy="20" r="6" class="cm-head" />
                </g>
                <g v-else-if="decoFor(wi) === 'nebula'">
                  <circle cx="30" cy="32" r="18" class="nb-a" />
                  <circle cx="48" cy="26" r="15" class="nb-b" />
                  <circle cx="44" cy="40" r="12" class="nb-c" />
                </g>
                <g v-else-if="decoFor(wi) === 'ringed'">
                  <circle cx="40" cy="30" r="11" class="rg-body" />
                  <ellipse cx="40" cy="30" rx="24" ry="6" class="rg-ring" transform="rotate(-15 40 30)" />
                </g>
                <g v-else>
                  <circle v-for="p in [[16, 20], [30, 12], [44, 22], [58, 14], [26, 36], [50, 40], [66, 32], [38, 48]]" :key="`${p[0]}-${p[1]}`" :cx="p[0]" :cy="p[1]" r="1.8" class="cl-star" />
                </g>
              </svg>
            </span>
          </li>
        </ol>
      </div>
    </section>

    <div v-if="view === 'map' || view === 'world'" class="worlds" @touchstart.passive="view === 'world' && onTouchStart($event)" @touchend="view === 'world' && onTouchEnd($event)">
      <template v-for="(w, wi) in worlds" :key="w.id">
      <section
        v-if="showWorld(wi)"
        class="world"
        :class="[`theme-${themes[wi].name}`, `scene-${scenes[wi]}`, { locked: !w.unlocked }]"
        :aria-labelledby="`world-${w.id}`"
        :data-scene="scenes[wi]"
      >
        <WorldBanner :scene="scenes[wi]" />
        <header class="world-head" :data-icon="themes[wi].icon">
          <div class="world-badge" :class="{ 'badge-long': themes[wi].icon.length > 2, 'badge-xl': themes[wi].icon.length > 3 }" aria-hidden="true">
            {{ themes[wi].icon }}
          </div>
          <div class="world-text">
            <p class="world-kicker">
              {{ t('learn.world', { n: wi + 1 }) }}
              <span v-if="!w.unlocked" class="pill lock-pill">🔒 {{ t('learn.locked') }}</span>
              <span v-if="w.unlocked_by_exam" class="pill exam-pill" data-testid="exam-unlocked">🎓 {{ t('exam.unlockedPill') }}</span>
              <span v-if="w.is_new" class="pill new-pill" data-testid="new-world" :title="t('learn.newWorld')">{{ t('learn.newPill') }}</span>
            </p>
            <h2 :id="`world-${w.id}`" tabindex="-1">{{ l(w.title) }}</h2>
            <p class="world-desc">{{ l(w.description) }}</p>
            <p class="world-stars">
              <RewardIcon :kind="rewardFor(w.key)" :size="18" class="world-reward" />
              {{ t('learn.worldStars', { n: worldStars(w), total: w.skills.length * 3 }) }}
            </p>
            <p v-if="!w.unlocked" class="world-locked-hint">{{ t('learn.lockedWorld') }}</p>
          </div>
        </header>
        <ExamCard
          v-if="w.exam"
          :exam="w.exam"
          :world-number="wi + 1"
          :other-world-number="worldNumberOf(w.exam.active_exam?.world_key)"
          @expired="store.load(true)"
        />

        <div class="map">
          <WorldScenery :scene="scenes[wi]" :count="w.skills.length" />
          <div class="path">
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
                :class="`col-${nodeCol(si)}`"
              >
                <RouterLink
                  v-if="s.unlocked"
                  :to="{ name: 'lesson', params: { skillId: s.id } }"
                  class="node"
                  :class="{ next: s.id === nextSkillId, mastered: s.stars >= 3 }"
                  :data-skill-id="s.id"
                  :aria-label="nodeAria(s, si)"
                >
                  <span class="node-num" aria-hidden="true">{{ si + 1 }}</span>{{ ' ' }}<span v-if="s.id === nextSkillId" class="next-tag" aria-hidden="true">{{ t('lesson.open') }}</span>
                </RouterLink>
                <button
                  v-else
                  type="button"
                  class="node node-locked"
                  :data-skill-id="s.id"
                  :aria-label="nodeAria(s, si)"
                  @click="showLocked(lockedKind(w))"
                >
                  <svg viewBox="0 0 24 24" width="28" height="28" aria-hidden="true">
                    <rect x="5" y="10" width="14" height="10" rx="2.5" fill="currentColor" />
                    <path d="M8 10V7.5a4 4 0 0 1 8 0V10" fill="none" stroke="currentColor" stroke-width="2.4" />
                  </svg>
                </button>
                <div class="node-label" aria-hidden="true">
                  <span v-if="s.is_new" class="new-tag" data-testid="new-skill">{{ t('learn.newPill') }}</span>
                  <span class="node-title">{{ l(s.title) }}</span>
                  <span class="node-meta">
                    <StarRow :stars="s.stars" :size="18" :world="w.key" />
                    <span v-if="s.best_time_ms != null" class="node-time">⏱ {{ formatDuration(s.best_time_ms) }}</span>
                  </span>
                </div>
              </li>
            </ol>
          </div>
        </div>
      </section>
      </template>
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
  color: var(--c-card);
  padding: 0.75rem 1.1rem;
  border-radius: 14px;
  font-weight: 700;
  box-shadow: 0 10px 30px rgba(var(--shadow-rgb), 0.3);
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
/*
 * World colour themes (classes, not inline styles: CSP style-src 'self').
 *  --w-main   paths, decorations       --w-node   node fill (white number on it: ≥ 3:1, large text)
 *  --w-shadow node 3D edge             --w-soft   tinted surface   --w-dark text on soft / card (AA)
 * tests/theme.spec.ts checks the contrast of these in both themes.
 */
.world,
.theme-violet {
  --w-main: #5b3df5;
  --w-node: #5b3df5;
  --w-shadow: #3a22b8;
  --w-soft: #ece8ff;
  --w-dark: #3a22b8;
}
.theme-teal {
  --w-main: #0fb5a6;
  --w-node: #0b8f83;
  --w-shadow: #075f57;
  --w-soft: #dcf6f3;
  --w-dark: #086e65;
}
.theme-orange {
  --w-main: #ff8a1f;
  --w-node: #d9600a;
  --w-shadow: #8f3d00;
  --w-soft: #fff0e0;
  --w-dark: #9a4c00;
}
.theme-pink {
  --w-main: #ff4f8b;
  --w-node: #e0306e;
  --w-shadow: #9c1146;
  --w-soft: #ffe4ee;
  --w-dark: #b3164f;
}
.theme-green {
  --w-main: #12a150;
  --w-node: #12a150;
  --w-shadow: #0b6b35;
  --w-soft: #dcf8e7;
  --w-dark: #0b6b35;
}
.theme-blue {
  --w-main: #1f7ae0;
  --w-node: #1f7ae0;
  --w-shadow: #1456a3;
  --w-soft: #e0eeff;
  --w-dark: #1456a3;
}
.theme-plum {
  --w-main: #a23cc8;
  --w-node: #8e2bb3;
  --w-shadow: #5c1477;
  --w-soft: #f6e6fc;
  --w-dark: #6e1d8c;
}
.theme-ochre {
  --w-main: #e0a106;
  --w-node: #a86400;
  --w-shadow: #6b4000;
  --w-soft: #fff3d6;
  --w-dark: #7d4a00;
}
.theme-crimson {
  --w-main: #e0344f;
  --w-node: #c8243f;
  --w-shadow: #7f1023;
  --w-soft: #ffe3e8;
  --w-dark: #9c1830;
}
.theme-cyan {
  --w-main: #0aa2c8;
  --w-node: #0a7f9e;
  --w-shadow: #054e62;
  --w-soft: #dcf4fb;
  --w-dark: #065c73;
}
.theme-indigo {
  --w-main: #4a4fd8;
  --w-node: #3d42c2;
  --w-shadow: #23267a;
  --w-soft: #e6e7ff;
  --w-dark: #2c3096;
}
.theme-magenta {
  --w-main: #d63ca0;
  --w-node: #b0257a;
  --w-shadow: #6a0e45;
  --w-soft: #fde4f3;
  --w-dark: #8f1a62;
}
.theme-navy {
  --w-main: #2c5fa8;
  --w-node: #24508f;
  --w-shadow: #12284a;
  --w-soft: #e3ecf8;
  --w-dark: #1d3d70;
}
.theme-copper {
  --w-main: #b9552c;
  --w-node: #a34a25;
  --w-shadow: #5a2510;
  --w-soft: #fbe9df;
  --w-dark: #8a3a18;
}
.theme-olive {
  --w-main: #6f8a1f;
  --w-node: #566c14;
  --w-shadow: #2c380a;
  --w-soft: #eef4d8;
  --w-dark: #46580f;
}
.theme-slate {
  --w-main: #4f6f96;
  --w-node: #3c5878;
  --w-shadow: #1c2a3c;
  --w-soft: #e4ebf4;
  --w-dark: #2f4562;
}
.theme-umber {
  --w-main: #8a5f3a;
  --w-node: #6e4a2a;
  --w-shadow: #3a2412;
  --w-soft: #f3e9de;
  --w-dark: #573a20;
}
.theme-petrol {
  --w-main: #2f7d86;
  --w-node: #1f5f68;
  --w-shadow: #0e343a;
  --w-soft: #e0f0f2;
  --w-dark: #17505a;
}
:root[data-theme='dark'] .world,
:root[data-theme='dark'] .theme-violet {
  --w-main: #8b74ff;
  --w-node: #5b3df5;
  --w-shadow: #2a1a8a;
  --w-soft: #2a2560;
  --w-dark: #c4b8ff;
}
:root[data-theme='dark'] .theme-teal {
  --w-main: #22c7b7;
  --w-node: #0b8f83;
  --w-shadow: #054b45;
  --w-soft: #0f3633;
  --w-dark: #7fe9de;
}
:root[data-theme='dark'] .theme-orange {
  --w-main: #ff9a3d;
  --w-node: #c85a08;
  --w-shadow: #6b2e00;
  --w-soft: #3d2610;
  --w-dark: #ffc08a;
}
:root[data-theme='dark'] .theme-pink {
  --w-main: #ff5c96;
  --w-node: #d22a66;
  --w-shadow: #7a0d37;
  --w-soft: #431a30;
  --w-dark: #ffa8c9;
}
:root[data-theme='dark'] .theme-green {
  --w-main: #2fc472;
  --w-node: #11924a;
  --w-shadow: #075229;
  --w-soft: #123826;
  --w-dark: #8ef0b7;
}
:root[data-theme='dark'] .theme-blue {
  --w-main: #4a9bff;
  --w-node: #1f6fd0;
  --w-shadow: #0f4485;
  --w-soft: #13294a;
  --w-dark: #9cc8ff;
}
:root[data-theme='dark'] .theme-plum {
  --w-main: #c77ae6;
  --w-node: #8e2bb3;
  --w-shadow: #4a0f61;
  --w-soft: #33173f;
  --w-dark: #e3b5f5;
}
:root[data-theme='dark'] .theme-ochre {
  --w-main: #f2b632;
  --w-node: #a05e00;
  --w-shadow: #5a3500;
  --w-soft: #3a2c0e;
  --w-dark: #ffd27a;
}
:root[data-theme='dark'] .theme-crimson {
  --w-main: #ff5c75;
  --w-node: #b81f39;
  --w-shadow: #5e0a18;
  --w-soft: #3d1520;
  --w-dark: #ffadba;
}
:root[data-theme='dark'] .theme-cyan {
  --w-main: #2cc6eb;
  --w-node: #0a7590;
  --w-shadow: #043b4a;
  --w-soft: #0e3340;
  --w-dark: #8fe3f7;
}
:root[data-theme='dark'] .theme-indigo {
  --w-main: #858aff;
  --w-node: #3d42c2;
  --w-shadow: #1c1f66;
  --w-soft: #22244f;
  --w-dark: #c2c4ff;
}
:root[data-theme='dark'] .theme-magenta {
  --w-main: #f06bc0;
  --w-node: #a8236f;
  --w-shadow: #560a37;
  --w-soft: #3d1630;
  --w-dark: #ffadd9;
}
:root[data-theme='dark'] .theme-navy {
  --w-main: #7ea8ec;
  --w-node: #2c5fa8;
  --w-shadow: #0f1f3d;
  --w-soft: #172440;
  --w-dark: #b5cdf5;
}
:root[data-theme='dark'] .theme-copper {
  --w-main: #f0a07a;
  --w-node: #b9552c;
  --w-shadow: #4a1e0c;
  --w-soft: #3a2018;
  --w-dark: #ffc4a6;
}
:root[data-theme='dark'] .theme-olive {
  --w-main: #b6d05a;
  --w-node: #566c14;
  --w-shadow: #222c06;
  --w-soft: #283014;
  --w-dark: #d8ec98;
}
:root[data-theme='dark'] .theme-slate {
  --w-main: #8fb0dc;
  --w-node: #3c5878;
  --w-shadow: #142030;
  --w-soft: #1e2a3a;
  --w-dark: #c4d8f2;
}
:root[data-theme='dark'] .theme-umber {
  --w-main: #d3a679;
  --w-node: #6e4a2a;
  --w-shadow: #2a1a0c;
  --w-soft: #33261a;
  --w-dark: #f0d3b3;
}
:root[data-theme='dark'] .theme-petrol {
  --w-main: #63bcc7;
  --w-node: #1f5f68;
  --w-shadow: #08262b;
  --w-soft: #14313a;
  --w-dark: #b5e3ea;
}

/*
 * Map scenes: ground colours and the path's look (dirt track with stepping stones, sandy bank,
 * tractor track, cobbles, market carpet, rope trail). Light first, then the night versions.
 */
.world {
  --g1: color-mix(in srgb, var(--w-soft) 60%, var(--c-card));
  --g2: var(--w-soft);
  --path-bg: color-mix(in srgb, var(--w-soft) 70%, var(--c-card));
  --path-dot: var(--c-locked);
  --path-dash: 2 14;
}
.scene-meadow {
  --g1: #eef9e4;
  --g2: #dcf2cc;
  --path-bg: #ecd9ab;
  --path-dot: #b3a98f;
  --path-dash: 9 11;
}
.scene-river {
  --g1: #e8f7e6;
  --g2: #d3efd6;
  --path-bg: #f3e4b9;
  --path-dot: #c9ad70;
  --path-dash: 3 10;
}
.scene-orchard {
  --g1: #f8f5dc;
  --g2: #e9f2c8;
  --path-bg: #dcc298;
  --path-dot: #a57c4c;
  --path-dash: 3 6;
}
.scene-bakery {
  --g1: #fff6ea;
  --g2: #ffe9dc;
  --path-bg: #efdcc6;
  --path-dot: #c8a37c;
  --path-dash: 12 5;
}
.scene-market {
  --g1: #eefaf3;
  --g2: #fff1e0;
  --path-bg: #ffc9d6;
  --path-dot: #e0a100;
  --path-dash: 2 9;
}
.scene-mountain {
  --g1: #e4efff;
  --g2: #f0f5ff;
  --path-bg: #e1e5f4;
  --path-dot: #8d7a66;
  --path-dash: 6 7;
}
.scene-workshop {
  --g1: #fbf1e1;
  --g2: #f3e2c6;
  --path-bg: #e2c79d;
  --path-dot: #a77a4a;
  --path-dash: 10 6;
}
.scene-builder {
  --g1: #eef6fd;
  --g2: #dcecfb;
  --path-bg: #c4dcf2;
  --path-dot: #3d7fbf;
  --path-dash: 14 6;
}
.scene-city {
  --g1: #f4f2f9;
  --g2: #e7e4f0;
  --path-bg: #cfcadc;
  --path-dot: #f2b705;
  --path-dash: 14 10;
}
.scene-coast {
  --g1: #fdf5df;
  --g2: #e2f3f9;
  --path-bg: #efdcae;
  --path-dot: #b48a4a;
  --path-dash: 4 8;
}
.scene-observatory {
  --g1: #eeecfb;
  --g2: #dfe2f7;
  --path-bg: #cfd2ef;
  --path-dot: #6a5acd;
  --path-dash: 2 10;
}
.scene-fairground {
  --g1: #fff2f8;
  --g2: #eaf6ff;
  --path-bg: #f8d3e6;
  --path-dot: #e8336f;
  --path-dash: 8 8;
}
.scene-harbour {
  --g1: #eaf6fd;
  --g2: #d6ecfa;
  --path-bg: #b9dcf3;
  --path-dot: #2c5fa8;
  --path-dash: 10 6;
}
.scene-summit {
  --g1: #fdf3ec;
  --g2: #eef4fa;
  --path-bg: #f2cdb8;
  --path-dot: #b9552c;
  --path-dash: 4 10;
}
.scene-delta {
  --g1: #f3f7e4;
  --g2: #e4f2f4;
  --path-bg: #d9e4b0;
  --path-dot: #566c14;
  --path-dash: 12 5;
}
.scene-castle {
  --g1: #eef2f7;
  --g2: #e6eee2;
  --path-bg: #d4dbe6;
  --path-dot: #3c5878;
  --path-dash: 8 8;
}
.scene-mine {
  --g1: #faf3ea;
  --g2: #f2e6d6;
  --path-bg: #e3cdb2;
  --path-dot: #6e4a2a;
  --path-dash: 4 9;
}
.scene-gliders {
  --g1: #eef7f9;
  --g2: #e2f1ec;
  --path-bg: #c4dfe2;
  --path-dot: #1f5f68;
  --path-dash: 10 6;
}
:root[data-theme='dark'] .world {
  --path-bg: color-mix(in srgb, var(--w-soft) 80%, #000);
}
:root[data-theme='dark'] .scene-meadow {
  --g1: #15223a;
  --g2: #142f2a;
  --path-bg: #3d3626;
  --path-dot: #6d6588;
}
:root[data-theme='dark'] .scene-river {
  --g1: #13213a;
  --g2: #12302b;
  --path-bg: #423a28;
  --path-dot: #8a7444;
}
:root[data-theme='dark'] .scene-orchard {
  --g1: #1c1d34;
  --g2: #1f2a24;
  --path-bg: #47392a;
  --path-dot: #7d5a36;
}
:root[data-theme='dark'] .scene-bakery {
  --g1: #221a36;
  --g2: #2a1d33;
  --path-bg: #3d3046;
  --path-dot: #7a6070;
}
:root[data-theme='dark'] .scene-market {
  --g1: #15243a;
  --g2: #2a1d30;
  --path-bg: #4f2340;
  --path-dot: #b88a1a;
}
:root[data-theme='dark'] .scene-mountain {
  --g1: #121a3c;
  --g2: #16204a;
  --path-bg: #33395f;
  --path-dot: #8a7a6a;
}
:root[data-theme='dark'] .scene-workshop {
  --g1: #1f1a2e;
  --g2: #2a2030;
  --path-bg: #4a3a2a;
  --path-dot: #8a6a44;
}
:root[data-theme='dark'] .scene-builder {
  --g1: #0f2240;
  --g2: #12284a;
  --path-bg: #1e3a62;
  --path-dot: #6aa8e8;
}
:root[data-theme='dark'] .scene-city {
  --g1: #1c1a2c;
  --g2: #24213a;
  --path-bg: #3a3652;
  --path-dot: #e0b040;
}
:root[data-theme='dark'] .scene-coast {
  --g1: #13233a;
  --g2: #172d45;
  --path-bg: #423b2c;
  --path-dot: #b08850;
}
:root[data-theme='dark'] .scene-fairground {
  --g1: #1e1126;
  --g2: #141a36;
  --path-bg: #4a2240;
  --path-dot: #ff7ab0;
}
:root[data-theme='dark'] .scene-harbour {
  --g1: #0e1a33;
  --g2: #10223f;
  --path-bg: #1d3a62;
  --path-dot: #7ea8ec;
}
:root[data-theme='dark'] .scene-summit {
  --g1: #1c1426;
  --g2: #141c2e;
  --path-bg: #4a2c22;
  --path-dot: #f0a07a;
}
:root[data-theme='dark'] .scene-delta {
  --g1: #161c10;
  --g2: #0f1d22;
  --path-bg: #34401a;
  --path-dot: #b6d05a;
}
:root[data-theme='dark'] .scene-castle {
  --g1: #121826;
  --g2: #141e1a;
  --path-bg: #2c3a50;
  --path-dot: #8fb0dc;
}
:root[data-theme='dark'] .scene-mine {
  --g1: #1c140d;
  --g2: #241a10;
  --path-bg: #45331f;
  --path-dot: #d3a679;
}
:root[data-theme='dark'] .scene-gliders {
  --g1: #0f1a20;
  --g2: #122420;
  --path-bg: #234048;
  --path-dot: #63bcc7;
}
:root[data-theme='dark'] .scene-observatory {
  --g1: #0e0f2e;
  --g2: #151742;
  --path-bg: #2b2d5c;
  --path-dot: #a99bff;
}

.world {
  background: var(--c-card);
  border-radius: 24px;
  border: 3px solid var(--w-soft);
  box-shadow: var(--shadow);
  overflow: hidden;
  min-width: 0;
  max-width: 100%;
}
.world-head {
  position: relative;
  /* Clip only sideways (the watermark); the badge rises into the banner above unclipped (cycle 10). */
  overflow-x: clip;
  overflow-y: visible;
  display: flex;
  gap: 1rem;
  padding: 1rem 1.25rem 1.25rem;
  background: linear-gradient(180deg, var(--g1), var(--c-card) 85%);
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
  opacity: 0.08;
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
  margin-top: -2.4rem;
  border-radius: 18px;
  display: grid;
  place-items: center;
  font-size: 1.7rem;
  font-weight: 900;
  color: #fff;
  background: var(--w-node);
  border: 3px solid var(--c-card);
  box-shadow: 0 4px 0 var(--w-shadow);
  position: relative;
  z-index: 1;
}
.world-badge.badge-long {
  font-size: 1.15rem;
  letter-spacing: -0.02em;
}
.world-badge.badge-xl {
  font-size: 1rem;
  letter-spacing: -0.04em;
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
  background: var(--c-locked-soft);
  color: var(--c-ink-soft);
}
.world-head h2 {
  margin: 0.1rem 0 0.25rem;
  scroll-margin-top: 96px;
}
.world-head h2:focus {
  outline: none;
}
.exam-pill {
  text-transform: none;
  letter-spacing: 0;
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
/* "New" (cycle 24): a word on a pill, never colour alone; same look on the header and the nodes */
.new-pill,
.new-tag {
  text-transform: uppercase;
  letter-spacing: 0.05em;
  font-weight: 900;
  background: var(--c-yellow);
  color: var(--c-on-yellow);
  border: 2px solid var(--c-on-yellow);
}
.new-tag {
  font-size: 0.7rem;
  line-height: 1.2;
  padding: 0 0.45rem;
  border-radius: 999px;
}
.world-desc {
  color: var(--c-ink-soft);
  margin: 0 0 0.35rem;
}
.world-stars {
  margin: 0;
  font-weight: 800;
  color: var(--c-yellow-ink);
}
.world-reward {
  vertical-align: -3px;
}
.world-locked-hint {
  margin: 0.5rem 0 0;
  font-size: 0.92rem;
  color: var(--c-ink-soft);
}
.world.locked .world-badge {
  background: var(--c-locked-badge);
  box-shadow: 0 4px 0 var(--c-locked-badge-shadow);
}
.world.locked :deep(.banner),
.world.locked :deep(.scenery) {
  opacity: 0.5;
}

/* The map: scenery behind, the 300px path column centred on top. */
.map {
  position: relative;
  overflow: hidden;
  /* the 600px scenery SVGs are clipped to the map and never widen the page (320/360px phones) */
  contain: paint;
  max-width: 100%;
  /* a cheap ground texture (CSS gradient, no extra nodes) over the scene's ground colours */
  background-image: var(--g-tex), linear-gradient(180deg, var(--g1), var(--g2));
  background-size: var(--g-tex-size), auto;
  padding-bottom: 0.5rem;
}
.world {
  --g-tex: radial-gradient(circle, color-mix(in srgb, var(--w-main) 14%, transparent) 1.5px, transparent 2px);
  --g-tex-size: 28px 28px;
}
.scene-meadow,
.scene-river {
  --g-tex: radial-gradient(circle at 30% 40%, rgba(40, 130, 60, 0.13) 1.6px, transparent 2.2px);
  --g-tex-size: 24px 24px;
}
.scene-orchard {
  --g-tex: repeating-linear-gradient(90deg, rgba(150, 130, 40, 0.09) 0 3px, transparent 3px 26px);
  --g-tex-size: auto;
}
.scene-bakery {
  --g-tex: radial-gradient(ellipse 5px 3.5px, rgba(200, 140, 100, 0.16) 90%, transparent 100%);
  --g-tex-size: 22px 16px;
}
.scene-market {
  --g-tex: repeating-conic-gradient(rgba(255, 255, 255, 0.4) 0 25%, transparent 0 50%);
  --g-tex-size: 40px 40px;
}
.scene-mountain {
  --g-tex: linear-gradient(transparent, transparent);
  --g-tex-size: auto;
}
/* workshop floor boards; builder's blueprint grid (two gradients in one variable) */
.scene-workshop {
  --g-tex: repeating-linear-gradient(180deg, rgba(120, 80, 40, 0.08) 0 2px, transparent 2px 36px);
  --g-tex-size: auto;
}
.scene-builder {
  --g-tex: linear-gradient(rgba(40, 110, 190, 0.12) 1px, transparent 1px),
    linear-gradient(90deg, rgba(40, 110, 190, 0.12) 1px, transparent 1px);
  --g-tex-size: 24px 24px, 24px 24px;
}
:root[data-theme='dark'] .scene-workshop {
  --g-tex: repeating-linear-gradient(180deg, rgba(220, 180, 120, 0.06) 0 2px, transparent 2px 36px);
}
:root[data-theme='dark'] .scene-builder {
  --g-tex: linear-gradient(rgba(120, 180, 255, 0.1) 1px, transparent 1px),
    linear-gradient(90deg, rgba(120, 180, 255, 0.1) 1px, transparent 1px);
}
/* function city: a faint coordinate grid; coast: sand ripples; observatory: tiny stars */
.scene-city {
  --g-tex: linear-gradient(rgba(90, 70, 160, 0.08) 1px, transparent 1px),
    linear-gradient(90deg, rgba(90, 70, 160, 0.08) 1px, transparent 1px);
  --g-tex-size: 40px 40px, 40px 40px;
}
.scene-coast {
  --g-tex: repeating-radial-gradient(ellipse at 50% 120%, rgba(180, 140, 70, 0.1) 0 2px, transparent 2px 22px);
  --g-tex-size: 120px 60px;
}
.scene-observatory {
  --g-tex: radial-gradient(circle, rgba(90, 80, 200, 0.18) 1px, transparent 1.6px);
  --g-tex-size: 34px 30px;
}
.scene-fairground {
  --g-tex: repeating-linear-gradient(135deg, rgba(232, 51, 111, 0.07) 0 10px, transparent 10px 20px);
  --g-tex-size: auto;
}
/* harbour (cycle 27): a grid sea, like a nautical chart */
.scene-harbour {
  --g-tex: linear-gradient(rgba(44, 95, 168, 0.1) 1px, transparent 1px),
    linear-gradient(90deg, rgba(44, 95, 168, 0.1) 1px, transparent 1px);
  --g-tex-size: 30px 30px, 30px 30px;
}
:root[data-theme='dark'] .scene-harbour {
  --g-tex: linear-gradient(rgba(150, 200, 255, 0.08) 1px, transparent 1px),
    linear-gradient(90deg, rgba(150, 200, 255, 0.08) 1px, transparent 1px);
}
/* summit (cycle 28): the contour lines of a mountain map */
.scene-summit {
  --g-tex: repeating-radial-gradient(circle at 50% 120%, transparent 0 22px, rgba(185, 85, 44, 0.08) 22px 23px);
  --g-tex-size: auto;
}
:root[data-theme='dark'] .scene-summit {
  --g-tex: repeating-radial-gradient(circle at 50% 120%, transparent 0 22px, rgba(240, 160, 122, 0.07) 22px 23px);
}
/* delta (cycle 29): the braided channels of a river delta, a fan of soft diagonal streams */
.scene-delta {
  --g-tex: repeating-linear-gradient(115deg, transparent 0 26px, rgba(47, 143, 196, 0.09) 26px 29px),
    repeating-linear-gradient(65deg, transparent 0 34px, rgba(86, 108, 20, 0.07) 34px 36px);
  --g-tex-size: auto, auto;
}
:root[data-theme='dark'] .scene-delta {
  --g-tex: repeating-linear-gradient(115deg, transparent 0 26px, rgba(120, 190, 230, 0.07) 26px 29px),
    repeating-linear-gradient(65deg, transparent 0 34px, rgba(182, 208, 90, 0.06) 34px 36px);
}
/* castle (cycle 30): the flagstones of a courtyard, a square grid like the cells of a matrix */
.scene-castle {
  --g-tex: repeating-linear-gradient(0deg, transparent 0 30px, rgba(60, 88, 120, 0.08) 30px 32px),
    repeating-linear-gradient(90deg, transparent 0 30px, rgba(60, 88, 120, 0.08) 30px 32px);
  --g-tex-size: auto, auto;
}
:root[data-theme='dark'] .scene-castle {
  --g-tex: repeating-linear-gradient(0deg, transparent 0 30px, rgba(143, 176, 220, 0.07) 30px 32px),
    repeating-linear-gradient(90deg, transparent 0 30px, rgba(143, 176, 220, 0.07) 30px 32px);
}
/* mine (cycle 46): layers of rock */
.scene-mine {
  --g-tex: repeating-linear-gradient(172deg, transparent 0 34px, rgba(110, 74, 42, 0.07) 34px 38px);
}
:root[data-theme='dark'] .scene-mine {
  --g-tex: repeating-linear-gradient(172deg, transparent 0 34px, rgba(211, 166, 121, 0.06) 34px 38px);
}
:root[data-theme='dark'] .scene-fairground {
  --g-tex: repeating-linear-gradient(135deg, rgba(255, 122, 176, 0.06) 0 10px, transparent 10px 20px);
}
:root[data-theme='dark'] .scene-city {
  --g-tex: linear-gradient(rgba(200, 190, 255, 0.06) 1px, transparent 1px),
    linear-gradient(90deg, rgba(200, 190, 255, 0.06) 1px, transparent 1px);
}
:root[data-theme='dark'] .scene-coast {
  --g-tex: repeating-radial-gradient(ellipse at 50% 120%, rgba(150, 200, 255, 0.06) 0 2px, transparent 2px 22px);
}
:root[data-theme='dark'] .scene-observatory {
  --g-tex: radial-gradient(circle, rgba(255, 250, 220, 0.35) 1px, transparent 1.6px);
}
:root[data-theme='dark'] .scene-meadow,
:root[data-theme='dark'] .scene-river {
  --g-tex: radial-gradient(circle at 30% 40%, rgba(140, 220, 160, 0.08) 1.6px, transparent 2.2px);
}
:root[data-theme='dark'] .scene-orchard {
  --g-tex: repeating-linear-gradient(90deg, rgba(220, 200, 120, 0.05) 0 3px, transparent 3px 26px);
}
:root[data-theme='dark'] .scene-bakery {
  --g-tex: radial-gradient(ellipse 5px 3.5px, rgba(220, 180, 255, 0.07) 90%, transparent 100%);
}
:root[data-theme='dark'] .scene-market {
  --g-tex: repeating-conic-gradient(rgba(255, 255, 255, 0.04) 0 25%, transparent 0 50%);
}
.path {
  position: relative;
  width: 300px;
  margin: 0 auto;
}
.path-svg {
  display: block;
}
.seg-bg {
  fill: none;
  stroke: var(--path-bg);
  stroke-width: 22;
  stroke-linecap: round;
}
.seg {
  fill: none;
  stroke: var(--path-dot);
  stroke-width: 7;
  stroke-linecap: round;
  stroke-dasharray: var(--path-dash);
}
.seg.done {
  stroke: var(--w-main);
  stroke-dasharray: none;
}
.nodes {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  list-style: none;
  margin: 0;
  /* node i's circle (76px) is centred on (x_i, 56 + 150·i): rows are 150px tall */
  padding: 18px 0 0;
}
.node-wrap {
  position: relative;
  height: 150px;
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 150px;
}
/* x of each column minus half the 150px label width (see MAP / nodeX) */
.col-0,
.col-2 {
  margin-left: 75px;
}
.col-1 {
  margin-left: 147px;
}
.col-3 {
  margin-left: 3px;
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
  background: var(--w-node);
  color: #fff;
  border: 4px solid #fff;
  box-shadow: 0 6px 0 var(--w-shadow), 0 8px 18px rgba(var(--shadow-rgb), 0.18);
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
  box-shadow: 0 2px 0 var(--w-shadow);
}
.node:focus-visible {
  box-shadow: 0 6px 0 var(--w-shadow), var(--focus);
  border-radius: 50%;
}
.node.mastered {
  background: radial-gradient(circle at 35% 30%, #ffe27a, var(--c-yellow) 60%);
  color: #1d1640;
  box-shadow: 0 6px 0 #c48f00, 0 8px 18px rgba(var(--shadow-rgb), 0.18);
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
  color: var(--c-on-yellow);
  font-size: 0.75rem;
  font-weight: 900;
  padding: 0.05rem 0.55rem;
  border-radius: 999px;
  white-space: nowrap;
  box-shadow: 0 2px 0 #c48f00;
  font-family: var(--font);
}
.node-locked {
  background: var(--c-locked-soft);
  color: var(--c-locked-ink);
  box-shadow: 0 6px 0 var(--c-locked);
  border-color: var(--c-card);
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
  background: var(--c-plate);
  border-radius: 10px;
  padding: 0.1rem 0.45rem;
  box-shadow: 0 1px 0 rgba(var(--shadow-rgb), 0.08);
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
/* the right-hand nodes of a 320px phone: their label stays inside the map (cycle 49) */
@media (max-width: 340px) {
  .node-label {
    max-width: 132px;
  }
  /* long words need that width, so the card moves instead of getting narrower */
  .col-1 .node-label {
    transform: translateX(-10px);
  }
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

/* ---------------------------------------------------------------- cycle 34: views */
/* "Planets | Map": a segmented control; the pressed half says so in words and shape, not colour only */
.view-switch {
  display: flex;
  width: max-content;
  max-width: 100%;
  margin: 0 auto 1rem;
  padding: 4px;
  gap: 4px;
  border-radius: 16px;
  background: var(--c-card);
  border: 2px solid var(--c-line);
  box-shadow: var(--shadow);
}
.vs-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.4rem;
  min-height: 44px;
  min-width: 0;
  padding: 0.4rem 1rem;
  border: 2px solid transparent;
  border-radius: 12px;
  background: transparent;
  color: var(--c-ink-soft);
  font: inherit;
  font-weight: 800;
  cursor: pointer;
}
.vs-btn[aria-pressed='true'] {
  background: var(--c-primary);
  color: var(--c-on-primary);
  border-color: var(--c-primary-shadow);
}
.vs-btn svg {
  flex: none;
}

/*
 * The overview: a space map. One dark starry scene (deep violet in the light theme, near-black in
 * the dark one); planets along a dotted flight path, alternating sides (slots: even = left half);
 * labels float under them on a soft dark plate. Stars are a background texture; the bigger far-away
 * things (galaxy, comet, nebula…) sit on the edge opposite their planet, clear of planets, labels
 * and the path, and wholly inside the scene.
 */
.space {
  --c-focus: #ffffff;
  --stop-w: 140px;
  --deco-w: 44px;
  position: relative;
  overflow: hidden;
  border-radius: 24px;
  padding: 1.25rem 0.5rem 1.5rem;
  color: #fff;
  background-color: #1e1658;
  background-image:
    radial-gradient(1.2px 1.2px at 12px 18px, rgba(255, 255, 255, 0.9), transparent),
    radial-gradient(1px 1px at 61px 77px, rgba(255, 255, 255, 0.7), transparent),
    radial-gradient(1.4px 1.4px at 97px 35px, rgba(255, 240, 200, 0.85), transparent),
    radial-gradient(1px 1px at 140px 120px, rgba(200, 220, 255, 0.7), transparent),
    radial-gradient(1.6px 1.6px at 33px 150px, rgba(255, 255, 255, 0.6), transparent),
    radial-gradient(ellipse 60% 30% at 80% 20%, rgba(140, 90, 255, 0.28), transparent 70%),
    radial-gradient(ellipse 50% 25% at 15% 65%, rgba(60, 140, 255, 0.22), transparent 70%),
    linear-gradient(180deg, #261c6e 0%, #1a1452 45%, #120f3d 100%);
  background-size: 170px 170px, 170px 170px, 170px 170px, 170px 170px, 170px 170px, 100% 100%, 100% 100%, 100% 100%;
  box-shadow: var(--shadow);
}
:root[data-theme='dark'] .space {
  background-color: #08071c;
  background-image:
    radial-gradient(1.2px 1.2px at 12px 18px, rgba(255, 255, 255, 0.9), transparent),
    radial-gradient(1px 1px at 61px 77px, rgba(255, 255, 255, 0.7), transparent),
    radial-gradient(1.4px 1.4px at 97px 35px, rgba(255, 240, 200, 0.85), transparent),
    radial-gradient(1px 1px at 140px 120px, rgba(200, 220, 255, 0.7), transparent),
    radial-gradient(1.6px 1.6px at 33px 150px, rgba(255, 255, 255, 0.6), transparent),
    radial-gradient(ellipse 60% 30% at 80% 20%, rgba(120, 70, 230, 0.2), transparent 70%),
    radial-gradient(ellipse 50% 25% at 15% 65%, rgba(40, 110, 220, 0.16), transparent 70%),
    linear-gradient(180deg, #0d0b2a 0%, #08071c 60%, #050414 100%);
  border: 1px solid #2a2660;
}
.space-inner {
  position: relative;
}
.space-trail {
  position: absolute;
  top: 0;
  left: 0;
  pointer-events: none;
  overflow: visible;
}
.trail-glow {
  fill: none;
  stroke: rgba(160, 150, 255, 0.12);
  stroke-width: 14;
  stroke-linecap: round;
}
.trail {
  fill: none;
  stroke: rgba(220, 215, 255, 0.55);
  stroke-width: 3;
  stroke-linecap: round;
  stroke-dasharray: 2 10;
}
.trail.done {
  stroke: #ffd866;
  stroke-dasharray: 6 8;
}
.trail-glow.done {
  stroke: rgba(255, 216, 102, 0.14);
}
.space-list {
  position: relative;
  list-style: none;
  margin: 0;
  padding: 0;
}
.planet {
  position: relative;
  min-width: 0;
  padding: 0.6rem 0;
  --x: 50%;
}
.planet-link {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.35rem;
  width: var(--stop-w);
  max-width: 100%;
  margin-left: clamp(0px, calc(var(--x) - var(--stop-w) / 2), calc(100% - var(--stop-w)));
  text-align: center;
  text-decoration: none;
  color: #fff;
  border-radius: 16px;
  overflow-wrap: anywhere;
}
/* horizontal stops: a zig-zag on phones, a wider winding path from 560px */
.slot-0 { --x: 27%; }
.slot-1 { --x: 73%; }
.slot-2 { --x: 31%; }
.slot-3 { --x: 70%; }
.slot-4 { --x: 25%; }
.slot-5 { --x: 75%; }
.slot-6 { --x: 30%; }
.slot-7 { --x: 71%; }
@media (min-width: 560px) {
  .space {
    --stop-w: 180px;
    --deco-w: 64px;
    padding: 1.5rem 1rem 2rem;
  }
  .slot-0 { --x: 22%; }
  .slot-1 { --x: 68%; }
  .slot-2 { --x: 36%; }
  .slot-3 { --x: 80%; }
  .slot-4 { --x: 20%; }
  .slot-5 { --x: 62%; }
  .slot-6 { --x: 32%; }
  .slot-7 { --x: 78%; }
}
@media (min-width: 1024px) {
  .space {
    --stop-w: 200px;
    --deco-w: 80px;
  }
  /* wide: the stops are ≥ 26% apart, so a row may tuck under the one above (a tighter journey) */
  .planet + .planet {
    margin-top: -64px;
  }
  .slot-0 { --x: 16%; }
  .slot-1 { --x: 60%; }
  .slot-2 { --x: 34%; }
  .slot-3 { --x: 84%; }
  .slot-4 { --x: 22%; }
  .slot-5 { --x: 70%; }
  .slot-6 { --x: 42%; }
  .slot-7 { --x: 82%; }
}
.planet-figure {
  position: relative;
  display: block;
  width: var(--p);
  height: var(--p);
}
.size-s { --p: 76px; }
.size-m { --p: 90px; }
.size-l { --p: 104px; }
.size-xl { --p: 128px; }
@media (min-width: 560px) {
  .size-s { --p: 84px; }
  .size-m { --p: 100px; }
  .size-l { --p: 116px; }
  .size-xl { --p: 144px; }
}
.planet-figure :deep(.planet-art) {
  position: relative;
  width: 100%;
  max-width: none;
}
/* an opaque disc behind the sphere: the trail ends at the centre, never seen through a dim planet */
.planet-figure::before {
  content: '';
  position: absolute;
  inset: 32%;
  border-radius: 50%;
  background: #15123f;
}
.planet-badge {
  position: absolute;
  right: 2%;
  bottom: 2%;
  width: 32px;
  height: 32px;
  display: grid;
  place-items: center;
  border-radius: 50%;
  background: #1b1640;
  border: 2px solid #8f87c9;
}
.planet-lock {
  color: #e4e0ff;
}
.planet-label {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.1rem;
  max-width: 100%;
  padding: 0.3rem 0.6rem 0.35rem;
  border-radius: 12px;
  background: rgba(10, 8, 36, 0.72);
  box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.08);
}
.planet-pills {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.25rem;
  max-width: 100%;
  margin-bottom: 0.1rem;
}
.planet-pills .pill {
  font-size: 0.72rem;
  padding: 0.05rem 0.45rem;
  max-width: 100%;
}
.planet-num {
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  font-size: 0.72rem;
  color: #cfc8ff;
}
.planet-name {
  font-weight: 800;
  line-height: 1.2;
  font-size: 0.95rem;
  color: #fff;
}
.planet-stars {
  font-family: var(--font-num);
  font-weight: 800;
  font-size: 0.88rem;
  color: #ffd866;
}
.planet-tag {
  margin-top: 0.2rem;
  padding: 0.1rem 0.75rem;
  border-radius: 999px;
  background: var(--c-yellow);
  color: #1d1640;
  font-weight: 900;
  font-size: 0.85rem;
  box-shadow: 0 2px 0 #c48f00;
}
.planet-hint {
  font-size: 0.78rem;
  line-height: 1.25;
  color: #dcd8f5;
}
.planet-current .planet-figure {
  filter: drop-shadow(0 0 14px rgba(255, 216, 102, 0.55));
}
.planet-locked .planet-num {
  color: #b9b4dc;
}
.planet-link:hover .planet-figure {
  transform: scale(1.04);
}
.planet-figure {
  transition: transform 0.15s ease;
}
/* far-away scenery: on the edge opposite the planet, vertically centred on its stop */
.space-deco {
  position: absolute;
  top: calc(50% - var(--deco-w) * 0.375);
  width: var(--deco-w);
  height: calc(var(--deco-w) * 0.75);
  pointer-events: none;
  opacity: 0.85;
}
.space-deco svg {
  display: block;
  width: 100%;
  height: 100%;
}
.deco-right {
  right: 2px;
}
.deco-left {
  left: 2px;
}
.gx-halo {
  fill: rgba(190, 170, 255, 0.18);
}
.gx-arm {
  fill: none;
  stroke: rgba(225, 215, 255, 0.55);
  stroke-width: 2.2;
  stroke-linecap: round;
}
.gx-core {
  fill: #fff6d8;
}
.cm-tail {
  fill: rgba(170, 220, 255, 0.35);
}
.cm-head {
  fill: #e8f6ff;
}
.nb-a {
  fill: rgba(255, 110, 190, 0.22);
}
.nb-b {
  fill: rgba(120, 140, 255, 0.24);
}
.nb-c {
  fill: rgba(90, 220, 220, 0.18);
}
.rg-body {
  fill: #d9a35f;
  opacity: 0.8;
}
.rg-ring {
  fill: none;
  stroke: rgba(255, 230, 190, 0.6);
  stroke-width: 2;
}
.cl-star {
  fill: #fff;
  opacity: 0.8;
}

/* "Skip this world with an exam" while the exam card is out of view (above the tab bar on phones) */
.exam-chip-wrap {
  position: fixed;
  left: 0;
  right: 0;
  bottom: calc(1rem + env(safe-area-inset-bottom));
  display: flex;
  justify-content: center;
  pointer-events: none;
  z-index: 25;
  padding: 0 1rem;
}
@media (max-width: 759px) {
  .exam-chip-wrap {
    bottom: calc(4.75rem + env(safe-area-inset-bottom));
  }
}
.exam-chip {
  pointer-events: auto;
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  min-height: 44px;
  max-width: 100%;
  padding: 0.5rem 1rem;
  border-radius: 999px;
  background: var(--c-green-soft);
  color: var(--c-green-ink);
  border: 2px solid var(--c-green-ink);
  font-weight: 800;
  text-decoration: none;
  box-shadow: 0 6px 18px rgba(var(--shadow-rgb), 0.25);
}

/* One world's map: back to the overview, then previous / next world. */
.world-nav {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem 1rem;
  margin: 0.25rem 0 0.75rem;
}
.wn-back {
  min-height: 44px;
  padding: 0.45rem 1rem;
  font-size: 0.95rem;
}
.wn-title {
  margin: 0;
  font-size: 1.25rem;
}
.wn-title:focus {
  outline: none;
}
.world-steps {
  display: flex;
  justify-content: space-between;
  gap: 0.5rem;
  margin: 0 0 1rem;
}
.ws-btn {
  min-height: 44px;
  padding: 0.4rem 0.9rem;
  font-size: 0.95rem;
  min-width: 0;
}
.ws-next {
  margin-left: auto;
}
.learn-one .worlds {
  max-width: 640px;
  margin: 0 auto;
}
/* From 900px the long map's columns are 340–512px wide and its wide-only sprites are hidden; one
   world's map keeps the same width so the same sprites show and none is cut by an edge. */
@media (min-width: 900px) {
  .learn-one .worlds {
    grid-template-columns: minmax(0, 1fr);
    max-width: 512px;
  }
}
</style>
