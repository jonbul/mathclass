<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { LiveState } from '@/api/types'
import { useLiveStore } from '@/stores/live'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import LivePlayers from './LivePlayers.vue'

/** What the host can do during a match, folded away under the question. */
defineProps<{ state: LiveState }>()
const { t } = useI18n()
const live = useLiveStore()
const ending = ref(false)
function end() {
  ending.value = false
  live.end()
}
</script>

<template>
  <details class="card controls" data-testid="live-controls">
    <summary>{{ t('live.controls') }}</summary>
    <div class="inside">
      <button type="button" class="btn btn-ghost" :disabled="!live.connected" data-testid="live-end" @click="ending = true">{{ t('live.end') }}</button>
      <LivePlayers v-if="state.players" :players="state.players" :me-id="state.me.id" host :disabled="!live.connected" @remove="live.remove" />
    </div>
  </details>
  <ConfirmDialog
    :open="ending"
    :title="t('live.endTitle')"
    :message="t('live.endText')"
    :confirm-label="t('live.end')"
    @confirm="end"
    @cancel="ending = false"
  />
</template>

<style scoped>
.controls {
  padding: 0.4rem 1rem;
}
summary {
  min-height: 44px;
  padding: 0.6rem 0;
  font-weight: 800;
  cursor: pointer;
}
.inside {
  display: grid;
  gap: 0.75rem;
  justify-items: start;
  padding-bottom: 0.6rem;
}
.inside > :deep(ul) {
  width: 100%;
}
</style>
