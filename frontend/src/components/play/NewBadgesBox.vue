<script setup lang="ts">
import type { Badge } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import BadgeIcon from '@/components/BadgeIcon.vue'
import NewBadgesDialog from '@/components/NewBadgesDialog.vue'

/** Badges earned by a session: the list on the results, and the dialog that opens with them. */
defineProps<{ badges: Badge[]; open: boolean; title?: string; fallbackFocus?: HTMLElement | null }>()
const emit = defineEmits<{ close: [] }>()
const { l } = useL10n()
</script>

<template>
  <template v-if="badges.length">
    <div class="new-badges">
      <p v-if="title" class="nb-title">{{ title }}</p>
      <ul>
        <li v-for="b in badges" :key="b.key">
          <RouterLink to="/badges" class="nb-link">
            <BadgeIcon :icon="b.icon" :badge-key="b.key" :category="b.category" :size="40" />
            <span>{{ l(b.title) }}</span>
          </RouterLink>
        </li>
      </ul>
    </div>
    <NewBadgesDialog :badges="badges" :open="open" :fallback-focus="fallbackFocus" @close="emit('close')" />
  </template>
</template>

<style scoped>
.new-badges {
  margin: 0 auto 1rem;
  background: var(--c-yellow-soft);
  border-radius: var(--radius-sm);
  padding: 0.75rem 1rem;
  max-width: 480px;
}
.new-badges ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.5rem 1rem;
}
.nb-title {
  font-weight: 900;
  margin: 0;
  color: var(--c-green-ink);
}
.nb-link {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  min-height: 44px;
  text-decoration: none;
  color: var(--c-ink);
  font-weight: 800;
}
</style>
