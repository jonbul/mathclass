<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { api } from '@/api/client'
import type { Duel, DuelSkill } from '@/api/types'
import { useL10n } from '@/composables/useL10n'
import { useCurriculumStore } from '@/stores/curriculum'
import { duelErrorKey } from '@/utils/duels'
import { useModalDialog } from '@/composables/useModalDialog'

/**
 * "Challenge <friend>" (cycle 12): pick a skill both can open — exactly the list the API returns,
 * nothing else — then confirm. No message field: a duel carries no text.
 */
const props = defineProps<{ friend: string | null }>()
const emit = defineEmits<{ close: []; created: [duel: Duel] }>()

const { t } = useI18n()
const { l } = useL10n()
const curriculum = useCurriculumStore()

const dlg = ref<HTMLDialogElement | null>(null)
const titleEl = ref<HTMLElement | null>(null)
const skills = ref<DuelSkill[]>([])
const loading = ref(false)
const loadErrorKey = ref<string | null>(null)
const chosen = ref<DuelSkill | null>(null)
const sending = ref(false)
const sendErrorKey = ref<string | null>(null)
const modal = useModalDialog(dlg, { onEscape: () => emit('close') })

/** The API's skills grouped by world (curriculum order is kept). */
const groups = computed(() => {
  const out: { key: string; title: string; skills: DuelSkill[] }[] = []
  for (const s of skills.value) {
    let g = out.find((x) => x.key === s.world_key)
    if (!g) {
      const w = curriculum.data?.worlds.find((x) => x.key === s.world_key)
      const n = curriculum.data ? curriculum.data.worlds.findIndex((x) => x.key === s.world_key) + 1 : 0
      g = { key: s.world_key, title: w ? (n > 0 ? t('duels.worldN', { n, world: l(w.title) }) : l(w.title)) : '', skills: [] }
      out.push(g)
    }
    g.skills.push(s)
  }
  return out
})

async function load(friend: string) {
  loading.value = true
  loadErrorKey.value = null
  skills.value = []
  chosen.value = null
  sendErrorKey.value = null
  curriculum.load().catch(() => null)
  try {
    skills.value = await api.duelSkills(friend)
  } catch (e) {
    loadErrorKey.value = duelErrorKey(e)
  } finally {
    loading.value = false
  }
}

watch(
  () => props.friend,
  async (f) => {
    await nextTick()
    if (f) {
      load(f)
      modal.open()
      titleEl.value?.focus()
    } else modal.close()
  },
  { immediate: true },
)

// Step changes remove the focused button: move focus to the heading (step 2) or the first skill (back).
watch(chosen, async (c, prev) => {
  await nextTick()
  if (c) titleEl.value?.focus()
  else if (prev) {
    const sel = `[data-skill="${prev.id}"]`
    ;(dlg.value?.querySelector<HTMLElement>(sel) ?? titleEl.value)?.focus()
  }
})

async function send() {
  if (!props.friend || !chosen.value || sending.value) return
  sending.value = true
  sendErrorKey.value = null
  try {
    const duel = await api.createDuel(props.friend, chosen.value.id)
    emit('created', duel)
  } catch (e) {
    sendErrorKey.value = duelErrorKey(e)
  } finally {
    sending.value = false
  }
}

function onCancel(e: Event) {
  e.preventDefault()
  emit('close')
}
function onBackdrop(e: MouseEvent) {
  if (e.target === dlg.value) emit('close')
}
</script>

