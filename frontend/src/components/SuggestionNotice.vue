<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { Suggestion } from '@/api/types'
import { dismissedNotices as dismissed, noticeKey, suggestionNotice } from '@/utils/suggestions'

/**
 * Cycle 19: a small dismissible card on /learn telling the author, once, that one of their
 * suggestions was accepted, rejected or applied (GET /suggestions/unseen). Dismissing it (or
 * following its link) marks those changes as seen (POST /suggestions/seen). An older API without
 * the endpoint, or any load error, simply shows nothing.
 */
const { t } = useI18n()
/** `hold` (cycle 24): keep it hidden while another notice is on screen (LearnView's queue). */
const props = withDefaults(defineProps<{ hold?: boolean }>(), { hold: false })
const emit = defineEmits<{ (e: 'settled', shown: boolean): void; (e: 'closed'): void }>()

const unseen = ref<Suggestion[]>([])
const notice = computed(() => suggestionNotice(unseen.value.filter((s) => !dismissed.has(noticeKey(s)))))
let ctrl: AbortController | null = null

async function load() {
  ctrl?.abort()
  ctrl = new AbortController()
  try {
    unseen.value = await api.unseenSuggestions({ signal: ctrl.signal })
  } catch (e) {
    if (e_isAbort(e)) return
    unseen.value = []
  }
  emit('settled', notice.value != null)
}
function e_isAbort(e: unknown) {
  return e instanceof DOMException && e.name === 'AbortError'
}
onMounted(load)
onBeforeUnmount(() => ctrl?.abort())

function dismiss() {
  const n = notice.value
  if (!n) return
  for (const s of unseen.value) if (n.ids.includes(s.id)) dismissed.add(noticeKey(s))
  unseen.value = []
  api.markSuggestionsSeen(n.ids).catch(() => undefined)
  emit('closed')
}

const excerpt = (text: string) => {
  const chars = [...text.trim()]
  return chars.length > 90 ? `${chars.slice(0, 88).join('')}…` : chars.join('')
}
const ICON = { applied: '🎉', accepted: '👍', rejected: '💬' } as const
</script>

<template>
  <section
    v-if="notice && !props.hold"
    class="snotice card"
    :class="`sn-${notice.kind}`"
    role="status"
    aria-labelledby="sn-title"
    data-testid="suggestion-notice"
    :data-kind="notice.kind"
  >
    <div class="sn-icon" aria-hidden="true">{{ ICON[notice.kind] }}</div>
    <div class="sn-body">
      <p class="sn-kicker">{{ t('suggestions.notice.label') }}</p>
      <h2 id="sn-title" class="sn-title">{{ t(`suggestions.notice.${notice.kind}Title`) }}</h2>
      <p class="sn-text">“{{ excerpt(notice.first.text) }}”</p>
      <p v-if="notice.more > 0" class="sn-more" data-testid="suggestion-notice-more">
        {{ t('suggestions.notice.more', { n: notice.more }, notice.more) }}
      </p>
      <div class="sn-actions">
        <RouterLink :to="{ name: 'suggestions' }" class="btn btn-sm sn-link" data-testid="suggestion-notice-link" @click="dismiss">
          {{ t('suggestions.notice.link') }}
        </RouterLink>
        <button type="button" class="btn btn-ghost btn-sm sn-ok" data-testid="suggestion-notice-ok" @click="dismiss">
          {{ t('suggestions.notice.dismiss') }}
        </button>
      </div>
    </div>
    <button
      type="button"
      class="sn-close"
      :aria-label="t('suggestions.notice.close')"
      :title="t('suggestions.notice.close')"
      data-testid="suggestion-notice-close"
      @click="dismiss"
    >
      <span aria-hidden="true">×</span>
    </button>
  </section>
</template>

<style scoped src="@/styles/notice.css"></style>
<style scoped>
.snotice {
  border-color: var(--c-line-strong);
}
.sn-applied {
  border-color: var(--c-teal-ink);
  background:
    radial-gradient(120% 90% at 100% 0%, var(--c-teal-soft) 0%, transparent 60%),
    var(--c-card);
}
.sn-accepted {
  border-color: var(--c-green-line);
  background:
    radial-gradient(120% 90% at 100% 0%, var(--c-green-soft) 0%, transparent 60%),
    var(--c-card);
}
.sn-icon {
  font-size: 1.7rem;
}
.sn-applied .sn-icon {
  background: var(--c-teal-soft);
}
.sn-accepted .sn-icon {
  background: var(--c-green-soft);
}
</style>
