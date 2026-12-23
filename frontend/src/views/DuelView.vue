<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { api, ApiError } from '@/api/client'
import { resumedAnswers } from '@/utils/answerFlow'
import type { Badge, Duel, DuelPlay, DuelReaction, DuelReviewQuestion, Question } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useBadgesStore } from '@/stores/badges'
import { useL10n } from '@/composables/useL10n'
import { announce, resultsAnnouncement } from '@/composables/useAnnouncer'
import { useLeaveGuard } from '@/composables/useLeaveGuard'
import { usePlayClock } from '@/composables/usePlayClock'
import { scrollToTop, useTimedPlay } from '@/composables/useTimedPlay'
import { negativesPossible } from '@/utils/answer'
import { formatDuration } from '@/utils/format'
import { countdownParts, msUntil } from '@/utils/exam'
import { enrichReview } from '@/utils/interactive'
import { leavesFreely } from '@/utils/leave'
import { missedOf } from '@/utils/review'
import {
  REACTIONS,
  decidedByTime,
  duelErrorKey,
  reactionEmoji,
  resultKind,
  resultVisible,
  winnerSide,
} from '@/utils/duels'
import ErrorAlert from '@/components/ErrorAlert.vue'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import ConfettiBurst from '@/components/ConfettiBurst.vue'
import Avatar from '@/components/Avatar.vue'
import NewBadgesDialog from '@/components/NewBadgesDialog.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import KeyboardHint from '@/components/play/KeyboardHint.vue'
import OutcomeDots from '@/components/play/OutcomeDots.vue'
import PlayTop from '@/components/play/PlayTop.vue'
import ReviewItems from '@/components/play/ReviewItems.vue'
import TimedFeedback from '@/components/play/TimedFeedback.vue'
import TimerPill from '@/components/play/TimerPill.vue'

/**
 * One friend duel (cycle 12, docs/API.md "Duels"): the challenge to answer, "your turn" with the
 * rules, the exam-style play ("Duel vs bob — 3/10", no lesson/Why?/XP), "waiting for bob" after
 * playing, and the side-by-side result with reactions and a rematch. The friend's numbers are
 * shown only once the duel is finished. No text between users: only the fixed reactions.
 */
const props = defineProps<{ id: string }>()

const { t } = useI18n()
const { l } = useL10n()
const tt = (k: string, p?: Record<string, unknown>) => t(k, p ?? {})
const router = useRouter()
const auth = useAuthStore()
const badgesStore = useBadgesStore()

type Phase = 'loading' | 'error' | 'overview' | 'question' | 'finishing'
const phase = ref<Phase>('loading')
const loadError = ref<unknown>(null)
const duel = ref<Duel | null>(null)
const play = ref<DuelPlay | null>(null)
const busy = ref<string | null>(null)
const actionErrorKey = ref<string | null>(null)
const review = ref<DuelReviewQuestion[] | null>(null)
const newBadges = ref<Badge[]>([])
const badgesOpen = ref(false)
const titleEl = ref<HTMLElement | null>(null)

const name = computed(() => duel.value?.friend.username ?? '')
const skillName = computed(() => (duel.value ? l(duel.value.skill.title) : ''))
const total = computed(() => play.value?.total ?? play.value?.questions.length ?? duel.value?.total ?? 10)

const { idx, outcomes, feedback, submitting, actionError, question, answeredCount, isLast, placeAt, focusQuestion, submit, next } =
  useTimedPlay<Question>({
    questions: () => play.value?.questions ?? [],
    total,
    send: (q, answer) => api.duelAnswer(props.id, { question_id: q.id, answer, question_index: q.index }),
    review: () => api.duelReview(props.id),
    overCodes: ['duel_expired', 'duel_wrong_state'],
    finish,
    nextFocus: { preventScroll: true },
  })
const { now, timeLeft } = usePlayClock({
  deadline: () => play.value?.deadline,
  asking: () => phase.value === 'question',
  tick: () => {
    if (phase.value === 'question' && play.value && timeLeft.value <= 0 && !submitting.value) finish()
  },
})
const { quitOpen, confirmQuit, cancelQuit } = useLeaveGuard({
  ask: (to) => !leavesFreely(auth.isLoggedIn, to.name) && phase.value === 'question',
  home: () => ({ name: 'duels' }),
})

