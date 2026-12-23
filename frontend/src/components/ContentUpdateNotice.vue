<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { ContentUpdate, Locale } from '@/api/types'
import { announce, sentences } from '@/composables/useAnnouncer'
import { contentNotice, dismissedUpdates, normalizeUpdates } from '@/utils/contentUpdates'
import { rewardFor } from '@/utils/rewards'
import RewardIcon from '@/components/RewardIcon.vue'

/**
 * Cycle 24: "New in MathClass: World 12 — Statistics & probability". A one-time dismissible card on
 * /learn about new worlds / skills (GET /content-updates/unseen). Closing it, or "Take me there"
 * (the parent scrolls to the world), marks the updates seen (POST /content-updates/seen). It is
 * announced politely through the app's live region when it appears. `hold` keeps it hidden while
 * another notice is on screen (LearnView queues it after the suggestion notice). An older API
 * without the endpoint, or any load error, shows nothing.
 */
const props = withDefaults(defineProps<{ hold?: boolean }>(), { hold: false })
const emit = defineEmits<{
  (e: 'settled', shown: boolean): void
  (e: 'closed'): void
  (e: 'go', update: ContentUpdate): void
}>()
const { t, locale } = useI18n()

const unseen = ref<ContentUpdate[]>([])
const notice = computed(() => contentNotice(unseen.value, locale.value as Locale))
const visible = computed(() => !!notice.value && !props.hold)
let ctrl: AbortController | null = null

async function load() {
  ctrl?.abort()
  ctrl = new AbortController()
  try {
    unseen.value = normalizeUpdates(await api.unseenContentUpdates({ signal: ctrl.signal }))
  } catch (e) {
    if (e instanceof DOMException && e.name === 'AbortError') return
    unseen.value = []
  }
  emit('settled', notice.value != null)
}
onMounted(load)
onBeforeUnmount(() => ctrl?.abort())

// polite announcement, once per notice, when it actually appears (not while queued)
let announced = ''
watch(
  visible,
  (v) => {
    const n = notice.value
    if (!v || !n || announced === n.first.id) return
    announced = n.first.id
    // the server's title already says what it is ("New in MathClass: World 12 — …")
    announce(sentences([n.title, n.body]))
  },
  { immediate: true },
)

function close(go: boolean) {
  const n = notice.value
  if (!n) return
  for (const id of n.ids) dismissedUpdates.add(id)
  unseen.value = []
  api.markContentUpdatesSeen(n.ids).catch(() => undefined)
  if (go) emit('go', n.first)
  emit('closed')
}
</script>

<template>
  <section
    v-if="visible && notice"
    class="cunotice card"
    aria-labelledby="cu-title"
    data-testid="content-update-notice"
    :data-id="notice.first.id"
  >
    <div class="cu-icon" aria-hidden="true">
      <RewardIcon :kind="rewardFor(notice.first.world_key)" :size="30" />
    </div>
    <div class="cu-body">
      <p class="cu-kicker"><span class="cu-new">{{ t('learn.newPill') }}</span> {{ t('contentUpdate.kicker') }}</p>
      <h2 id="cu-title" class="cu-title">{{ notice.title }}</h2>
      <p v-if="notice.body" class="cu-text">{{ notice.body }}</p>
      <p v-if="notice.more > 0" class="cu-more" data-testid="content-update-more">
        {{ t('contentUpdate.more', { n: notice.more }, notice.more) }}
      </p>
      <div class="cu-actions">
        <button type="button" class="btn btn-sm cu-go" data-testid="content-update-go" @click="close(true)">
          {{ t('contentUpdate.go') }}
        </button>
        <button type="button" class="btn btn-ghost btn-sm cu-ok" data-testid="content-update-ok" @click="close(false)">
          {{ t('contentUpdate.dismiss') }}
        </button>
      </div>
    </div>
    <button
      type="button"
      class="cu-close"
      :aria-label="t('contentUpdate.close')"
      :title="t('contentUpdate.close')"
      data-testid="content-update-close"
      @click="close(false)"
    >
      <span aria-hidden="true">×</span>
    </button>
  </section>
</template>

<style scoped src="@/styles/notice.css"></style>
<style scoped>
.cunotice {
  border-color: var(--c-primary);
  background:
    radial-gradient(120% 90% at 100% 0%, var(--c-primary-soft) 0%, transparent 60%),
    var(--c-card);
}
.cu-kicker {
  display: flex;
  gap: 0.4rem;
  align-items: center;
  flex-wrap: wrap;
}
/* "New" is a word, not a colour: the same pill as on the map */
.cu-new {
  background: var(--c-yellow);
  color: var(--c-on-yellow);
  border-radius: 999px;
  padding: 0.05rem 0.5rem;
  letter-spacing: 0.04em;
}
</style>
