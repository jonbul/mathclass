<script setup lang="ts">
/**
 * Roadmap tab (cycle 23): Now (in progress) · Next (planned, plans.json order, "≈ cycle N") ·
 * Ideas (status "idea" or unknown: not fixed) · Done (collapsed, newest first).
 */
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Plan } from '@/api/types'
import { buildRoadmap } from '@/utils/roadmap'
import { formatDateTime } from '@/utils/format'
import { useL10n } from '@/composables/useL10n'

const props = defineProps<{ plans: Plan[] | null | undefined; cycle: number | null | undefined }>()

const { t, te } = useI18n()
const { locale } = useL10n()

const roadmap = computed(() => buildRoadmap(props.plans, props.cycle))
const isEmpty = computed(() => {
  const r = roadmap.value
  return !r.now.length && !r.next.length && !r.ideas.length && !r.done.length
})
const priorityLabel = (p: string) => (te(`claude.priority.${p}`) ? t(`claude.priority.${p}`) : p)
const planKey = (p: Plan, i: number) => `${p.id ?? ''}-${i}`
</script>

<template>
  <div class="roadmap" data-testid="roadmap">
    <p class="rm-note">{{ t('claude.roadmap.note') }}</p>

    <p v-if="isEmpty" class="card muted" data-testid="roadmap-empty">{{ t('claude.roadmap.empty') }}</p>

    <template v-else>
      <!-- Now -->
      <section class="rm-group rg-now" aria-labelledby="rm-now-h" data-group="now">
        <h2 id="rm-now-h">{{ t('claude.roadmap.now') }}</h2>
        <ul v-if="roadmap.now.length" class="plan-list">
          <li v-for="(p, i) in roadmap.now" :key="planKey(p, i)" class="plan" :data-plan-id="p.id">
            <p class="plan-title">
              <span class="pt-text">{{ p.title }}</span>
              <span class="plan-tags">
                <span v-if="cycle" class="est est-now">{{ t('claude.cycle', { n: cycle }) }}</span>
                <span class="prio" :class="`prio-${p.priority}`">{{ priorityLabel(p.priority) }}</span>
              </span>
            </p>
            <p v-if="p.description" class="plan-desc">{{ p.description }}</p>
          </li>
        </ul>
        <p v-else class="muted small rm-empty">{{ t('claude.roadmap.emptyNow') }}</p>
      </section>

      <!-- Next -->
      <section class="rm-group rg-next" aria-labelledby="rm-next-h" data-group="next">
        <h2 id="rm-next-h">{{ t('claude.roadmap.next') }}</h2>
        <ol v-if="roadmap.next.length" class="plan-list">
          <li v-for="(n, i) in roadmap.next" :key="planKey(n.plan, i)" class="plan" :data-plan-id="n.plan.id">
            <p class="plan-title">
              <span class="pt-text">{{ n.plan.title }}</span>
              <span class="plan-tags">
                <span v-if="n.cycle !== null" class="est" data-testid="estimate">{{ t('claude.roadmap.estimate', { n: n.cycle }) }}</span>
                <span class="prio" :class="`prio-${n.plan.priority}`">{{ priorityLabel(n.plan.priority) }}</span>
              </span>
            </p>
            <p v-if="n.plan.description" class="plan-desc">{{ n.plan.description }}</p>
          </li>
        </ol>
        <p v-else class="muted small rm-empty">{{ t('claude.roadmap.emptyNext') }}</p>
      </section>

      <!-- Ideas -->
      <section class="rm-group rg-ideas" aria-labelledby="rm-ideas-h" data-group="ideas">
        <h2 id="rm-ideas-h">{{ t('claude.roadmap.ideas') }}</h2>
        <p id="rm-ideas-label" class="not-fixed" data-testid="ideas-label">
          <span aria-hidden="true">~</span> {{ t('claude.roadmap.notFixed') }}
        </p>
        <ul v-if="roadmap.ideas.length" class="plan-list" aria-describedby="rm-ideas-label">
          <li v-for="(p, i) in roadmap.ideas" :key="planKey(p, i)" class="plan plan-idea" :data-plan-id="p.id">
            <p class="plan-title">
              <span class="pt-text">{{ p.title }}</span>
              <span class="plan-tags">
                <span class="prio" :class="`prio-${p.priority}`">{{ priorityLabel(p.priority) }}</span>
              </span>
            </p>
            <p v-if="p.description" class="plan-desc">{{ p.description }}</p>
          </li>
        </ul>
        <p v-else class="muted small rm-empty">{{ t('claude.roadmap.emptyIdeas') }}</p>
      </section>

      <!-- Done (collapsed) -->
      <details v-if="roadmap.done.length" class="rm-group rg-done" data-group="done">
        <summary>{{ t('claude.roadmap.done', { n: roadmap.done.length }) }}</summary>
        <ul class="plan-list">
          <li v-for="(p, i) in roadmap.done" :key="planKey(p, i)" class="plan" :data-plan-id="p.id">
            <p class="plan-title">
              <span class="pt-text">{{ p.title }}</span>
            </p>
            <p v-if="p.description" class="plan-desc">{{ p.description }}</p>
            <p v-if="p.done_at" class="plan-deployed" data-testid="plan-deployed">
              <time :datetime="p.done_at">{{ p.cycle != null ? t('claude.roadmap.deployed', { date: formatDateTime(p.done_at, locale), n: p.cycle }) : t('claude.roadmap.deployedOn', { date: formatDateTime(p.done_at, locale) }) }}</time>
            </p>
          </li>
        </ul>
      </details>
    </template>
  </div>
