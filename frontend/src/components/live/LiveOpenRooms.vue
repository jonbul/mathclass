<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { LiveOpenRoom } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { useLiveTopics } from '@/composables/useLiveTopics'
import { PACE_SECONDS } from '@/utils/live'
import ErrorAlert from '@/components/ErrorAlert.vue'

/** Rooms anybody with an account may join (cycle 55): what is played there, never who is there. */
const REFRESH_MS = 15_000
const { t } = useI18n()
const { l } = useL10n()
const { curriculum, topicName } = useLiveTopics()
const uid = useId()

const rooms = ref<LiveOpenRoom[] | null>(null)
const error = ref<unknown>(null)
const busy = ref(false)
const world = ref(0)

async function load(quiet = false) {
  if (busy.value) return
  busy.value = true
  try {
    rooms.value = await api.liveOpen()
    error.value = null
  } catch (e) {
    // The next try may work: what is on screen stays.
    if (!quiet || !rooms.value) error.value = e
  } finally {
    busy.value = false
  }
}
let timer: ReturnType<typeof setInterval> | undefined
onMounted(() => {
  void load()
  timer = setInterval(() => {
    if (!document.hidden) void load(true)
  }, REFRESH_MS)
})
onBeforeUnmount(() => clearInterval(timer))

const known = computed(() => {
  const of = new Map((curriculum.data?.worlds ?? []).flatMap((w) => w.skills.map((s) => [s.id, { world: w, unlocked: s.unlocked }] as const)))
  return (rooms.value ?? []).map((r) => {
    const topics = r.skill_ids.map((id) => of.get(id))
    return { ...r, worlds: topics.flatMap((x) => (x ? [x.world] : [])), isNew: topics.some((x) => x && !x.unlocked), names: r.skill_ids.map(topicName) }
  })
})
/** Only the worlds that have a room, and the chosen one. */
const worlds = computed(() => {
  const here = new Set(known.value.flatMap((r) => r.worlds.map((w) => w.id)))
  return (curriculum.data?.worlds ?? []).filter((w) => here.has(w.id) || w.id === world.value)
})
/** What I have unlocked comes first; the server already sends the newest first. */
const shown = computed(() =>
  known.value.filter((r) => !world.value || r.worlds.some((w) => w.id === world.value)).sort((a, b) => Number(a.isNew) - Number(b.isNew)),
)
</script>

<template>
  <section class="card" data-testid="live-rooms">
    <h2>{{ t('live.roomsTitle') }}</h2>
    <p class="lead">{{ t('live.roomsText') }}</p>
    <ErrorAlert v-if="error" :error="error" retry @retry="load()" />
    <div v-else-if="!rooms" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <template v-else>
      <div v-if="worlds.length > 1 || world" class="filter">
        <label :for="`${uid}-w`">{{ t('live.roomsWorld') }}</label>
        <select :id="`${uid}-w`" v-model="world" class="input" data-testid="live-rooms-world">
          <option :value="0">{{ t('live.roomsAll') }}</option>
          <option v-for="w in worlds" :key="w.id" :value="w.id">{{ t('duels.worldN', { n: w.order, world: l(w.title) }) }}</option>
        </select>
      </div>
      <ul v-if="shown.length" class="rooms">
        <li v-for="r in shown" :key="r.code" class="room" :data-room="r.code">
          <div class="what">
            <p class="topics">
              {{ r.names.join(' · ') }} <span v-if="r.isNew" class="tag">{{ t('live.newToYou') }}</span>
            </p>
            <p class="facts">
              {{ t('live.questions', { n: r.questions }) }} · {{ t('live.perQuestion', { n: PACE_SECONDS[r.pace].question }) }} ·
              {{ t('live.roomsPlayers', { n: r.players, max: r.max_players }, r.players) }}
            </p>
          </div>
          <RouterLink :to="{ name: 'live-room', params: { code: r.code } }" class="btn" :aria-label="t('live.roomsJoinLabel', { topics: r.names.join(', ') })">
            {{ t('live.roomsJoin') }}
          </RouterLink>
        </li>
      </ul>
      <p v-else class="none" data-testid="live-rooms-none">{{ t(rooms.length ? 'live.roomsNoneHere' : 'live.roomsNone') }}</p>
      <button type="button" class="btn btn-ghost" :disabled="busy" data-testid="live-rooms-refresh" @click="load()">
        <span aria-hidden="true">🔄</span> {{ t('live.roomsRefresh') }}
      </button>
    </template>
  </section>
</template>

<style scoped>
h2 {
  font-size: 1.2rem;
}
.lead {
  margin: 0 0 0.75rem;
  font-weight: 600;
  color: var(--c-ink-soft);
}
.filter {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.4rem 0.75rem;
  margin-bottom: 0.75rem;
  font-weight: 800;
}
.filter .input {
  flex: 1 1 12rem;
  width: auto;
  min-width: 0;
}
.rooms {
  list-style: none;
  margin: 0 0 0.75rem;
  padding: 0;
  display: grid;
  gap: 0.6rem;
}
.room {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.6rem;
  padding: 0.75rem;
  border: 2px solid var(--c-line-strong);
  border-radius: 14px;
  background: var(--c-surface-2);
}
.what {
  flex: 1 1 12rem;
  min-width: 0;
}
.topics {
  margin: 0;
  font-weight: 800;
  overflow-wrap: anywhere;
}
.facts {
  margin: 0.15rem 0 0;
  font-size: 0.92rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.tag {
  display: inline-block;
  padding: 0.05rem 0.5rem;
  border-radius: 999px;
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
  font-size: 0.82rem;
  font-weight: 800;
}
.none {
  margin: 0 0 0.75rem;
  font-weight: 700;
}
</style>