const negatives = computed(() => negativesPossible(duel.value?.skill.world_key, question.value?.expression ?? '', duel.value?.skill.key))
const questionSkillKey = computed(() => duel.value?.skill.key)
const expiresLeft = computed(() => msUntil(duel.value?.expires_at, now.value))
const kind = computed(() => (duel.value ? resultKind(duel.value) : 'none'))
const showResult = computed(() => !!duel.value && resultVisible(duel.value))
const winner = computed(() => (duel.value ? winnerSide(duel.value) : null))
const byTime = computed(() => (duel.value ? decidedByTime(duel.value) : false))
const iPlayed = computed(() => duel.value?.me.state === 'finished')
const mistakes = computed(() => missedOf(review.value ?? []))
const sortedReview = computed(() => [...(review.value ?? [])].sort((a, b) => (a.index ?? 0) - (b.index ?? 0)))

/** Whole hours left on the duel (at least 1 while open). */
const hoursLeft = computed(() => {
  const p = countdownParts(expiresLeft.value)
  return Math.max(1, p.h + (p.m > 0 || p.s > 0 ? 1 : 0))
})

function focusTitle() {
  nextTick(() => {
    scrollToTop()
    titleEl.value?.focus({ preventScroll: true })
  })
}

// ---------------------------------------------------------------- loading
async function load() {
  phase.value = 'loading'
  loadError.value = null
  actionErrorKey.value = null
  review.value = null
  try {
    const d = await api.duel(props.id)
    duel.value = d
    if (d.action === 'resume') {
      await resume()
      return
    }
    phase.value = 'overview'
    if (d.me.state === 'finished') loadReview()
    // Arriving here (e.g. "Accept" on /duels removed the button that had focus): focus the
    // duel's heading and announce it, so keyboard and screen reader users know where they are.
    focusTitle()
    nextTick(() => {
      const heading = titleEl.value?.textContent?.trim()
      if (heading) announce(heading)
    })
  } catch (e) {
    loadError.value = e
    phase.value = 'error'
  }
}

async function loadReview() {
  try {
    const r = await api.duelReview(props.id)
    review.value = enrichReview(r.questions, play.value?.questions ?? [])
  } catch {
    /* the summary is enough */
  }
}

function refreshBadge(d: Duel) {
  const u = auth.user
  if (!u || u.duels_waiting == null) return
  // a duel that no longer waits for the user lowers the nav count (the next /auth/me fixes any drift)
  if (d.action !== 'respond' && d.action !== 'play' && d.action !== 'resume' && duel.value && ['respond', 'play', 'resume'].includes(duel.value.action)) {
    auth.setDuelsWaiting(u.duels_waiting - 1)
  }
}
function setDuel(d: Duel) {
  refreshBadge(d)
  duel.value = d
}

async function act(what: 'accept' | 'decline' | 'cancel') {
  const d = duel.value
  if (!d || busy.value) return
  busy.value = what
  actionErrorKey.value = null
  try {
    const fn = what === 'accept' ? api.acceptDuel : what === 'decline' ? api.declineDuel : api.cancelDuel
    const nd = await fn(d.id)
    if (what === 'accept') {
      // accepted: it is now "your turn" (still waiting on you, so the badge stays)
      duel.value = nd
    } else setDuel(nd)
    focusTitle()
  } catch (e) {
    actionErrorKey.value = duelErrorKey(e)
    if (e instanceof ApiError && (e.code === 'duel_wrong_state' || e.code === 'not_found')) {
      const k = actionErrorKey.value
      await load()
      actionErrorKey.value = k
    }
  } finally {
    busy.value = null
  }
}

// ---------------------------------------------------------------- playing
async function start() {
  if (busy.value) return
  busy.value = 'start'
  actionErrorKey.value = null
  try {
    const p = await api.startDuel(props.id)
    begin(p, [])
  } catch (e) {
    actionErrorKey.value = duelErrorKey(e)
    if (e instanceof ApiError && e.code === 'duel_wrong_state') {
      const k = actionErrorKey.value
      await load()
      actionErrorKey.value = k
    }
  } finally {
    busy.value = null
  }
}

/** Continue a running play: `start` is idempotent; the review says what was answered. */
async function resume() {
  const p = await api.startDuel(props.id)
  let done: (boolean | null)[] = []
  try {
    const r = await api.duelReview(props.id)
    const inOrder = [...p.questions].sort((a, b) => a.index - b.index)
    done = resumedAnswers(inOrder, r.questions).outcomes
  } catch {
    /* start from the first question; answered ones are refused with validation_error */
  }
  begin(p, done)
}

