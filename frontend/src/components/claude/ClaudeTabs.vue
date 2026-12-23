<script setup lang="ts">
/**
 * WAI-ARIA tabs (automatic activation) for the /claude page: arrow keys move and select,
 * Home/End jump, only the selected tab is in the Tab order. The panels live in the parent and use
 * the ids `ctab-<id>` (tab) / `cpanel-<id>` (panel).
 */
import { nextTick } from 'vue'
import type { ClaudeTab } from '@/utils/roadmap'

export interface TabDef {
  id: ClaudeTab
  label: string
  /** Shown as a pill when > 0. */
  badge?: number
  /** Accessible text for the badge, e.g. "3 pending". */
  badgeLabel?: string
}

const props = defineProps<{ tabs: TabDef[]; selected: ClaudeTab; label: string }>()
const emit = defineEmits<{ select: [id: ClaudeTab, replace: boolean] }>()

function onKey(e: KeyboardEvent, index: number) {
  const n = props.tabs.length
  let to: number | null = null
  if (e.key === 'ArrowRight' || e.key === 'ArrowDown') to = (index + 1) % n
  else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') to = (index - 1 + n) % n
  else if (e.key === 'Home') to = 0
  else if (e.key === 'End') to = n - 1
  if (to === null) return
  e.preventDefault()
  // keyboard moves replace the history entry, so Back does not walk through every arrow press
  const id = props.tabs[to].id
  emit('select', id, true)
  nextTick(() => document.getElementById(`ctab-${id}`)?.focus())
}
</script>

<template>
  <div class="ctabs" role="tablist" :aria-label="label" data-testid="claude-tabs">
    <button
      v-for="(tab, i) in tabs"
      :id="`ctab-${tab.id}`"
      :key="tab.id"
      type="button"
      role="tab"
      class="ctab"
      :data-tab="tab.id"
      :aria-selected="selected === tab.id ? 'true' : 'false'"
      :aria-controls="`cpanel-${tab.id}`"
      :tabindex="selected === tab.id ? 0 : -1"
      @click="emit('select', tab.id, false)"
      @keydown="onKey($event, i)"
    >
      <span class="ctab-label">{{ tab.label }}</span>
      <template v-if="tab.badge && tab.badge > 0">
        <span class="ctab-badge" aria-hidden="true">{{ tab.badge }}</span>
        <span class="sr-only">({{ tab.badgeLabel ?? tab.badge }})</span>
      </template>
    </button>
  </div>
</template>

<style scoped>
.ctabs {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  /* cycle 33: 5 tabs — the last one spans the row on phones */
  gap: 0.4rem;
  padding: 0.35rem;
  border-radius: var(--radius);
  background: var(--c-surface-2);
  border: 2px solid var(--c-line);
}
@media (max-width: 559px) {
  .ctab:last-child:nth-child(odd) {
    grid-column: 1 / -1;
  }
}
.ctab {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.45rem;
  min-height: 44px;
  min-width: 0;
  padding: 0.35rem 0.6rem;
  border: 2px solid transparent;
  border-radius: var(--radius-sm);
  background: transparent;
  font: inherit;
  font-weight: 800;
  color: var(--c-ink-soft);
  cursor: pointer;
}
.ctab-label {
  overflow-wrap: anywhere;
}
.ctab:hover {
  color: var(--c-ink);
  background: var(--c-card);
}
.ctab[aria-selected='true'] {
  background: var(--c-card);
  border-color: var(--c-primary);
  color: var(--c-primary-dark);
  box-shadow: var(--shadow-pop);
}
.ctab-badge {
  flex: none;
  min-width: 1.6em;
  padding: 0.05rem 0.45rem;
  border-radius: 999px;
  font-size: 0.8rem;
  font-weight: 900;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
}
/* phones: the badge sits on the corner, so a long name keeps the whole width (never cut inside a word) */
@media (max-width: 559px) {
  .ctab {
    position: relative;
    padding-inline: 0.2rem;
  }
  .ctab-badge {
    position: absolute;
    top: -0.45rem;
    right: 0;
  }
}
@media (max-width: 380px) {
  .ctab {
    font-size: 0.92rem;
  }
}
@media (min-width: 560px) {
  .ctabs {
    grid-template-columns: repeat(5, minmax(0, 1fr));
  }
}
</style>
