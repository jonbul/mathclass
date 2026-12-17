<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { api, ApiError } from '@/api/client'
import type { AvatarCategory, AvatarPart, AvatarSpec } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useCurriculumStore } from '@/stores/curriculum'
import { useAvatarText } from '@/composables/useAvatarText'
import { announce } from '@/composables/useAnnouncer'
import { AVATAR_SLOTS, randomAvatar, resolveAvatar, sameAvatar, type AvatarSlot } from '@/utils/avatar'
import Avatar from './Avatar.vue'
import ErrorAlert from './ErrorAlert.vue'

/**
 * The avatar editor (cycle 40, on the Profile): a live preview, one row of swatches per part as a
 * WAI-ARIA radio group (roving tabindex; arrows move and pick, Home / End), Save and Randomise.
 * Locked parts show a lock and stay reachable with the arrows so their condition can be read, but
 * can never be picked (the server refuses them too). Randomise only uses unlocked parts.
 */
const emit = defineEmits<{ saved: [avatar: AvatarSpec] }>()
const { t } = useI18n()
const auth = useAuthStore()
const curriculum = useCurriculumStore()
const { partName, conditionText } = useAvatarText()

const seed = computed(() => auth.user?.id ?? auth.user?.username ?? '')
const categories = ref<AvatarCategory[]>([])
const loading = ref(true)
const loadError = ref<unknown>(null)
/** What the server has (the last saved look). */
const saved = ref<AvatarSpec>(resolveAvatar(auth.user?.avatar, seed.value))
/** What the preview shows. */
const draft = ref<AvatarSpec>({ ...saved.value })
const saving = ref(false)
const saveError = ref<unknown>(null)
const savedNote = ref(false)
/** Per row: the locked part last focused or tapped, whose condition is shown under the row. */
const detail = ref<Partial<Record<AvatarSlot, string>>>({})

const rows = computed(() =>
  AVATAR_SLOTS.map((slot) => ({ slot, parts: categories.value.find((c) => c.key === slot)?.parts ?? [] })).filter(
    (r) => r.parts.length > 0,
  ),
)
const dirty = computed(() => !sameAvatar(draft.value, saved.value))
const unlockedBySlot = computed(() => {
  const out: Partial<Record<AvatarSlot, string[]>> = {}
  for (const r of rows.value) out[r.slot] = r.parts.filter((p) => p.unlocked).map((p) => p.id)
  return out
})

async function load() {
  loading.value = true
  loadError.value = null
  try {
    const r = await api.avatarParts()
    categories.value = Array.isArray(r.categories) ? r.categories : []
    if (r.avatar) {
      saved.value = resolveAvatar(r.avatar, seed.value)
      draft.value = { ...saved.value }
    }
  } catch (e) {
    loadError.value = e
  } finally {
    loading.value = false
  }
}
onMounted(() => {
  load()
  // world names for the planet backgrounds (best effort; "world <n>" until then)
  curriculum.load().catch(() => undefined)
})

function partOf(slot: AvatarSlot, id: string): AvatarPart | undefined {
  return rows.value.find((r) => r.slot === slot)?.parts.find((p) => p.id === id)
}
function lockedText(slot: AvatarSlot, p: AvatarPart): string {
  const cond = conditionText(p.condition) || t('avatar.conditions.unknown')
  const prog = p.progress && p.progress.target > 0 ? ` ${t('avatar.progress', { current: p.progress.current, target: p.progress.target })}` : ''
  return `${t('avatar.lockedDetail', { part: partName(slot, p.id), condition: cond })}${prog}`
}
function swatchName(slot: AvatarSlot, p: AvatarPart): string {
  const name = partName(slot, p.id)
  if (p.unlocked) return name
  return t('avatar.lockedName', { part: name, condition: conditionText(p.condition) || t('avatar.conditions.unknown') })
}
function swatchTitle(slot: AvatarSlot, p: AvatarPart): string {
  if (!p.unlocked) return swatchName(slot, p)
  if (p.condition) return `${partName(slot, p.id)} · ${t('avatar.earned', { condition: conditionText(p.condition) })}`
  return partName(slot, p.id)
}
/** The look of a swatch: the draft with that part. */
function withPart(slot: AvatarSlot, id: string): AvatarSpec {
  return { ...draft.value, [slot]: id }
}

function choose(slot: AvatarSlot, p: AvatarPart) {
  savedNote.value = false
  saveError.value = null
  if (!p.unlocked) {
    detail.value = { ...detail.value, [slot]: p.id }
    return
  }
  detail.value = { ...detail.value, [slot]: undefined }
  draft.value = { ...draft.value, [slot]: p.id }
}

