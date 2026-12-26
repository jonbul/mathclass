<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { LivePlayer } from '@/api/types'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import LiveFace from './LiveFace.vue'

/** Who is in the room; the host can take somebody out (after confirming: they cannot come back). */
const props = defineProps<{ players: LivePlayer[]; meId: number; host: boolean; disabled?: boolean }>()
const emit = defineEmits<{ remove: [id: number] }>()
const { t } = useI18n()

const asked = ref<LivePlayer | null>(null)
/** Somebody who left meanwhile is no longer asked about. */
const removing = computed(() => props.players.find((p) => p.id === asked.value?.id) ?? null)
function confirm() {
  if (removing.value) emit('remove', removing.value.id)
  asked.value = null
}
</script>

<template>
  <ul class="players" data-testid="live-players">
    <li v-for="p in players" :key="p.id" class="player" :class="{ away: !p.connected }" :data-player="p.name">
      <LiveFace :id="p.id" :name="p.name" :avatar="p.avatar" />
      <span class="who">
        <strong class="name">{{ p.name }}</strong>
        <span v-if="p.id === meId" class="note">{{ t('live.you') }}</span>
        <span v-if="p.host" class="note">{{ p.plays ? t('live.hostTag') : t('live.hostOnlyTag') }}</span>
        <span v-if="p.guest" class="note" data-testid="live-guest-tag">{{ t('live.guestTag') }}</span>
        <span v-if="!p.connected" class="note">{{ t('live.away') }}</span>
      </span>
      <button
        v-if="host && p.id !== meId"
        type="button"
        class="out"
        :aria-label="t('live.removeName', { name: p.name })"
        :disabled="disabled"
        data-action="remove"
        @click="asked = p"
      >
        <span aria-hidden="true">✕</span>
      </button>
    </li>
  </ul>
  <ConfirmDialog
    :open="!!removing"
    :title="t('live.removeTitle', { name: removing?.name ?? '' })"
    :message="t('live.removeText')"
    :confirm-label="t('live.remove')"
    danger
    @confirm="confirm"
    @cancel="asked = null"
  />
</template>

<style scoped>
.players {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 210px), 1fr));
  gap: 0.5rem;
}
.player {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  min-height: 52px;
  padding: 0.35rem 0.4rem 0.35rem 0.6rem;
  border: 2px solid var(--c-line);
  border-radius: 14px;
  background: var(--c-surface-2);
  min-width: 0;
}
.player.away {
  border-style: dashed;
}
.who {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  column-gap: 0.4rem;
}
.name {
  overflow-wrap: anywhere;
}
.note {
  font-size: 0.85rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.note::before {
  content: '· ';
}
.out {
  flex: none;
  width: 44px;
  height: 44px;
  border: 0;
  border-radius: 12px;
  background: transparent;
  color: var(--c-ink-soft);
  font: inherit;
  font-weight: 900;
  cursor: pointer;
}
.out:hover:not(:disabled) {
  background: var(--c-red-soft);
  color: var(--c-red-ink);
}
.out:disabled {
  opacity: 0.5;
}
</style>
