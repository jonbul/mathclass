import { defineStore } from 'pinia'
import { ref } from 'vue'
import { api } from '@/api/client'
import type { Curriculum, Skill, World } from '@/api/types'

export const useCurriculumStore = defineStore('curriculum', () => {
  const data = ref<Curriculum | null>(null)
  const loading = ref(false)
  const error = ref<unknown>(null)

  async function load(force = false) {
    if (data.value && !force) return data.value
    loading.value = true
    error.value = null
    try {
      const c = await api.curriculum()
      c.worlds.sort((a, b) => a.order - b.order)
      c.worlds.forEach((w) => w.skills.sort((a, b) => a.order - b.order))
      data.value = c
    } catch (e) {
      error.value = e
    } finally {
      loading.value = false
    }
    return data.value
  }

  function findSkill(id: number): { world: World; skill: Skill } | null {
    for (const world of data.value?.worlds ?? []) {
      const skill = world.skills.find((s) => s.id === id)
      if (skill) return { world, skill }
    }
    return null
  }

  function invalidate() {
    data.value = null
  }

  return { data, loading, error, load, findSkill, invalidate }
})