/** The swatch that takes Tab in a row: the chosen part, else the first. */
function tabStop(slot: AvatarSlot, parts: AvatarPart[]): string {
  return parts.some((p) => p.id === draft.value[slot]) ? draft.value[slot] : parts[0]?.id
}

const swatchEls = new Map<string, HTMLElement>()
function setEl(slot: string, id: string, el: unknown) {
  const k = `${slot}:${id}`
  if (el instanceof HTMLElement) swatchEls.set(k, el)
  else swatchEls.delete(k)
}
const focusedId = ref<Partial<Record<AvatarSlot, string>>>({})

function onKey(e: KeyboardEvent, slot: AvatarSlot, parts: AvatarPart[], i: number) {
  const n = parts.length
  let next = -1
  if (e.key === 'ArrowRight' || e.key === 'ArrowDown') next = (i + 1) % n
  else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') next = (i - 1 + n) % n
  else if (e.key === 'Home') next = 0
  else if (e.key === 'End') next = n - 1
  else if (e.key === ' ' || e.key === 'Enter') {
    e.preventDefault()
    choose(slot, parts[i])
    return
  }
  if (next < 0) return
  e.preventDefault()
  const p = parts[next]
  focusedId.value = { ...focusedId.value, [slot]: p.id }
  choose(slot, p)
  nextTick(() => swatchEls.get(`${slot}:${p.id}`)?.focus())
}
/** Roving tabindex: the focused locked swatch keeps Tab while focus is on it. */
function tabIndexOf(slot: AvatarSlot, parts: AvatarPart[], p: AvatarPart): number {
  const f = focusedId.value[slot]
  const stop = f && parts.some((x) => x.id === f) && !partOf(slot, f)?.unlocked ? f : tabStop(slot, parts)
  return p.id === stop ? 0 : -1
}

function randomise() {
  const next = randomAvatar(unlockedBySlot.value, draft.value)
  draft.value = next
  detail.value = {}
  focusedId.value = {}
  savedNote.value = false
  saveError.value = null
  announce(t('avatar.randomised'))
}

async function save() {
  if (saving.value) return
  saving.value = true
  saveError.value = null
  savedNote.value = false
  try {
    const u = await api.updateMe({ avatar: { ...draft.value } })
    auth.setUser(u)
    saved.value = resolveAvatar(u.avatar ?? draft.value, seed.value)
    draft.value = { ...saved.value }
    savedNote.value = true
    emit('saved', saved.value)
  } catch (e) {
    saveError.value = e
    // a part locked meanwhile or gone: reload the catalogue so the locks are right again
    if (e instanceof ApiError && (e.serverMessage === 'AVATAR_PART_LOCKED' || e.serverMessage === 'AVATAR_PART_UNKNOWN')) {
      const keep = draft.value
      await load()
      draft.value = keep
    }
  } finally {
    saving.value = false
  }
}
const saveErrorText = computed(() => {
  const e = saveError.value
  if (e instanceof ApiError && e.serverMessage === 'AVATAR_PART_LOCKED') return t('avatar.errorLocked')
  if (e instanceof ApiError && e.serverMessage === 'AVATAR_PART_UNKNOWN') return t('avatar.errorUnknown')
  return ''
})
</script>

