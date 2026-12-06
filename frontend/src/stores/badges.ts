import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api } from '@/api/client'
import type { Badge } from '@/api/types'

/** Badge catalogue + the current user's progress (GET /api/badges), shared by the nav, profile and /badges. */
export const useBadgesStore = defineStore('badges', () => {
  const badges = ref<Badge[]>([])
  const loaded = ref(false)
  let pending: Promise<void> | null = null

  const total = computed(() => badges.value.length)
  const earnedCount = computed(() => badges.value.filter((b) => !!b.earned_at).length)

  /** Load once (or again with `force`); errors propagate to the caller. */
  function load(force = false): Promise<void> {
    if (loaded.value && !force) return Promise.resolve()
    if (!pending) {
      pending = api
        .badges()
        .then((list) => {
          badges.value = list
          loaded.value = true
        })
        .finally(() => {
          pending = null
        })
    }
    return pending
  }

  /** Apply badges awarded by a finished session without a round-trip. */
  function award(list: Badge[] | undefined) {
    if (!list?.length) return
    const byKey = new Map(list.map((b) => [b.key, b]))
    const merged = badges.value.map((b) => byKey.get(b.key) ?? b)
    if (loaded.value) {
      for (const b of list) if (!badges.value.some((x) => x.key === b.key)) merged.push(b)
    }
    badges.value = merged
  }

  function reset() {
    badges.value = []
    loaded.value = false
  }

  return { badges, loaded, total, earnedCount, load, award, reset }
})
