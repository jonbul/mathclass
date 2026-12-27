<script setup lang="ts">
import { computed, onMounted, ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { LiveSettings } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { useLiveTopics } from '@/composables/useLiveTopics'
import { LIVE_MAX_TOPICS, LIVE_PACES, LIVE_QUESTIONS, PACE_SECONDS } from '@/utils/live'
import ErrorAlert from '@/components/ErrorAlert.vue'

/** What a match is about: topics, how many questions, the pace and whether the host plays. */
const props = defineProps<{ initial?: LiveSettings | null; submitLabel: string; busy?: boolean; disabled?: boolean; cancellable?: boolean }>()
const emit = defineEmits<{ submit: [LiveSettings]; cancel: [] }>()

const { t } = useI18n()
const { l } = useL10n()
const { curriculum, topicName } = useLiveTopics()
const uid = useId()

const allowed = ref<number[] | null>(null)
const loadError = ref<unknown>(null)
const chosen = ref<number[]>([...(props.initial?.skill_ids ?? [])])
const questions = ref(props.initial?.questions ?? 10)
const pace = ref(props.initial?.pace ?? 'normal')
const hostPlays = ref(props.initial?.host_plays ?? true)
/** Only when the room is made: it cannot change afterwards. A shared link lets anyone in unless the host says no (cycle 54). */
const guests = ref(true)
/** Off: strangers only come in when the host wants them (cycle 55). */
const open = ref(false)
const missing = ref(false)

async function load() {
  loadError.value = null
  try {
    const [ids] = await Promise.all([api.liveTopics(), curriculum.load()])
    if (!curriculum.data) throw curriculum.error
    allowed.value = ids
  } catch (e) {
    loadError.value = e
  }
}
onMounted(load)

const worlds = computed(() => {
  const ids = new Set(allowed.value ?? [])
  return (curriculum.data?.worlds ?? [])
    .map((w) => ({ id: w.id, order: w.order, title: l(w.title), skills: w.skills.filter((s) => ids.has(s.id)) }))
    .filter((w) => w.skills.length)
})
/** The world where the player is now starts open. */
const openWorld = computed(() => worlds.value.filter((w) => w.skills.some((s) => s.unlocked)).at(-1)?.id ?? worlds.value[0]?.id)
const full = computed(() => chosen.value.length >= LIVE_MAX_TOPICS)

function toggle(id: number) {
  missing.value = false
  if (chosen.value.includes(id)) chosen.value = chosen.value.filter((x) => x !== id)
  else if (!full.value) chosen.value = [...chosen.value, id]
}
function submit() {
  missing.value = !chosen.value.length
  if (missing.value || props.busy || props.disabled) return
  const s: LiveSettings = { skill_ids: chosen.value, questions: questions.value, pace: pace.value, host_plays: hostPlays.value }
  emit('submit', props.initial ? s : { ...s, guests: guests.value, open: open.value })
}
</script>

<template>
  <form class="settings" novalidate data-testid="live-settings" @submit.prevent="submit">
    <fieldset class="block">
      <legend>{{ t('live.topics') }}</legend>
      <p :id="`${uid}-hint`" class="hint">{{ t('live.topicsHint', { max: LIVE_MAX_TOPICS }) }}</p>
      <ErrorAlert v-if="loadError" :error="loadError" retry @retry="load" />
      <div v-else-if="!allowed" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
      <template v-else>
        <p class="count" role="status">
          {{ full ? t('live.topicsFull', { max: LIVE_MAX_TOPICS }) : t('live.topicsChosen', { n: chosen.length, max: LIVE_MAX_TOPICS }) }}
        </p>
        <ul v-if="chosen.length" class="chips">
          <li v-for="id in chosen" :key="id">
            <button type="button" class="chip" :aria-label="t('live.topicRemove', { name: topicName(id) })" @click="toggle(id)">
              {{ topicName(id) }} <span aria-hidden="true">✕</span>
            </button>
          </li>
        </ul>
        <details v-for="w in worlds" :key="w.id" class="world" :open="w.id === openWorld">
          <summary>{{ t('duels.worldN', { n: w.order, world: w.title }) }}</summary>
          <ul class="skills">
            <li v-for="s in w.skills" :key="s.id">
              <label class="pick" :class="{ on: chosen.includes(s.id), off: full && !chosen.includes(s.id) }">
                <input
                  type="checkbox"
                  :data-skill="s.id"
                  :checked="chosen.includes(s.id)"
                  :disabled="full && !chosen.includes(s.id)"
                  :aria-describedby="`${uid}-hint`"
                  @change="toggle(s.id)"
                />
                <span class="pick-text">{{ l(s.title) }}</span>
                <span v-if="hostPlays && !s.unlocked" class="tag">{{ t('live.newToYou') }}</span>
              </label>
            </li>
          </ul>
        </details>
      </template>
      <p v-if="missing" class="field-error" role="alert">{{ t('live.topicsMissing') }}</p>
    </fieldset>

    <fieldset class="block">
      <legend>{{ t('live.howMany') }}</legend>
      <div class="options four">
        <label v-for="n in LIVE_QUESTIONS" :key="n" class="pick center" :class="{ on: questions === n }">
          <input v-model="questions" type="radio" :name="`${uid}-n`" :value="n" />
          <span class="pick-text">{{ n }}</span>
        </label>
      </div>
    </fieldset>

    <fieldset class="block">
      <legend>{{ t('live.pace') }}</legend>
      <div class="options">
        <label v-for="p in LIVE_PACES" :key="p" class="pick" :class="{ on: pace === p }">
          <input v-model="pace" type="radio" :name="`${uid}-p`" :value="p" />
          <span class="pick-text">
            {{ t(`live.paces.${p}`) }}
            <span class="sub">{{ t('live.perQuestion', { n: PACE_SECONDS[p].question }) }}</span>
          </span>
        </label>
      </div>
    </fieldset>

    <fieldset class="block">
      <legend>{{ t('live.role') }}</legend>
      <div class="options">
        <label class="pick" :class="{ on: hostPlays }">
          <input v-model="hostPlays" type="radio" :name="`${uid}-h`" :value="true" />
          <span class="pick-text">{{ t('live.rolePlay') }}</span>
        </label>
        <label class="pick" :class="{ on: !hostPlays }">
          <input v-model="hostPlays" type="radio" :name="`${uid}-h`" :value="false" />
          <span class="pick-text">
            {{ t('live.roleHost') }}
            <span class="sub">{{ t('live.roleHostHint') }}</span>
          </span>
        </label>
      </div>
    </fieldset>

    <fieldset v-if="!initial" class="block">
      <legend>{{ t('live.guestsTitle') }}</legend>
      <p class="hint">{{ t('live.guestsFixed') }}</p>
      <div class="options">
        <label class="pick" :class="{ on: guests }">
          <input v-model="guests" type="radio" :name="`${uid}-g`" :value="true" data-testid="live-guests" />
          <span class="pick-text">
            {{ t('live.guests') }}
            <span class="sub">{{ t('live.guestsHint') }}</span>
          </span>
        </label>
        <label class="pick" :class="{ on: !guests }">
          <input v-model="guests" type="radio" :name="`${uid}-g`" :value="false" data-testid="live-accounts" />
          <span class="pick-text">
            {{ t('live.accounts') }}
            <span class="sub">{{ t(open ? 'live.accountsOpenHint' : 'live.accountsHint') }}</span>
          </span>
        </label>
      </div>
    </fieldset>

    <fieldset v-if="!initial" class="block">
      <legend>{{ t('live.openTitle') }}</legend>
      <label class="switch-row">
        <input v-model="open" type="checkbox" class="switch" role="switch" :aria-describedby="`${uid}-open`" data-testid="live-open-new" />
        <span>{{ t('live.openSwitch') }}</span>
      </label>
      <p :id="`${uid}-open`" class="hint">{{ t('live.openHint') }}</p>
    </fieldset>

    <div class="actions">
      <button v-if="cancellable" type="button" class="btn btn-ghost" @click="emit('cancel')">{{ t('common.cancel') }}</button>
      <button type="submit" class="btn btn-lg btn-green" :disabled="busy || disabled || !allowed" data-testid="live-settings-submit">
        {{ busy ? t('common.loading') : submitLabel }}
      </button>
    </div>
  </form>
</template>

<style scoped src="@/styles/switch.css"></style>
<style scoped>
.settings {
  display: grid;
  gap: 1.25rem;
  min-width: 0;
}
.block {
  border: 0;
  margin: 0;
  padding: 0;
  min-width: 0;
}
legend {
  padding: 0;
  font-weight: 900;
  font-size: 1.1rem;
}
.hint,
.count {
  margin: 0.15rem 0 0.5rem;
  font-size: 0.92rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.loading {
  padding: 1rem;
}
.chips,
.skills {
  list-style: none;
  margin: 0;
  padding: 0;
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
  margin-bottom: 0.6rem;
}
.chip {
  min-height: 44px;
  max-width: 100%;
  padding: 0.3rem 0.9rem;
  border: 2px solid var(--c-primary);
  border-radius: 999px;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
  font: inherit;
  font-size: 0.95rem;
  font-weight: 800;
  overflow-wrap: anywhere;
  cursor: pointer;
}
.world {
  border-top: 2px solid var(--c-line);
}
.world summary {
  min-height: 48px;
  padding: 0.7rem 0.25rem;
  font-weight: 800;
  cursor: pointer;
  overflow-wrap: anywhere;
}
.skills {
  display: grid;
  gap: 0.4rem;
  padding-bottom: 0.75rem;
}
.options {
  display: grid;
  gap: 0.5rem;
  margin-top: 0.5rem;
}
.four {
  grid-template-columns: repeat(4, 1fr);
}
.pick {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  min-height: 50px;
  padding: 0.5rem 0.75rem;
  border: 2px solid var(--c-line-strong);
  border-radius: 14px;
  background: var(--c-surface-2);
  font-weight: 800;
  cursor: pointer;
  min-width: 0;
}
.pick.center {
  justify-content: center;
  gap: 0.35rem;
  padding: 0.5rem 0.3rem;
}
.pick:hover,
.pick.on {
  border-color: var(--c-primary);
}
.pick.on {
  background: var(--c-primary-soft);
}
.pick.off {
  cursor: default;
  color: var(--c-ink-soft);
}
.pick input {
  flex: none;
  width: 20px;
  height: 20px;
  margin: 0;
  accent-color: var(--c-primary);
}
.pick-text {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}
.center .pick-text {
  flex: none;
}
.sub {
  display: block;
  font-size: 0.88rem;
  font-weight: 600;
  color: var(--c-ink-soft);
}
.tag {
  flex: none;
  padding: 0.1rem 0.55rem;
  border-radius: 999px;
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
  font-size: 0.8rem;
}
.field-error {
  margin: 0.5rem 0 0;
  color: var(--c-danger);
  font-weight: 800;
}
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  justify-content: center;
}
</style>
