<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { L10n, RealLifeEntry } from '@/api/types'
import { useL10n } from '@/composables/useL10n'

/**
 * "In real life" (cycle 39): 1-2 short situations where the topic is used, with an optional tiny
 * "try it" whose answer stays hidden until "Show answer" (a button with aria-expanded, controlling
 * the answer's region). No entries = no card (older lessons).
 */
const props = withDefaults(defineProps<{ entries: RealLifeEntry[]; icon?: string | null; level?: 1 | 2; idPrefix?: string }>(), {
  icon: null,
  level: 1,
  idPrefix: 'lesson',
})
const { t } = useI18n()
const { l } = useL10n()

/** The fixed icon set: key -> emoji; an unknown key shows 💡. */
const ICONS: Record<string, string> = {
  shopping: '🛒', cooking: '🍳', sport: '⚽', travel: '🧭', time: '⏰', building: '🏗️', games: '🎲', tech: '💻',
  science: '🔬', nature: '🌱', music: '🎵', health: '🩺', jobs: '👷', weather: '🌦️', money: '💶', space: '🚀',
}
const emoji = computed(() => ICONS[(props.icon ?? '').trim()] ?? '💡')
const tx = (v: string | Partial<L10n> | null | undefined): string => (typeof v === 'string' ? v : l(v as Partial<L10n>))

const sectionTag = computed(() => `h${props.level + 1}`)
const open = ref<Record<number, boolean>>({})
const hid = `${props.idPrefix}-rl`
</script>

<template>
  <section v-if="entries.length" class="lc-section rl-card" :aria-labelledby="`${hid}-h`" data-testid="real-life">
    <component :is="sectionTag" :id="`${hid}-h`" class="lc-h rl-h">
      <span class="rl-icon" aria-hidden="true" data-testid="real-life-icon">{{ emoji }}</span> {{ t('lesson.realLife') }}
    </component>
    <ul class="rl-list">
      <li v-for="(e, i) in entries" :key="i" class="rl-item" data-testid="real-life-item">
        <p class="rl-text">{{ tx(e.text) }}</p>
        <div v-if="e.example" class="rl-try">
          <p class="rl-q"><strong>{{ t('lesson.realLifeTry') }}</strong> {{ tx(e.example.question) }}</p>
          <button
            type="button"
            class="btn btn-ghost rl-toggle"
            :aria-expanded="open[i] ? 'true' : 'false'"
            :aria-controls="`${hid}-a${i}`"
            data-testid="real-life-toggle"
            @click="open[i] = !open[i]"
          >
            {{ open[i] ? t('lesson.realLifeHide') : t('lesson.realLifeShow') }}
          </button>
          <p :id="`${hid}-a${i}`" class="rl-a" :hidden="!open[i]" data-testid="real-life-answer">
            <span aria-hidden="true">✓</span> <strong>{{ tx(e.example.answer) }}</strong>
          </p>
        </div>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.rl-card {
  border: 2px solid var(--c-line);
  background: var(--c-card);
  min-width: 0;
}
.rl-h {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
.rl-icon {
  display: inline-grid;
  place-items: center;
  width: 2.2rem;
  height: 2.2rem;
  border-radius: 50%;
  background: var(--c-surface-2);
}
.rl-list {
  list-style: none;
  margin: 0.5rem 0 0;
  padding: 0;
  display: grid;
  gap: 0.9rem;
}
.rl-item {
  min-width: 0;
}
.rl-text,
.rl-q,
.rl-a {
  margin: 0;
  overflow-wrap: anywhere;
}
.rl-try {
  margin-top: 0.5rem;
  padding: 0.6rem 0.8rem;
  border-radius: var(--radius-sm);
  background: var(--c-surface-2);
  display: grid;
  gap: 0.5rem;
  justify-items: start;
}
.rl-toggle {
  min-height: 44px;
}
.rl-a[hidden] {
  display: none;
}
.rl-a {
  color: var(--c-ink);
}
@media (max-width: 420px) {
  .rl-toggle {
    width: 100%;
  }
}
</style>