<template>
  <div class="av-editor" data-testid="avatar-editor">
    <div class="av-top">
      <div class="av-preview" data-testid="avatar-preview">
        <Avatar :avatar="draft" :seed="seed" :size="120" :label="t('avatar.previewLabel')" class="av-big" />
      </div>
      <div class="av-actions">
        <button type="button" class="btn av-save" data-testid="avatar-save" :disabled="saving || loading || !!loadError" @click="save">
          {{ saving ? t('avatar.saving') : t('avatar.save') }}
        </button>
        <button type="button" class="btn btn-ghost av-random" data-testid="avatar-randomise" :disabled="loading || !!loadError" @click="randomise">
          <span aria-hidden="true">🎲</span> {{ t('avatar.randomise') }}
        </button>
        <p class="av-status" role="status">
          <span v-if="savedNote" class="av-saved" data-testid="avatar-saved">{{ t('avatar.saved') }}</span>
          <span v-else-if="dirty" class="av-dirty">{{ t('avatar.unsaved') }}</span>
        </p>
      </div>
    </div>
    <p class="muted av-hint">{{ t('avatar.hint') }}</p>
    <p v-if="saveErrorText" class="av-error" role="alert" data-testid="avatar-error">{{ saveErrorText }}</p>
    <ErrorAlert v-else-if="saveError" :error="saveError" />

    <div v-if="loading" class="loading"><span class="spinner" />{{ t('common.loading') }}</div>
    <div v-else-if="loadError">
      <p class="muted">{{ t('avatar.loadError') }}</p>
      <ErrorAlert :error="loadError" retry @retry="load" />
    </div>

    <template v-else>
    <div v-for="r in rows" :key="r.slot" class="av-row" :data-slot="r.slot">
      <h3 :id="`av-h-${r.slot}`" class="av-row-title">
        {{ t(`avatar.categories.${r.slot}`) }}<span class="av-current">: {{ partName(r.slot, draft[r.slot]) }}</span>
      </h3>
      <div class="av-swatches" role="radiogroup" :aria-labelledby="`av-h-${r.slot}`">
        <button
          v-for="(p, i) in r.parts"
          :key="p.id"
          :ref="(el) => setEl(r.slot, p.id, el)"
          type="button"
          role="radio"
          class="av-swatch"
          :class="{ on: draft[r.slot] === p.id, locked: !p.unlocked }"
          :aria-checked="draft[r.slot] === p.id ? 'true' : 'false'"
          :aria-disabled="p.unlocked ? undefined : 'true'"
          :aria-label="swatchName(r.slot, p)"
          :title="swatchTitle(r.slot, p)"
          :tabindex="tabIndexOf(r.slot, r.parts, p)"
          :data-part="p.id"
          :data-locked="p.unlocked ? undefined : 'true'"
          @click="choose(r.slot, p)"
          @focus="focusedId = { ...focusedId, [r.slot]: p.id }"
          @keydown="onKey($event, r.slot, r.parts, i)"
        >
          <Avatar :avatar="withPart(r.slot, p.id)" :seed="seed" :size="38" />
          <span v-if="!p.unlocked" class="av-lock" aria-hidden="true">
            <svg viewBox="0 0 16 16" width="14" height="14" focusable="false">
              <path d="M4.5 7V5.2a3.5 3.5 0 0 1 7 0V7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
              <rect x="3" y="7" width="10" height="7.5" rx="2" fill="currentColor" />
            </svg>
          </span>
        </button>
      </div>
      <p v-if="detail[r.slot] && partOf(r.slot, detail[r.slot]!)" class="av-detail" aria-live="polite" data-testid="avatar-locked-detail">
        <span aria-hidden="true">🔒</span> {{ lockedText(r.slot, partOf(r.slot, detail[r.slot]!)!) }}
      </p>
    </div>
    </template>
  </div>
</template>

<style scoped>
.av-editor {
  display: grid;
  gap: 0.75rem;
  min-width: 0;
}
.av-top {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.75rem 1rem;
}
.av-preview {
  flex: none;
  padding: 6px;
  border-radius: 50%;
  background: var(--c-primary-soft);
}
.av-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
  flex: 1 1 10rem;
}
.av-actions .btn {
  min-height: 44px;
  padding: 0.5rem 1rem;
}
.av-status {
  margin: 0;
  flex-basis: 100%;
  font-weight: 800;
  min-height: 1.4em;
}
.av-saved {
  color: var(--c-success);
}
.av-dirty {
  color: var(--c-muted);
}
.av-hint {
  margin: 0;
  font-weight: 700;
}
.av-error {
  margin: 0;
  color: var(--c-danger, #c62828);
  font-weight: 800;
}
.av-row {
  min-width: 0;
}
.av-row-title {
  margin: 0.25rem 0 0.4rem;
  font-size: 1.02rem;
  overflow-wrap: anywhere;
}
.av-current {
  font-weight: 700;
  color: var(--c-muted);
}
.av-swatches {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
}
.av-swatch {
  position: relative;
  width: 48px;
  height: 48px;
  padding: 0;
  display: grid;
  place-items: center;
  border-radius: 50%;
  border: 3px solid transparent;
  background: var(--c-card);
  box-shadow: 0 0 0 1px var(--c-line-strong);
  cursor: pointer;
}
.av-swatch:hover {
  box-shadow: 0 0 0 2px var(--c-primary);
}
.av-swatch.on {
  border-color: var(--c-primary);
  box-shadow: 0 0 0 2px var(--c-card), 0 0 0 4px var(--c-primary);
}
.av-swatch:focus-visible {
  outline: 3px solid var(--c-focus);
  outline-offset: 3px;
}
.av-swatch.locked {
  cursor: help;
}
.av-swatch.locked :deep(svg.avatar-svg) {
  opacity: 0.45;
  filter: grayscale(0.7);
}
.av-lock {
  position: absolute;
  right: -4px;
  bottom: -4px;
  width: 22px;
  height: 22px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  background: var(--c-ink);
  color: var(--c-card);
  box-shadow: 0 0 0 2px var(--c-card);
}
.av-detail {
  margin: 0.4rem 0 0;
  font-weight: 700;
  color: var(--c-ink-soft);
}
</style>