function begin(p: DuelPlay, done: (boolean | null)[]) {
  p.questions.sort((a, b) => a.index - b.index)
  play.value = p
  const open = placeAt(done)
  phase.value = 'question'
  if (!open) finish()
  else focusQuestion()
}

async function finish() {
  if (!play.value || phase.value === 'finishing') return
  phase.value = 'finishing'
  actionError.value = null
  try {
    const r = await api.duelFinish(props.id)
    setDuel(r.duel)
    play.value = null
    phase.value = 'overview'
    loadReview()
    announce(resultsAnnouncement(tt, { correct: r.correct_count, total: r.total }))
    if (r.new_badges?.length) {
      newBadges.value = r.new_badges
      badgesStore.award(r.new_badges)
      badgesOpen.value = true
    }
    focusTitle()
  } catch (e) {
    if (e instanceof ApiError && e.code === 'duel_wrong_state') {
      play.value = null
      await load()
      return
    }
    actionError.value = e
    phase.value = 'question'
  }
}

// ---------------------------------------------------------------- after the duel
async function react(r: DuelReaction) {
  const d = duel.value
  if (!d || busy.value || d.reactions.me) return
  busy.value = `react-${r}`
  actionErrorKey.value = null
  try {
    duel.value = await api.duelReaction(d.id, r)
  } catch (e) {
    actionErrorKey.value = duelErrorKey(e)
    if (e instanceof ApiError && e.code === 'already_reacted') {
      try {
        duel.value = await api.duel(d.id)
      } catch {
        /* keep */
      }
    }
  } finally {
    busy.value = null
  }
}

async function rematch() {
  const d = duel.value
  if (!d || busy.value) return
  busy.value = 'rematch'
  actionErrorKey.value = null
  try {
    const nd = await api.rematch(d.id)
    await router.push({ name: 'duel', params: { id: nd.id } })
  } catch (e) {
    if (e instanceof ApiError && e.code === 'duel_exists' && e.field('duel_id')) {
      await router.push({ name: 'duel', params: { id: e.field('duel_id')! } })
      return
    }
    actionErrorKey.value = duelErrorKey(e)
  } finally {
    busy.value = null
  }
}

const resultTitle = computed(() => t(`duels.result.${kind.value}`, { name: name.value }))
const resultText = computed(() => t(`duels.resultText.${kind.value}`, { name: name.value }))
const resultEmoji = computed(
  () =>
    ({ win: '🏆', forfeit_win: '🏆', loss: '💪', forfeit_loss: '⏰', draw: '🤝', expired: '⌛', declined: '🙅', cancelled: '🚫', unfriended: '🚫', none: '⚔️' })[kind.value],
)

const isGone = computed(() => loadError.value instanceof ApiError && (loadError.value.code === 'not_found' || loadError.value.code === 'forbidden'))

onMounted(load)
watch(
  () => props.id,
  (n, o) => {
    if (n !== o) {
      play.value = null
      newBadges.value = []
      load()
    }
  },
)
</script>