<template>
  <dialog ref="dlg" class="dialog" aria-labelledby="ch-title" data-testid="challenge-dialog" @cancel="onCancel" @click="onBackdrop">
    <div v-if="friend" class="body">
      <h2 id="ch-title" ref="titleEl" tabindex="-1">
        <span aria-hidden="true">⚔️</span> {{ t('duels.challengeTitle', { name: friend }) }}
      </h2>

      <template v-if="!chosen">
        <p class="lead">{{ t('duels.pickSkill') }}</p>
        <div v-if="loading" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
        <p v-else-if="loadErrorKey" class="err" role="alert">{{ t(loadErrorKey) }}</p>
        <p v-else-if="!skills.length" class="empty" data-testid="no-skills">{{ t('duels.noSkills', { name: friend }) }}</p>
        <div v-else class="groups">
          <section v-for="g in groups" :key="g.key" class="group">
            <h3 v-if="g.title" class="group-title">{{ g.title }}</h3>
            <ul class="skills">
              <li v-for="s in g.skills" :key="s.id">
                <button type="button" class="skill" :data-skill="s.id" @click="chosen = s">
                  {{ l(s.title) }}
                </button>
              </li>
            </ul>
          </section>
        </div>
        <div class="actions">
          <button type="button" class="btn btn-ghost" @click="emit('close')">{{ t('common.cancel') }}</button>
        </div>
      </template>

      <template v-else>
        <div class="confirm" data-testid="challenge-confirm">
          <p class="vs">
            <span class="who">{{ t('duels.you') }}</span>
            <span class="vs-mark" aria-hidden="true">VS</span>
            <span class="who">{{ friend }}</span>
          </p>
          <p class="skill-name">{{ l(chosen.title) }}</p>
          <ul class="facts">
            <li>🧩 {{ t('duels.factSame', { total: 10 }) }}</li>
            <li>⏱ {{ t('duels.factTime') }}</li>
            <li>🙈 {{ t('duels.factNoHelp') }}</li>
          </ul>
        </div>
        <p v-if="sendErrorKey" class="err" role="alert" data-testid="challenge-error">{{ t(sendErrorKey) }}</p>
        <div class="actions">
          <button type="button" class="btn btn-ghost" :disabled="sending" @click="chosen = null">{{ t('duels.back') }}</button>
          <button type="button" class="btn btn-green" data-testid="challenge-send" :disabled="sending" @click="send">
            {{ sending ? t('common.loading') : t('duels.challengeSend', { name: friend }) }}
          </button>
        </div>
      </template>
    </div>
  </dialog>
</template>

<style scoped>
.dialog {
  border: 0;
  padding: 0;
  border-radius: var(--radius);
  max-width: min(480px, calc(100vw - 2rem));
  width: 100%;
  max-height: calc(100dvh - 2rem);
  box-shadow: 0 20px 60px rgba(var(--shadow-rgb), 0.35);
  color: var(--c-ink);
  background: var(--c-card);
}
.dialog[open] {
  animation: bounce-in 0.2s ease both;
}
.dialog::backdrop {
  background: rgba(20, 14, 52, 0.55);
}
.body {
  padding: 1.25rem;
  display: grid;
  gap: 0.6rem;
  min-width: 0;
}
h2 {
  margin: 0;
  font-size: 1.3rem;
  overflow-wrap: anywhere;
}
h2:focus {
  outline: none;
}
.lead,
.empty {
  margin: 0;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.err {
  margin: 0;
  padding: 0.6rem 0.8rem;
  border-radius: 12px;
  background: var(--c-red-soft);
  color: var(--c-red-ink);
  font-weight: 800;
}
.groups {
  display: grid;
  gap: 0.75rem;
}
.group-title {
  margin: 0 0 0.35rem;
  font-size: 0.85rem;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: var(--c-primary-dark);
}
.skills {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 0.4rem;
}
.skill {
  width: 100%;
  min-height: 48px;
  text-align: left;
  padding: 0.55rem 0.9rem;
  border-radius: 14px;
  border: 2px solid var(--c-line);
  background: var(--c-surface-2);
  color: var(--c-ink);
  font: inherit;
  font-weight: 800;
  cursor: pointer;
  overflow-wrap: anywhere;
}
.skill:hover {
  border-color: var(--c-primary);
  background: var(--c-primary-soft);
}
.confirm {
  text-align: center;
  padding: 0.75rem;
  border-radius: 16px;
  background: var(--c-primary-soft);
  color: var(--c-primary-dark);
}
.vs {
  margin: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-wrap: wrap;
  gap: 0.6rem;
  font-weight: 900;
  font-size: 1.15rem;
}
.who {
  overflow-wrap: anywhere;
  min-width: 0;
}
.vs-mark {
  font-family: var(--font-num);
  background: #d81b60;
  color: #fff;
  border-radius: 999px;
  padding: 0.1rem 0.6rem;
  font-size: 0.9rem;
}
.skill-name {
  margin: 0.4rem 0;
  font-weight: 900;
  font-size: 1.2rem;
  color: var(--c-ink);
  overflow-wrap: anywhere;
}
.facts {
  list-style: none;
  margin: 0;
  padding: 0;
  font-weight: 700;
  color: var(--c-ink-soft);
  display: grid;
  gap: 0.2rem;
}
.actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 0.6rem;
  margin-top: 0.4rem;
}
</style>
