<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { api, ApiError } from '@/api/client'
import type { LiveSettings } from '@/api/types'
import { isOffline } from '@/offline/connectivity'
import { isLiveCode, liveCode, showCode } from '@/utils/live'
import ErrorAlert from '@/components/ErrorAlert.vue'
import LiveOpenRooms from '@/components/live/LiveOpenRooms.vue'
import LiveSettingsForm from '@/components/live/LiveSettingsForm.vue'

/** Live Match (cycle 51): come in with a code, go back to my open room, or make a new one. */
const { t } = useI18n()
const router = useRouter()

const mine = ref<string | null>(null)
const typed = ref('')
const touched = ref(false)
const creating = ref(false)
const busy = ref(false)
const createError = ref<unknown>(null)

const invalid = computed(() => touched.value && !isLiveCode(liveCode(typed.value)))
const go = (code: string) => router.push({ name: 'live-room', params: { code } })

onMounted(async () => {
  try {
    mine.value = await api.liveMine()
  } catch {
    /* only a shortcut: the code still works */
  }
})

function enter() {
  touched.value = true
  if (!invalid.value) void go(liveCode(typed.value))
}
async function create(s: LiveSettings) {
  if (busy.value) return
  busy.value = true
  createError.value = null
  try {
    await go(await api.createLive(s))
  } catch (e) {
    createError.value = e
    if (e instanceof ApiError && e.code === 'live_room_open') mine.value = e.field('code') ?? mine.value
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="live">
    <header class="head">
      <RouterLink to="/friends" class="back">← {{ t('nav.friends') }}</RouterLink>
      <h1><span aria-hidden="true">🎯</span> {{ t('live.title') }}</h1>
      <p class="lead">{{ t('live.subtitle') }}</p>
    </header>

    <section v-if="isOffline" class="card center" data-testid="live-offline">
      <p class="big-emoji" aria-hidden="true">📡</p>
      <h2>{{ t('live.offlineTitle') }}</h2>
      <p class="lead">{{ t('live.offlineText') }}</p>
    </section>

    <template v-else>
      <section v-if="mine" class="card mine" data-testid="live-mine-room">
        <h2>{{ t('live.openRoom') }}</h2>
        <RouterLink :to="{ name: 'live-room', params: { code: mine } }" class="btn btn-yellow" data-testid="live-return">
          {{ t('live.goBack', { code: showCode(mine) }) }}
        </RouterLink>
      </section>

      <section class="card">
        <h2>{{ t('live.enterTitle') }}</h2>
        <form class="enter" novalidate @submit.prevent="enter">
          <label for="live-code" class="label">{{ t('live.code') }}</label>
          <!-- no maxlength: a pasted link works too -->
          <input
            id="live-code"
            v-model="typed"
            class="input code"
            type="text"
            autocomplete="off"
            autocapitalize="characters"
            autocorrect="off"
            spellcheck="false"
            enterkeyhint="go"
            placeholder="ABC 234"
            :aria-invalid="invalid ? 'true' : undefined"
            aria-describedby="live-code-hint"
            @input="touched = false"
          />
          <button type="submit" class="btn" data-testid="live-enter">{{ t('live.enter') }}</button>
          <p id="live-code-hint" class="hint" :class="{ bad: invalid }" role="status">{{ invalid ? t('live.codeInvalid') : t('live.codeHint') }}</p>
        </form>
      </section>

      <LiveOpenRooms />

      <section class="card">
        <h2>{{ t('live.createTitle') }}</h2>
        <p class="lead">{{ t('live.createText') }}</p>
        <button v-if="!creating" type="button" class="btn btn-lg btn-green" data-testid="live-create" @click="creating = true">{{ t('live.create') }}</button>
        <template v-else>
          <LiveSettingsForm :submit-label="t('live.createRoom')" :busy="busy" @submit="create" />
          <ErrorAlert :error="createError" class="mt" />
        </template>
      </section>
    </template>
  </div>
</template>

<style scoped src="@/styles/play.css"></style>
<style scoped>
.live {
  max-width: 760px;
  margin: 0 auto;
  display: grid;
  gap: 1rem;
  min-width: 0;
}
.head h1 {
  margin: 0.25rem 0;
}
.back {
  display: inline-flex;
  align-items: center;
  min-height: 44px;
  font-weight: 800;
  color: var(--c-primary-dark);
}
.lead {
  margin: 0 0 0.75rem;
  font-weight: 600;
  color: var(--c-ink-soft);
}
.head .lead {
  margin: 0;
}
h2 {
  font-size: 1.2rem;
}
.mine {
  border-color: var(--c-yellow);
}
.enter {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.6rem;
}
.label {
  flex: 1 0 100%;
  font-weight: 800;
}
.code {
  flex: 1 1 9rem;
  width: auto;
  min-width: 0;
  text-transform: uppercase;
  font-family: var(--font-num);
  font-size: 1.4rem;
  font-weight: 900;
  letter-spacing: 0.08em;
}
.hint {
  flex: 1 0 100%;
  margin: 0;
  font-size: 0.92rem;
  font-weight: 600;
  color: var(--c-ink-soft);
}
.hint.bad {
  color: var(--c-danger);
  font-weight: 800;
}
</style>