<template>
  <div class="duel">
    <div v-if="phase === 'loading'" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>

    <div v-else-if="phase === 'error'" class="card center">
      <p class="big-emoji" aria-hidden="true">{{ isGone ? '🔍' : '😕' }}</p>
      <p role="alert" class="err-text">{{ isGone ? t('duels.err.gone') : t(duelErrorKey(loadError)) }}</p>
      <div class="row">
        <RouterLink to="/duels" class="btn btn-ghost">{{ t('duels.backToDuels') }}</RouterLink>
        <button v-if="!isGone" type="button" class="btn" @click="load">{{ t('common.retry') }}</button>
      </div>
    </div>

    <!-- Playing: the exam-style screen -->
    <template v-else-if="(phase === 'question' || phase === 'finishing') && play && question">
      <PlayTop
        :quit-label="t('duels.leave')"
        :value="answeredCount"
        :max="total"
        :label="t('duels.header', { name, n: idx + 1, total })"
        @quit="router.push({ name: 'duels' })"
      >
        <TimerPill :ms="timeLeft" />
      </PlayTop>
      <div class="exam-row">
        <h2 class="exam-header" data-testid="duel-header">
          <span class="duel-badge">{{ t('duels.badge') }}</span>
          <span class="hdr-text">{{ t('duels.header', { name, n: idx + 1, total }) }}</span>
        </h2>
        <OutcomeDots :outcomes="outcomes" :current="idx" :label="t('exam.dotsLabel', { done: answeredCount, total })" />
      </div>
      <p class="world-line muted">{{ skillName }}</p>

      <QuestionCard
        :key="`q-${idx}`"
        ref="cardEl"
        :question="question"
        :feedback="feedback"
        :submitting="submitting"
        :negatives="negatives"
        :skill-key="questionSkillKey"
        :active="phase === 'question' && !quitOpen"
        input-id="duel-answer"
        @submit="submit"
        @next="next"
      />

      <ErrorAlert :error="actionError" class="mt" />

      <!-- Right / wrong only: no correct answer, "Why?" or XP until the end -->
      <TimedFeedback
        ref="feedbackEl"
        class="inline"
        :feedback="feedback"
        :finishing="phase === 'finishing'"
        :last="isLast"
        :finish-label="t('exam.finish')"
        data-testid="duel-feedback"
        @next="next"
      />

      <KeyboardHint :question="question" />

      <ConfirmDialog
        :open="quitOpen"
        :title="t('duels.leaveTitle')"
        :message="t('duels.leaveConfirm')"
        :confirm-label="t('duels.leave')"
        @confirm="confirmQuit"
        @cancel="cancelQuit"
      />
    </template>

    <!-- Everything else about the duel -->
    <template v-else-if="phase === 'overview' && duel">
      <!-- A challenge to answer -->
      <section v-if="duel.action === 'respond'" class="card panel center" aria-labelledby="duel-title" data-state="respond">
        <div class="duo" aria-hidden="true" data-testid="duel-duo">
          <Avatar :avatar="auth.user?.avatar" :seed="auth.user?.id ?? ''" size="lg" />
          <span class="duo-vs">⚔️</span>
          <Avatar :avatar="duel.friend.avatar" :seed="duel.friend.username" size="lg" />
        </div>
        <h1 id="duel-title" ref="titleEl" tabindex="-1" class="title">{{ t('duels.challengedTitle', { name }) }}</h1>
        <p class="skill-pill">{{ skillName }}</p>
        <p class="lead">{{ t('duels.challengedLead', { total: duel.total }) }}</p>
        <p class="muted small">{{ t('duels.hoursLeft', { n: hoursLeft }, hoursLeft) }}</p>
        <p v-if="actionErrorKey" class="err" role="alert">{{ t(actionErrorKey) }}</p>
        <div class="row">
          <button type="button" class="btn btn-lg btn-ghost" :disabled="busy !== null" data-action="decline" @click="act('decline')">
            {{ t('duels.decline') }}
          </button>
          <button type="button" class="btn btn-lg btn-green" :disabled="busy !== null" data-action="accept" @click="act('accept')">
            {{ t('duels.acceptPlay') }}
          </button>
        </div>
      </section>

      <!-- Your turn: rules, then start -->
      <section v-else-if="duel.action === 'play'" class="card panel" aria-labelledby="duel-title" data-state="your-turn">
        <p class="turn-pill" data-testid="turn">🎮 {{ t('duels.yourTurn') }}</p>
        <div class="duo" aria-hidden="true" data-testid="duel-duo">
          <Avatar :avatar="auth.user?.avatar" :seed="auth.user?.id ?? ''" size="lg" />
          <span class="duo-vs">⚔️</span>
          <Avatar :avatar="duel.friend.avatar" :seed="duel.friend.username" size="lg" />
        </div>
        <h1 id="duel-title" ref="titleEl" tabindex="-1" class="title center">{{ t('duels.vsName', { name }) }}</h1>
        <p class="skill-pill center-block">{{ skillName }}</p>
        <p v-if="duel.friend_side.state === 'finished'" class="lead center" data-testid="friend-played">
          {{ t('duels.friendPlayed', { name }) }}
        </p>
        <p v-else-if="duel.status === 'pending'" class="lead center">{{ t('duels.playWhilePending', { name }) }}</p>
        <ul class="rules">
          <li><span aria-hidden="true">🧩</span> {{ t('duels.ruleSame', { total: duel.total }) }}</li>
          <li><span aria-hidden="true">🏁</span> {{ t('duels.ruleScore') }}</li>
          <li><span aria-hidden="true">⏱</span> {{ t('duels.ruleTime') }}</li>
          <li><span aria-hidden="true">🙈</span> {{ t('duels.ruleNoHelp') }}</li>
          <li><span aria-hidden="true">🤝</span> {{ t('duels.ruleNoXp') }}</li>
        </ul>
        <p class="muted small center">{{ t('duels.hoursLeft', { n: hoursLeft }, hoursLeft) }}</p>
        <p v-if="actionErrorKey" class="err" role="alert">{{ t(actionErrorKey) }}</p>
        <div class="row">
          <button
            v-if="duel.status === 'pending' && duel.role === 'challenger'"
            type="button"
            class="btn btn-lg btn-ghost"
            :disabled="busy !== null"
            data-action="cancel"
            @click="act('cancel')"
          >
            {{ t('duels.cancel') }}
          </button>
          <button type="button" class="btn btn-lg btn-green" data-testid="duel-start" :disabled="busy !== null" @click="start">
            {{ busy === 'start' ? t('common.loading') : t('duels.start') }}
          </button>
        </div>
      </section>

      <!-- Waiting for the friend -->
      <section v-else-if="duel.action === 'wait'" class="card panel center" aria-labelledby="duel-title" data-state="waiting">
        <p class="big-emoji hourglass" aria-hidden="true">⏳</p>
        <h1 id="duel-title" ref="titleEl" tabindex="-1" class="title" data-testid="waiting">
          {{ duel.status === 'pending' ? t('duels.waitingAccept', { name }) : t('duels.waitingFor', { name }) }}
        </h1>
        <p class="skill-pill">{{ skillName }}</p>
        <div v-if="iPlayed" class="my-score" data-testid="my-score">
          <p class="ms-label">{{ t('duels.yourScore') }}</p>
          <p class="ms-n">{{ duel.me.correct_count ?? 0 }}/{{ duel.total }}</p>
          <p class="ms-time">⏱ {{ formatDuration(duel.me.duration_ms) }}</p>
        </div>
        <p class="lead">{{ t('duels.resultWhenPlayed', { name }) }}</p>
        <p class="muted small">{{ t('duels.hoursLeft', { n: hoursLeft }, hoursLeft) }}</p>
        <p v-if="actionErrorKey" class="err" role="alert">{{ t(actionErrorKey) }}</p>
        <div class="row">
          <button
            v-if="duel.status === 'pending' && duel.role === 'challenger'"
            type="button"
            class="btn btn-ghost"
            :disabled="busy !== null"
            data-action="cancel"
            @click="act('cancel')"
          >
            {{ t('duels.cancel') }}
          </button>
          <RouterLink to="/duels" class="btn btn-yellow">{{ t('duels.backToDuels') }}</RouterLink>
        </div>
      </section>

      <!-- The result: both played (or a forfeit) -->
      <section
        v-else-if="showResult"
        class="card panel result center"
        :class="`res-${kind}`"
        aria-labelledby="duel-title"
        :data-result="kind"
      >
        <ConfettiBurst v-if="kind === 'win' || kind === 'forfeit_win'" />
        <p class="kicker">{{ skillName }}</p>
        <p class="trophy" aria-hidden="true">{{ resultEmoji }}</p>
        <h1 id="duel-title" ref="titleEl" tabindex="-1" class="title res-title">{{ resultTitle }}</h1>
        <p class="lead">{{ resultText }}</p>

        <div class="versus" data-testid="versus">
          <div class="side" :class="{ winner: winner === 'me' }" data-side="me">
            <span v-if="winner === 'me'" class="crown" aria-hidden="true">👑</span>
            <Avatar class="side-avatar" :avatar="auth.user?.avatar" :seed="auth.user?.id ?? ''" size="md" />
            <p class="side-name">{{ t('duels.you') }}</p>
            <p class="side-score">
              <template v-if="duel.me.state === 'finished'">{{ duel.me.correct_count ?? 0 }}<span class="of">/{{ duel.total }}</span></template>
              <template v-else>—</template>
            </p>
            <p class="side-time">{{ duel.me.state === 'finished' ? formatDuration(duel.me.duration_ms) : t('duels.didNotPlay') }}</p>
            <p v-if="duel.reactions.me" class="side-react" :title="t(`duels.reaction.${duel.reactions.me}`)">
              {{ reactionEmoji(duel.reactions.me) }}
            </p>
          </div>
          <span class="vs" aria-hidden="true">VS</span>
          <div class="side" :class="{ winner: winner === 'friend' }" data-side="friend">
            <span v-if="winner === 'friend'" class="crown" aria-hidden="true">👑</span>
            <Avatar class="side-avatar" :avatar="duel.friend.avatar" :seed="duel.friend.username" size="md" />
            <p class="side-name">{{ name }}</p>
            <p class="side-score">
              <template v-if="duel.friend_side.state === 'finished'">{{ duel.friend_side.correct_count ?? 0 }}<span class="of">/{{ duel.total }}</span></template>
              <template v-else>—</template>
            </p>
            <p class="side-time">
              {{ duel.friend_side.state === 'finished' ? formatDuration(duel.friend_side.duration_ms) : t('duels.didNotPlay') }}
            </p>
            <p v-if="duel.reactions.friend" class="side-react" :title="t(`duels.reaction.${duel.reactions.friend}`)">
              {{ reactionEmoji(duel.reactions.friend) }}
            </p>
          </div>
        </div>
        <p v-if="byTime" class="by-time">⏱ {{ t('duels.byTime') }}</p>

        <p v-if="duel.reactions.friend" class="friend-react" data-testid="friend-reaction">
          <span aria-hidden="true">{{ reactionEmoji(duel.reactions.friend) }}</span>
          {{ t('duels.friendReacted', { name, reaction: t(`duels.reaction.${duel.reactions.friend}`) }) }}
        </p>

        <!-- Reactions: a fixed set, one per player, no text -->
        <section class="reactions" aria-labelledby="react-title">
          <h2 id="react-title" class="sub">{{ duel.reactions.me ? t('duels.youReacted') : t('duels.reactTitle', { name }) }}</h2>
          <div class="react-row" role="group" :aria-label="t('duels.reactTitle', { name })">
            <button
              v-for="r in REACTIONS"
              :key="r.key"
              type="button"
              class="react-btn"
              :class="{ chosen: duel.reactions.me === r.key }"
              :data-reaction="r.key"
              :aria-pressed="duel.reactions.me === r.key ? 'true' : 'false'"
              :disabled="!!duel.reactions.me || busy !== null"
              @click="react(r.key)"
            >
              <span class="react-emoji" aria-hidden="true">{{ r.emoji }}</span>
              <span class="react-label">{{ t(`duels.reaction.${r.key}`) }}</span>
            </button>
          </div>
        </section>

        <p v-if="actionErrorKey" class="err" role="alert">{{ t(actionErrorKey) }}</p>
        <div class="row">
          <button type="button" class="btn btn-lg btn-green" data-testid="rematch" :disabled="busy !== null" @click="rematch">
            🔁 {{ busy === 'rematch' ? t('common.loading') : t('duels.rematch') }}
          </button>
          <RouterLink to="/duels" class="btn btn-lg btn-yellow">{{ t('duels.backToDuels') }}</RouterLink>
        </div>

        <!-- Question by question -->
        <section v-if="sortedReview.length" class="compare" aria-labelledby="cmp-title">
          <h2 id="cmp-title" class="sub">{{ t('duels.compareTitle') }}</h2>
          <table class="cmp-table" data-testid="compare">
            <thead>
              <tr>
                <th scope="col">#</th>
                <th scope="col">{{ t('duels.you') }}</th>
                <th scope="col" class="cmp-name">{{ name }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(q, i) in sortedReview" :key="q.id ?? i">
                <th scope="row">{{ (q.index ?? i) + 1 }}</th>
                <td :class="q.correct ? 'ok' : 'bad'">
                  <span aria-hidden="true">{{ q.correct ? '✓' : '✗' }}</span>
                  <span class="sr-only">{{ q.correct ? t('exam.right') : t('exam.wrong') }}</span>
                </td>
                <td :class="q.friend_correct === true ? 'ok' : q.friend_correct === false ? 'bad' : 'none'">
                  <span aria-hidden="true">{{ q.friend_correct === true ? '✓' : q.friend_correct === false ? '✗' : '–' }}</span>
                  <span class="sr-only">{{ q.friend_correct === true ? t('exam.right') : q.friend_correct === false ? t('exam.wrong') : t('review.noAnswer') }}</span>
                </td>
              </tr>
            </tbody>
          </table>
        </section>
      </section>

      <!-- Closed without a result -->
      <section v-else-if="duel.action === 'none'" class="card panel center" aria-labelledby="duel-title" :data-result="kind">
        <p class="big-emoji" aria-hidden="true">{{ resultEmoji }}</p>
        <h1 id="duel-title" ref="titleEl" tabindex="-1" class="title">{{ resultTitle }}</h1>
        <p class="skill-pill">{{ skillName }}</p>
        <p class="lead">{{ resultText }}</p>
        <div class="row">
          <RouterLink to="/duels" class="btn btn-lg btn-yellow">{{ t('duels.backToDuels') }}</RouterLink>
        </div>
      </section>

      <!-- Your own answers, with diagnoses, once your play is over -->
      <section v-if="iPlayed && mistakes.length" class="card review" aria-labelledby="review-title">
        <h2 id="review-title" class="review-title">{{ t('review.title') }}</h2>
        <ReviewItems :items="mistakes" />
      </section>
      <section v-else-if="iPlayed && review && !mistakes.length" class="card center perfect" data-testid="perfect">
        🌟 {{ t('duels.allRight') }}
      </section>

      <NewBadgesDialog v-if="newBadges.length" :badges="newBadges" :open="badgesOpen" :fallback-focus="titleEl" @close="badgesOpen = false" />
    </template>
  </div>
</template>

<style scoped src="@/styles/play.css"></style>
<style scoped src="@/styles/play-timed.css"></style>
<style scoped>
.duel {
  max-width: 640px;
  margin: 0 auto;
  display: grid;
  gap: 1rem;
  min-width: 0;
}
.center-block {
  display: block;
  width: fit-content;
  margin-inline: auto;
}
.duo {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.75rem;
  margin: 0.25rem 0 0.5rem;
}
.duo-vs {
  font-size: 1.6rem;
}
.side-avatar {
  margin: 0 auto 0.25rem;
}
.hourglass {
  /* only as wide as the emoji, so the pop's overshoot never widens the page */
  display: inline-block;
  animation: pop 0.6s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
.small {
  font-size: 0.88rem;
  font-weight: 700;
}
.err {
  margin: 0.75rem 0 0;
  padding: 0.6rem 0.9rem;
  border-radius: 12px;
  background: var(--c-red-soft);
  color: var(--c-red-ink);
  font-weight: 800;
}
.panel {
  padding: 1.5rem 1.25rem;
  animation: bounce-in 0.3s ease both;
  min-width: 0;
}
.title {
  font-size: clamp(1.5rem, 6vw, 2.1rem);
  margin: 0.25rem 0 0.5rem;
  overflow-wrap: anywhere;
}
.title:focus {
  outline: none;
}
.title:focus-visible {
  box-shadow: var(--focus);
  border-radius: 12px;
}
.lead {
  font-weight: 700;
  font-size: 1.05rem;
  color: var(--c-ink-soft);
  margin: 0.5rem auto;
  max-width: 32rem;
}
.kicker {
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--c-primary-dark);
  margin: 0;
  overflow-wrap: anywhere;
}
.skill-pill {
  display: inline-block;
  margin: 0.25rem 0;
  padding: 0.3rem 0.9rem;
  border-radius: 999px;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  font-weight: 800;
  overflow-wrap: anywhere;
  max-width: 100%;
}
.turn-pill {
  display: block;
  width: fit-content;
  margin: 0 auto;
  padding: 0.35rem 1rem;
  border-radius: 999px;
  background: #d81b60;
  color: #fff;
  font-weight: 900;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  animation: pop 0.6s 0.1s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
.rules {
  list-style: none;
  margin: 0.75rem 0;
  padding: 0;
  display: grid;
  gap: 0.5rem;
}
.rules li {
  display: flex;
  gap: 0.6rem;
  padding: 0.55rem 0.75rem;
  border-radius: var(--radius-sm);
  background: var(--c-surface-2);
  font-weight: 700;
  line-height: 1.4;
}
.my-score {
  margin: 0.75rem auto;
  padding: 0.75rem 1.25rem;
  border-radius: 18px;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  width: fit-content;
}
.my-score p {
  margin: 0;
}
.ms-label {
  font-weight: 800;
  text-transform: uppercase;
  font-size: 0.8rem;
  letter-spacing: 0.05em;
}
.ms-n {
  font-family: var(--font-num);
  font-weight: 900;
  font-size: 2.2rem;
}
.ms-time {
  font-weight: 800;
}
.exam-row {
  margin: 0;
}
.exam-header {
  flex-wrap: wrap;
  min-width: 0;
}
.hdr-text {
  overflow-wrap: anywhere;
  min-width: 0;
}
.duel-badge {
  background: #d81b60;
  color: #fff;
}
.world-line {
  margin: -0.5rem 0 0;
}
/* the grid gap spaces it */
.duel .kbd-hint {
  margin: 0;
}

/* result */
.result {
  position: relative;
  overflow: hidden;
}
.res-win,
.res-forfeit_win {
  border: 3px solid var(--c-green);
}
.trophy {
  font-size: 3.6rem;
  margin: 0.25rem 0 0;
  animation: pop 0.6s 0.2s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
.versus {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: stretch;
  gap: 0.5rem;
  margin: 1rem 0 0.5rem;
}
.side {
  position: relative;
  border-radius: 18px;
  padding: 0.9rem 0.5rem 0.7rem;
  background: var(--c-surface-2);
  border: 3px solid var(--c-line);
  min-width: 0;
  animation: bounce-in 0.4s ease both;
}
.side[data-side='friend'] {
  animation-delay: 0.15s;
}
.side.winner {
  border-color: var(--c-yellow);
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
}
.side p {
  margin: 0;
}
.crown {
  position: absolute;
  top: -0.9rem;
  left: 50%;
  transform: translateX(-50%);
  font-size: 1.6rem;
  animation: pop 0.6s 0.5s cubic-bezier(0.3, 1.6, 0.5, 1) both;
}
.side-name {
  font-weight: 900;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.side-score {
  font-family: var(--font-num);
  font-weight: 900;
  font-size: clamp(2rem, 9vw, 2.8rem);
  line-height: 1.1;
}
.of {
  font-size: 0.5em;
}
.side-time {
  font-weight: 800;
  font-size: 0.9rem;
}
.side-react {
  font-size: 1.6rem;
}
.vs {
  align-self: center;
  font-family: var(--font-num);
  font-weight: 900;
  background: #d81b60;
  color: #fff;
  border-radius: 999px;
  padding: 0.25rem 0.55rem;
  font-size: 0.9rem;
}
.by-time,
.friend-react {
  font-weight: 800;
  margin: 0.5rem 0;
  overflow-wrap: anywhere;
}
.sub {
  font-size: 1.1rem;
  margin: 1rem 0 0.5rem;
}
.react-row {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 0.5rem;
}
.react-btn {
  min-height: 88px;
  border-radius: 18px;
  border: 3px solid var(--c-line);
  background: var(--c-card);
  color: var(--c-ink);
  font: inherit;
  font-weight: 800;
  cursor: pointer;
  display: grid;
  place-items: center;
  gap: 0.15rem;
  padding: 0.5rem 0.25rem;
  box-shadow: 0 4px 0 var(--c-line);
  touch-action: manipulation;
  min-width: 0;
}
.react-btn:hover:not(:disabled) {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
  transform: translateY(-2px);
}
.react-btn:active:not(:disabled) {
  transform: translateY(2px);
  box-shadow: 0 1px 0 var(--c-line);
}
.react-btn:disabled {
  cursor: default;
  opacity: 0.55;
}
.react-btn.chosen {
  opacity: 1;
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  box-shadow: 0 4px 0 var(--c-primary);
}
.react-emoji {
  font-size: 2rem;
  line-height: 1;
}
.react-label {
  font-size: 0.85rem;
  overflow-wrap: anywhere;
  line-height: 1.2;
}
.compare {
  margin-top: 1rem;
}
.cmp-table {
  margin: 0 auto;
  border-collapse: separate;
  border-spacing: 0 4px;
  width: min(100%, 320px);
  table-layout: fixed;
}
.cmp-table th,
.cmp-table td {
  padding: 0.25rem 0.4rem;
  text-align: center;
  font-weight: 900;
}
.cmp-table thead th {
  font-size: 0.85rem;
  color: var(--c-ink-soft);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.cmp-table tbody th {
  color: var(--c-muted);
  font-family: var(--font-num);
}
.cmp-table td {
  border-radius: 10px;
  font-size: 1.1rem;
}
.cmp-table td.ok {
  background: var(--c-green-soft);
  color: var(--c-green-ink);
}
.cmp-table td.bad {
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
.cmp-table td.none {
  background: var(--c-surface-2);
  color: var(--c-muted);
}
.perfect {
  font-weight: 900;
  font-size: 1.1rem;
}

/* review (as on the exam results) */
.review {
  text-align: left;
}
.review-title {
  text-align: center;
  font-size: 1.3rem;
  margin: 0 0 0.75rem;
}
</style>