</template>

<style scoped>
.roadmap {
  display: grid;
  gap: 1rem;
}
.rm-note {
  margin: 0;
  padding: 0.6rem 0.8rem;
  border-radius: var(--radius-sm);
  background: var(--c-surface-2);
  color: var(--c-ink-soft);
  font-weight: 700;
  font-size: 0.92rem;
}
.muted {
  color: var(--c-muted);
  margin: 0;
}
.small {
  font-size: 0.88rem;
}
.rm-group {
  background: var(--c-card);
  border: 2px solid var(--c-line);
  border-top: 6px solid var(--rg);
  border-radius: var(--radius);
  padding: 0.9rem;
  min-width: 0;
}
.rm-group h2 {
  margin: 0 0 0.6rem;
  font-size: 1.2rem;
}
.rg-now { --rg: var(--c-primary); }
.rg-next { --rg: var(--c-orange); }
.rg-ideas {
  --rg: var(--c-locked);
  border-style: dashed;
  border-top-style: solid;
}
.rg-done { --rg: var(--c-green); }
.rg-done summary {
  cursor: pointer;
  font-weight: 900;
  font-size: 1.1rem;
  min-height: 44px;
  display: flex;
  align-items: center;
}
.rg-done[open] summary {
  margin-bottom: 0.5rem;
}
.not-fixed {
  margin: 0 0 0.6rem;
  display: inline-block;
  padding: 0.2rem 0.7rem;
  border-radius: 999px;
  border: 2px dashed var(--c-line);
  font-weight: 800;
  font-size: 0.88rem;
  color: var(--c-ink-soft);
}
.plan-list {
  list-style: none;
  padding: 0;
  margin: 0;
  display: grid;
  gap: 0.5rem;
}
.plan {
  background: var(--c-surface-2);
  border-radius: 12px;
  padding: 0.6rem 0.75rem;
  min-width: 0;
}
.plan-title {
  font-weight: 800;
  margin: 0;
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 0.3rem 0.5rem;
  align-items: flex-start;
}
.pt-text {
  min-width: 0;
  overflow-wrap: anywhere;
}
.plan-tags {
  display: inline-flex;
  flex-wrap: wrap;
  gap: 0.3rem;
  align-items: center;
}
.plan-desc {
  margin: 0.25rem 0 0;
  color: var(--c-ink-soft);
  font-size: 0.92rem;
  overflow-wrap: anywhere;
}
.plan-deployed {
  margin: 0.25rem 0 0;
  color: var(--c-ink-soft);
  font-size: 0.85rem;
}
.est,
.prio {
  flex: none;
  font-size: 0.72rem;
  font-weight: 900;
  border-radius: 999px;
  padding: 0.05rem 0.5rem;
  white-space: nowrap;
}
.est {
  background: var(--c-orange-soft);
  color: var(--c-orange-ink);
}
.est-now {
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
}
.prio {
  text-transform: uppercase;
  background: var(--c-locked-soft);
  color: var(--c-ink-soft);
}
.prio-high { background: var(--c-red-soft); color: var(--c-red-ink); }
.prio-medium { background: var(--c-yellow-soft); color: var(--c-yellow-ink); }
.prio-low { background: var(--c-teal-soft); color: var(--c-teal-ink); }

@media (min-width: 900px) {
  .roadmap {
    grid-template-columns: 1fr 1fr;
    align-items: start;
  }
  .rm-note,
  .roadmap > .card,
  .rg-now,
  .rg-done {
    grid-column: 1 / -1;
  }
}
</style>
