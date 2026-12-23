/// <reference types="node" />
/**
 * Cycle 21 — interactive question types (match, order, number line) and world-themed rewards
 * (suggestion #5): encodings, the three inputs (tap, keyboard, optional drag, undo/reset,
 * Check enabled only when complete, live announcements), feedback / review rendering of the
 * correct arrangement, wiring in practice and QuestionCard, reward icons per world, the
 * per-world celebration, and the new strings in all five languages.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent } from 'vue'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { applyLocale, i18n } from '@/i18n'
import type { Question } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { announcement, clearAnnouncement, feedbackAnnouncement, questionAnnouncement } from '@/composables/useAnnouncer'
import {
  decodeIndices,
  encodeIndices,
  encodeMatch,
  enrichReview,
  formatRational,
  instructionKey,
  interactiveKind,
  matchRows,
  nearestTick,
  numberLineTicks,
  orderItems,
  parseRational,
  speakInteractiveAnswer,
  tickIndexOf,
  withInteractive,
  type InteractiveLike,
} from '@/utils/interactive'
import { CELEBRATION_STYLE, REWARD_BY_WORLD, REWARD_SHAPES, rewardFor } from '@/utils/rewards'
import { reducedMotion } from '@/utils/motion'
import MatchInput from '@/components/MatchInput.vue'
import OrderInput from '@/components/OrderInput.vue'
import NumberLineInput from '@/components/NumberLineInput.vue'
import InteractiveInput from '@/components/InteractiveInput.vue'
import AnswerView from '@/components/AnswerView.vue'
import StarRow from '@/components/StarRow.vue'
import RewardIcon from '@/components/RewardIcon.vue'
import WorldCelebration from '@/components/WorldCelebration.vue'
import QuestionCard from '@/components/QuestionCard.vue'
import PracticeView from '@/views/PracticeView.vue'
import en from '@/i18n/locales/en'
import es from '@/i18n/locales/es'
import eu from '@/i18n/locales/eu'
import ca from '@/i18n/locales/ca'
import gl from '@/i18n/locales/gl'
import { mockMatchMedia, routeFetch, user } from './helpers'

const L = (s: string) => ({ en: s, es: s, eu: s, ca: s, gl: s })
const tt = (k: string, p?: Record<string, unknown>) => i18n.global.t(k, p ?? {})

const MATCH = { left: ['3 × 4', '2 × 5', '6 × 1'], right: ['10', '6', '12'] }
const ORDER = { items: ['3/4', '1/4', '1/2', '1'], direction: 'asc' as const }
const LINE = { min: '0', max: '2', step: '1/4', labels: ['0', '1', '2'] }

beforeEach(() => {
  localStorage.clear()
  applyLocale('en')
  clearAnnouncement()
  mockMatchMedia(false)
  reducedMotion.value = false
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

const mountWith = <T,>(c: T, props: Record<string, unknown>) =>
  (mount as (c: unknown, o: unknown) => VueWrapper)(c, { props: { feedback: null, submitting: false, ...props }, global: { plugins: [i18n] }, attachTo: document.body })

const checkBtn = (w: VueWrapper) => w.get('[data-testid="ia-check"]')
const submitted = (w: VueWrapper) => (w.emitted('submit') ?? []).map((e) => e[0])

// ---------------------------------------------------------------- encodings / helpers
describe('interactive helpers', () => {
  it('index lists: encode with no spaces, decode only permutations (never a decimal)', () => {
    expect(encodeIndices([2, 0, 1])).toBe('2,0,1')
    expect(decodeIndices('2,0,1', 3)).toEqual([2, 0, 1])
    expect(decodeIndices('1,0', 2)).toEqual([1, 0])
    for (const bad of ['1,1,0', '0,1', '0,1,3', '0, 1, 2', '0.1,2', '', 'a,b,c', '-1,0,1']) expect(decodeIndices(bad, 3)).toBeNull()
    expect(decodeIndices(null, 3)).toBeNull()
    expect(encodeMatch([2, 0, null])).toBeNull()
    expect(encodeMatch([1, 1, 0])).toBeNull()
    expect(encodeMatch([2, 0, 1])).toBe('2,0,1')
  })

  it('rationals: fractions, decimals with either separator, negatives, mixed numbers', () => {
    expect(parseRational('3/4')).toEqual({ n: 3, d: 4 })
    expect(parseRational('6/8')).toEqual({ n: 3, d: 4 })
    expect(parseRational('0.75')).toEqual({ n: 3, d: 4 })
    expect(parseRational('0,6')).toEqual({ n: 3, d: 5 })
    expect(parseRational('−2')).toEqual({ n: -2, d: 1 })
    expect(parseRational('-1/2')).toEqual({ n: -1, d: 2 })
    expect(parseRational('-0.5')).toEqual({ n: -1, d: 2 })
    expect(parseRational('1 1/2')).toEqual({ n: 3, d: 2 })
    for (const bad of ['', 'x', '1/0', '3/4/5', null]) expect(parseRational(bad as string)).toBeNull()
    expect(formatRational({ n: 5, d: 4 }, 'fraction')).toBe('5/4')
    expect(formatRational({ n: 3, d: 5 }, 'decimal', 1)).toBe('0.6')
    expect(formatRational({ n: 2, d: 1 }, 'fraction')).toBe('2')
  })

  it('number line ticks: min + k·step, printed labels, answer strings in the line style', () => {
    const ticks = numberLineTicks(LINE)
    expect(ticks.map((t) => t.text)).toEqual(['0', '1/4', '1/2', '3/4', '1', '5/4', '3/2', '7/4', '2'])
    expect(ticks.filter((t) => t.label).map((t) => t.label)).toEqual(['0', '1', '2'])
    expect(ticks[4].pos).toBe(0.5)
    const dec = numberLineTicks({ min: '0', max: '1', step: '0.1', labels: ['0', '0.5', '1'] })
    expect(dec).toHaveLength(11)
    expect(dec[6].text).toBe('0.6')
    expect(dec[5].label).toBe('0.5')
    const ints = numberLineTicks({ min: '-5', max: '5', step: '1', labels: ['-5', '0', '5'] })
    expect(ints[3].text).toBe('-2')
    // broken payloads draw nothing (and never freeze the page)
    expect(numberLineTicks({ min: '0', max: '1', step: '0.3', labels: [] })).toEqual([])
    expect(numberLineTicks({ min: '2', max: '1', step: '1', labels: [] })).toEqual([])
    expect(numberLineTicks({ min: '0', max: '1000', step: '1', labels: [] })).toEqual([])
    expect(numberLineTicks({ min: '0', max: '1', step: '0', labels: [] })).toEqual([])
  })

  it('a tick is found by value: 0.75 is the 3/4 tick; nearest tick snaps a position', () => {
    const ticks = numberLineTicks(LINE)
    expect(tickIndexOf(ticks, '0.75')).toBe(3)
    expect(tickIndexOf(ticks, '3/4')).toBe(3)
    expect(tickIndexOf(ticks, '6/8')).toBe(3)
    expect(tickIndexOf(ticks, '0.8')).toBe(-1)
    expect(nearestTick(ticks, 0.4)).toBe(3)
    expect(nearestTick(ticks, -1)).toBe(0)
    expect(nearestTick(ticks, 7)).toBe(8)
  })

  it('kind detection needs valid data; classic kinds are not interactive', () => {
    expect(interactiveKind({ kind: 'match', match: MATCH })).toBe('match')
    expect(interactiveKind({ kind: 'order', order: ORDER })).toBe('order')
    expect(interactiveKind({ kind: 'number_line', number_line: LINE })).toBe('number_line')
    expect(interactiveKind({ kind: 'match', match: null })).toBeNull()
    expect(interactiveKind({ kind: 'match', match: { left: ['a', 'b'], right: ['c'] } })).toBeNull()
    expect(interactiveKind({ kind: 'number_line', number_line: { min: 'x', max: '1', step: '1', labels: [] } })).toBeNull()
    expect(interactiveKind({ kind: 'numeric' })).toBeNull()
    expect(interactiveKind({ kind: 'choice' })).toBeNull()
    expect(interactiveKind(null)).toBeNull()
  })

  it('answers as arrangements and as words', () => {
    expect(matchRows(MATCH, '2,0,1')).toEqual([
      { left: '3 × 4', right: '12' },
      { left: '2 × 5', right: '10' },
      { left: '6 × 1', right: '6' },
    ])
    expect(orderItems(ORDER, '1,2,0,3')).toEqual(['1/4', '1/2', '3/4', '1'])
    expect(matchRows(MATCH, '0,0,1')).toBeNull()
    expect(speakInteractiveAnswer({ kind: 'match', match: MATCH }, '2,0,1', 'en', tt)).toBe(
      '3 times 4 with 12; 2 times 5 with 10; 6 times 1 with 6',
    )
    expect(speakInteractiveAnswer({ kind: 'order', order: ORDER }, '1,2,0,3', 'en', tt)).toBe('1 over 4, 1 over 2, 3 over 4, 1')
    expect(speakInteractiveAnswer({ kind: 'number_line', number_line: LINE }, '3/4', 'en', tt)).toBe('3 over 4')
  })

  it('instruction keys per kind (desc orders say largest first)', () => {
    expect(instructionKey({ kind: 'match', match: MATCH })).toBe('interactive.matchInstruction')
    expect(instructionKey({ kind: 'order', order: ORDER })).toBe('interactive.orderInstructionAsc')
    expect(instructionKey({ kind: 'order', order: { ...ORDER, direction: 'desc' } })).toBe('interactive.orderInstructionDesc')
    expect(instructionKey({ kind: 'number_line', number_line: LINE })).toBe('interactive.numberLineInstruction')
    expect(instructionKey({ kind: 'numeric' })).toBeNull()
  })

  it('review items get the question data when the server review lacks it', () => {
    const qs = [
      { id: 'a', index: 0, kind: 'order', order: ORDER },
      { id: 'b', index: 1, kind: 'numeric' },
    ]
    const items: (InteractiveLike & { id: string; index: number; your_answer: string })[] = [
      { id: 'a', index: 0, your_answer: '0,1,2,3' },
      { id: 'b', index: 1, your_answer: '3' },
    ]
    const out = enrichReview(items, qs)
    expect(out[0].kind).toBe('order')
    expect(out[0].order).toEqual(ORDER)
    expect(out[1].kind).toBeUndefined()
    // data already there is kept
    const own = { kind: 'match', match: MATCH }
    expect(withInteractive(own, qs[0])).toBe(own)
  })
})

// ---------------------------------------------------------------- MatchInput
describe('MatchInput', () => {
  const left = (w: VueWrapper, i: number) => w.get(`[data-left="${i}"]`)
  const right = (w: VueWrapper, j: number) => w.get(`[data-right="${j}"]`)

  it('tap flow: left then right (and right then left); Check only when all are paired', async () => {
    const w = mountWith(MatchInput, { data: MATCH })
    expect(checkBtn(w).attributes('disabled')).toBeDefined()
    await left(w, 0).trigger('click')
    expect(left(w, 0).attributes('aria-pressed')).toBe('true')
    await flushPromises()
    expect(announcement.value).toBe('3 times 4 chosen. Now choose its partner.')
    await right(w, 2).trigger('click')
    await flushPromises()
    expect(announcement.value).toBe('3 times 4 matched with 12.')
    expect(left(w, 0).attributes('aria-pressed')).toBe('false')
    // pair shown with the left letter on both sides (not colour alone)
    expect(right(w, 2).get('.mt-badge').text()).toBe('A')
    expect(right(w, 2).classes()).toContain('pair-0')
    expect(left(w, 0).text()).toContain('matched with')
    expect(w.get('[data-testid="match-count"]').text()).toBe('1 of 3 matched')
    // right first, then left
    await right(w, 0).trigger('click')
    await left(w, 1).trigger('click')
    expect(checkBtn(w).attributes('disabled')).toBeDefined()
    await left(w, 2).trigger('click')
    await right(w, 1).trigger('click')
    expect(checkBtn(w).attributes('disabled')).toBeUndefined()
    await checkBtn(w).trigger('click')
    expect(submitted(w)).toEqual(['2,0,1'])
  })

  it('choosing a paired item undoes its pair; Undo and Start again', async () => {
    const w = mountWith(MatchInput, { data: MATCH })
    await left(w, 0).trigger('click')
    await right(w, 0).trigger('click')
    await left(w, 1).trigger('click')
    await right(w, 1).trigger('click')
    expect(w.get('[data-testid="match-count"]').text()).toBe('2 of 3 matched')
    // choosing a paired right item removes that pair and selects the item
    await right(w, 0).trigger('click')
    await flushPromises()
    expect(announcement.value).toBe('Pair undone: 3 times 4 and 10.')
    expect(right(w, 0).attributes('aria-pressed')).toBe('true')
    expect(w.get('[data-testid="match-count"]').text()).toBe('1 of 3 matched')
    // re-pair it with another left item
    await left(w, 2).trigger('click')
    expect(right(w, 0).get('.mt-badge').text()).toBe('C')
    // Undo removes the last pair made
    await w.get('[data-testid="match-undo"]').trigger('click')
    expect(right(w, 0).find('.mt-badge').text()).toBe('')
    expect(w.get('[data-testid="match-count"]').text()).toBe('1 of 3 matched')
    // Start again clears everything
    await w.get('[data-testid="match-reset"]').trigger('click')
    await flushPromises()
    expect(w.get('[data-testid="match-count"]').text()).toBe('0 of 3 matched')
    expect(announcement.value).toBe('All pairs removed.')
    expect(w.get('[data-testid="match-undo"]').attributes('disabled')).toBeDefined()
  })

  it('a pair can be moved by choosing a paired left item while a right item is selected', async () => {
    const w = mountWith(MatchInput, { data: MATCH })
    await left(w, 0).trigger('click')
    await right(w, 0).trigger('click')
    await right(w, 1).trigger('click')
    await left(w, 0).trigger('click')
    // left 0 now goes with right 1; right 0 is free again
    expect(right(w, 1).get('.mt-badge').text()).toBe('A')
    expect(right(w, 0).get('.mt-badge').text()).toBe('')
  })

  it('keyboard: every item is a native button (Tab, Enter, Space)', () => {
    const w = mountWith(MatchInput, { data: MATCH })
    const items = w.findAll('.mt-item')
    expect(items).toHaveLength(6)
    for (const b of items) expect(b.element.tagName).toBe('BUTTON')
    expect(w.findAll('[role="group"]')).toHaveLength(2)
  })

  it('feedback: rows marked ✓ / ✗ with text, no Check, nothing changes on tap', async () => {
    const w = mountWith(MatchInput, { data: MATCH, given: '2,1,0', feedback: { correct: false, correct_answer: '2,0,1' } })
    expect(w.find('[data-testid="ia-check"]').exists()).toBe(false)
    expect(left(w, 0).classes()).toContain('is-right')
    expect(left(w, 1).classes()).toContain('is-wrong')
    expect(left(w, 1).text()).toContain('wrong')
    await right(w, 0).trigger('click')
    expect(right(w, 0).get('.mt-badge').text()).toBe('C')
  })
})

// ---------------------------------------------------------------- OrderInput
describe('OrderInput', () => {
  const rows = (w: VueWrapper) => w.findAll('.ord-row').map((r) => r.get('.ord-val').text().replace(/\s+/g, ''))
  const handle = (w: VueWrapper, item: number) => w.get(`.ord-handle[data-item="${item}"]`)
  const rowOf = (w: VueWrapper, item: number) => w.get(`[data-row-item="${item}"]`)

  it('Move up / Move down buttons reorder and announce; Check sends the indices', async () => {
    const w = mountWith(OrderInput, { data: ORDER })
    expect(w.findAll('.ord-row')).toHaveLength(4)
    expect(rowOf(w, 0).get('.mv-up').attributes('disabled')).toBeDefined()
    expect(rowOf(w, 1).get('.mv-up').attributes('aria-label')).toBe('Move 1 over 4 up')
    await rowOf(w, 1).get('.mv-up').trigger('click')
    await flushPromises()
    expect(announcement.value).toBe('1 over 4 moved to position 1 of 4.')
    await rowOf(w, 2).get('.mv-up').trigger('click')
    // order is now 1, 2, 0, 3 → 1/4, 1/2, 3/4, 1
    await checkBtn(w).trigger('click')
    expect(submitted(w)).toEqual(['1,2,0,3'])
    expect(rows(w)).toHaveLength(4)
  })

  it('keyboard: Space/Enter picks up, arrows move, Space drops, Escape cancels', async () => {
    const w = mountWith(OrderInput, { data: ORDER })
    // pick up "3/4" (item 0) with the handle (Space / Enter fire a click on a button)
    await handle(w, 0).trigger('click')
    await flushPromises()
    expect(handle(w, 0).attributes('aria-pressed')).toBe('true')
    expect(announcement.value).toBe('3 over 4 picked up, position 1 of 4. Use the arrow keys, then Space to drop it.')
    await handle(w, 0).trigger('keydown', { key: 'ArrowDown' })
    await flushPromises()
    expect(announcement.value).toBe('3 over 4 moved to position 2 of 4.')
    await handle(w, 0).trigger('keydown', { key: 'ArrowDown' })
    await flushPromises()
    expect(document.activeElement).toBe(handle(w, 0).element)
    await handle(w, 0).trigger('click')
    await flushPromises()
    expect(announcement.value).toBe('3 over 4 dropped at position 3 of 4.')
    await checkBtn(w).trigger('click')
    expect(submitted(w)).toEqual(['1,2,0,3'])
    // arrows do nothing unless picked up
    await handle(w, 3).trigger('keydown', { key: 'ArrowUp' })
    expect(w.findAll('.ord-row').at(3)!.attributes('data-row-item')).toBe('3')
    // Escape puts it back where it started
    await handle(w, 3).trigger('click')
    await handle(w, 3).trigger('keydown', { key: 'Home' })
    expect(w.findAll('.ord-row').at(0)!.attributes('data-row-item')).toBe('3')
    await handle(w, 3).trigger('keydown', { key: 'Escape' })
    await flushPromises()
    expect(w.findAll('.ord-row').at(3)!.attributes('data-row-item')).toBe('3')
    expect(announcement.value).toBe('Move cancelled. 1 is back at position 4 of 4.')
    expect(handle(w, 3).attributes('aria-pressed')).toBe('false')
  })

  it('drag is optional but works: pointer moves reorder by row midpoints', async () => {
    const w = mountWith(OrderInput, { data: ORDER })
    w.findAll('.ord-row').forEach((r, i) => {
      vi.spyOn(r.element, 'getBoundingClientRect').mockReturnValue({ top: i * 60, height: 56, bottom: i * 60 + 56, left: 0, right: 300, width: 300, x: 0, y: i * 60, toJSON: () => ({}) } as DOMRect)
    })
    const h = handle(w, 0)
    await h.trigger('pointerdown', { clientY: 20, button: 0, pointerId: 1 })
    await h.trigger('pointermove', { clientY: 120, pointerId: 1 })
    await h.trigger('pointerup', { pointerId: 1 })
    await flushPromises()
    expect(w.findAll('.ord-row').map((r) => r.attributes('data-row-item'))).toEqual(['1', '2', '0', '3'])
    expect(announcement.value).toBe('3 over 4 moved to position 3 of 4.')
    // the click that follows a drag does not pick the item up
    await h.trigger('click')
    expect(handle(w, 0).attributes('aria-pressed')).toBe('false')
  })

  it('shows which end is smallest / largest (desc flips it)', () => {
    const asc = mountWith(OrderInput, { data: ORDER })
    expect(asc.findAll('.ord-end').map((e) => e.text())).toEqual(['▲ Smallest', '▼ Largest'])
    const desc = mountWith(OrderInput, { data: { ...ORDER, direction: 'desc' } })
    expect(desc.findAll('.ord-end').map((e) => e.text())).toEqual(['▲ Largest', '▼ Smallest'])
    expect(desc.get('ol').attributes('aria-label')).toBe('Items, largest first')
  })

  it('feedback: positions marked ✓ / ✗; no move buttons, no Check', () => {
    const w = mountWith(OrderInput, { data: ORDER, given: '1,0,2,3', feedback: { correct: false, correct_answer: '1,2,0,3' } })
    const states = w.findAll('.ord-row').map((r) => (r.classes().includes('is-right') ? '✓' : r.classes().includes('is-wrong') ? '✗' : '?'))
    expect(states).toEqual(['✓', '✗', '✗', '✓'])
    expect(w.find('.mv').exists()).toBe(false)
    expect(w.find('[data-testid="ia-check"]').exists()).toBe(false)
    expect(w.text()).toContain('right')
  })
})

// ---------------------------------------------------------------- NumberLineInput
describe('NumberLineInput', () => {
  const thumb = (w: VueWrapper) => w.get('[role="slider"]')

  it('slider semantics: min / max / now / valuetext spoken as words; Check after placing', async () => {
    const w = mountWith(NumberLineInput, { data: LINE })
    const s = thumb(w)
    expect(s.attributes('tabindex')).toBe('0')
    expect(s.attributes('aria-valuemin')).toBe('0')
    expect(s.attributes('aria-valuemax')).toBe('2')
    expect(s.attributes('aria-valuetext')).toBe('Not placed yet')
    expect(s.attributes('aria-label')).toBe('Number line from 0 to 2')
    expect(checkBtn(w).attributes('disabled')).toBeDefined()
    // first arrow places the marker where the ghost is (the middle), then steps
    await s.trigger('keydown', { key: 'ArrowRight' })
    expect(s.attributes('aria-valuenow')).toBe('1')
    await s.trigger('keydown', { key: 'ArrowLeft' })
    expect(s.attributes('aria-valuenow')).toBe('0.75')
    expect(s.attributes('aria-valuetext')).toBe('3 over 4')
    expect(w.get('[data-testid="nl-value"]').text()).toContain('Your choice:')
    expect(checkBtn(w).attributes('disabled')).toBeUndefined()
    await checkBtn(w).trigger('click')
    expect(submitted(w)).toEqual(['3/4'])
  })

  it('Home / End / Page keys; Enter checks once placed (and is not passed on)', async () => {
    const w = mountWith(NumberLineInput, { data: LINE })
    const s = thumb(w)
    await s.trigger('keydown', { key: 'End' })
    expect(s.attributes('aria-valuenow')).toBe('2')
    await s.trigger('keydown', { key: 'Home' })
    expect(s.attributes('aria-valuenow')).toBe('0')
    await s.trigger('keydown', { key: 'PageUp' })
    expect(s.attributes('aria-valuenow')).toBe('0.25')
    await s.trigger('keydown', { key: 'ArrowDown' })
    await s.trigger('keydown', { key: 'ArrowDown' })
    expect(s.attributes('aria-valuenow')).toBe('0')
    const outer = vi.fn()
    window.addEventListener('keydown', outer)
    await s.trigger('keydown', { key: 'Enter' })
    window.removeEventListener('keydown', outer)
    expect(outer).not.toHaveBeenCalled()
    expect(submitted(w)).toEqual(['0'])
  })

  it('tap on the line snaps to the nearest tick; dragging moves the marker', async () => {
    const w = mountWith(NumberLineInput, { data: LINE })
    const track = w.get('.nl-track').element
    vi.spyOn(track, 'getBoundingClientRect').mockReturnValue({ left: 100, width: 400, top: 0, height: 80, right: 500, bottom: 80, x: 100, y: 0, toJSON: () => ({}) } as DOMRect)
    const area = w.get('[data-testid="nl-area"]')
    await area.trigger('pointerdown', { clientX: 255, button: 0, pointerId: 1 }) // 0.3875 → 3/4
    await area.trigger('pointerup', { pointerId: 1 })
    expect(thumb(w).attributes('aria-valuetext')).toBe('3 over 4')
    expect(document.activeElement).toBe(thumb(w).element)
    await area.trigger('pointerdown', { clientX: 120, button: 0, pointerId: 1 })
    await area.trigger('pointermove', { clientX: 410, pointerId: 1 }) // 0.775 → 3/2
    await area.trigger('pointerup', { pointerId: 1 })
    expect(thumb(w).attributes('aria-valuenow')).toBe('1.5')
    await checkBtn(w).trigger('click')
    expect(submitted(w)).toEqual(['3/2'])
  })

  it('decimal lines send decimals; negative lines send negatives', async () => {
    const d = mountWith(NumberLineInput, { data: { min: '0', max: '1', step: '0.1', labels: ['0', '1'] } })
    await thumb(d).trigger('keydown', { key: 'ArrowRight' })
    await thumb(d).trigger('keydown', { key: 'ArrowRight' })
    await checkBtn(d).trigger('click')
    expect(submitted(d)).toEqual(['0.6'])
    const n = mountWith(NumberLineInput, { data: { min: '-5', max: '5', step: '1', labels: ['-5', '0', '5'] } })
    await thumb(n).trigger('keydown', { key: 'Home' })
    await thumb(n).trigger('keydown', { key: 'ArrowRight' })
    await checkBtn(n).trigger('click')
    expect(submitted(n)).toEqual(['-4'])
    expect(thumb(n).attributes('aria-valuetext')).toMatch(/minus 4|−4/)
  })

  it('feedback: marker red with a ✓ pin on the correct tick; read-only, keys ignored', async () => {
    const w = mountWith(NumberLineInput, { data: LINE, given: '1/2', feedback: { correct: false, correct_answer: '0.75' } })
    expect(thumb(w).classes()).toContain('is-wrong')
    expect(thumb(w).attributes('aria-readonly')).toBe('true')
    expect(w.find('[data-testid="nl-correct"]').exists()).toBe(true)
    await thumb(w).trigger('keydown', { key: 'End' })
    expect(thumb(w).attributes('aria-valuenow')).toBe('0.5')
    expect(w.find('[data-testid="ia-check"]').exists()).toBe(false)
  })

  it('touch targets: the marker is at least 24px (CSS)', () => {
    const src = readFileSync(resolve(__dirname, '../src/components/NumberLineInput.vue'), 'utf8')
    const m = /\.nl-thumb \{[^}]*width: (\d+)px;[^}]*height: (\d+)px/.exec(src)!
    expect(Number(m[1])).toBeGreaterThanOrEqual(24)
    expect(Number(m[2])).toBeGreaterThanOrEqual(24)
  })
})

// ---------------------------------------------------------------- dispatcher + AnswerView
describe('InteractiveInput and AnswerView', () => {
  it('InteractiveInput picks the input by kind', () => {
    expect(mountWith(InteractiveInput, { question: { kind: 'match', match: MATCH } }).find('[data-testid="match-input"]').exists()).toBe(true)
    expect(mountWith(InteractiveInput, { question: { kind: 'order', order: ORDER } }).find('[data-testid="order-input"]').exists()).toBe(true)
    expect(mountWith(InteractiveInput, { question: { kind: 'number_line', number_line: LINE } }).find('[data-testid="number-line-input"]').exists()).toBe(true)
  })

  const view = (answer: string, question: unknown) =>
    mount(AnswerView, { props: { answer, question: question as never, locale: 'en' }, global: { plugins: [i18n] } })

  it('renders the arrangement an answer encodes', () => {
    const m = view('2,0,1', { kind: 'match', match: MATCH })
    expect(m.findAll('[data-testid="answer-pairs"] li')).toHaveLength(3)
    expect(m.get('li').text()).toContain('↔')
    expect(m.get('li').text()).toContain('12')
    const o = view('1,2,0,3', { kind: 'order', order: ORDER })
    expect(o.findAll('[data-testid="answer-order"] .av-chip').map((c) => c.text().replace(/\s/g, ''))).toEqual(['14', '12', '34', '1'])
    expect(o.text()).toContain('<')
    const l = view('3/4', { kind: 'number_line', number_line: LINE })
    expect(l.find('[data-testid="answer-line"]').exists()).toBe(true)
    expect(l.find('.nl-pin').exists()).toBe(true)
    // classic answers and undecodable ones stay plain text
    expect(view('42', null).text()).toBe('42')
    expect(view('9,9', { kind: 'match', match: MATCH }).find('[data-testid="answer-pairs"]').exists()).toBe(false)
  })
})

// ---------------------------------------------------------------- announcements
describe('announcements for interactive questions', () => {
  it('question announcement carries the instruction; feedback reads the arrangement', () => {
    expect(questionAnnouncement(tt, 2, 5, { locale: 'en', instruction: tt('interactive.matchInstruction') })).toBe(
      'Question 2 of 5. Match each item with its partner.',
    )
    expect(
      feedbackAnnouncement(tt, 'en', { correct: false, correct_answer: '1,2,0,3' }, { spokenAnswer: '1 over 4, 1 over 2, 3 over 4, 1' }),
    ).toBe('Not quite. The correct answer is 1 over 4, 1 over 2, 3 over 4, 1.')
  })
})

// ---------------------------------------------------------------- QuestionCard (exam, daily, duel)
describe('QuestionCard with interactive questions', () => {
  const q = (over: Partial<Question>): Question =>
    ({ id: 'q', index: 0, kind: 'order', prompt: L('Order'), expression: '', choices: null, input: 'order', order: ORDER, ...over }) as Question

  it('renders the interactive input instead of the answer box and emits its answer', async () => {
    const w = mount(QuestionCard, {
      props: { question: q({}), feedback: null, submitting: false, negatives: false, active: true },
      global: { plugins: [i18n] },
      attachTo: document.body,
    })
    expect(w.find('input.answer-input').exists()).toBe(false)
    expect(w.find('[data-testid="order-input"]').exists()).toBe(true)
    // global Enter / digits do not submit an interactive question
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' }))
    window.dispatchEvent(new KeyboardEvent('keydown', { key: '1' }))
    expect(w.emitted('submit')).toBeUndefined()
    await w.get('[data-testid="ia-check"]').trigger('click')
    expect(w.emitted('submit')![0]).toEqual(['0,1,2,3'])
    w.unmount()
  })

  it('a match question in a resumed screen shows the given answer', () => {
    const w = mount(QuestionCard, {
      props: {
        question: q({ kind: 'match', match: MATCH, order: null }),
        feedback: { correct: true, correct_answer: '2,0,1', explanation: null, answered: 1, correct_count: 1 },
        submitting: false,
        negatives: false,
        active: true,
        given: '2,0,1',
      },
      global: { plugins: [i18n] },
    })
    expect(w.get('[data-right="2"] .mt-badge').text()).toBe('A')
    expect(w.get('[data-right="0"] .mt-badge').text()).toBe('B')
    expect(w.find('[data-testid="ia-check"]').exists()).toBe(false)
  })
})

// ---------------------------------------------------------------- practice wiring
async function mountPractice(answerBody: Record<string, unknown>) {
  const calls = routeFetch([
    { path: '/curriculum', body: { worlds: [{ id: 1, key: 'trigonometry', order: 1, title: L('W'), description: L(''), unlocked: true,
      skills: [{ id: 7, key: 's', order: 1, title: L('S'), description: L(''), unlocked: true, stars: 0, best_score: 0, lesson_seen: true }] }] } },
    { method: 'POST', path: '/skills/7/sessions', body: { session_id: 's1', skill_id: 7, total: 2, questions: [
      { id: 'q0', index: 0, kind: 'numeric', input: 'integer', prompt: L('Add'), expression: '1 + 1 = ?', choices: null },
      { id: 'q1', index: 1, kind: 'match', input: 'match', prompt: L('Match'), expression: '', choices: null, match: MATCH },
    ] } },
    { method: 'POST', path: '/sessions/s1/answer', body: answerBody },
    { method: 'POST', path: '/sessions/s1/finish', body: { correct_count: 1, total: 2, stars: 2, xp_gained: 10, total_xp: 10, level: 1, level_up: false,
      streak_days: 1, unlocked_skill_ids: [], new_badges: [], duration_ms: 1000, new_record: false } },
    // the server review without the structured data: the session's own questions fill it in
    { path: '/sessions/s1/review', body: { questions: [
      { id: 'q1', index: 1, prompt: L('Match'), expression: '', your_answer: '0,1,2', correct_answer: '2,0,1', correct: false, explanation: null },
    ] } },
  ])
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/learn', component: { template: '<div />' } },
      { path: '/lesson/:skillId', name: 'lesson', component: { template: '<div />' } },
      { path: '/practice/:skillId(\\d+)', name: 'practice', component: PracticeView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
    ],
  })
  router.push('/practice/7')
  await router.isReady()
  useAuthStore().setUser(user() as never)
  const App = defineComponent({ template: '<RouterView />' })
  const wrapper = mount(App, { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
  await flushPromises()
  return { wrapper, calls }
}

describe('practice session with a match question', () => {
  it('announces the instruction, sends the encoded answer, shows the correct arrangement and the review', async () => {
    const { wrapper: w, calls } = await mountPractice({ correct: false, correct_answer: '2,0,1', explanation: null, diagnosis: null, answered: 1, correct_count: 0 })
    await w.get('input#answer').setValue('2')
    await w.get('form.answer-form').trigger('submit')
    await flushPromises()
    await w.findAll('button').find((b) => b.text() === 'Next')!.trigger('click')
    await flushPromises()
    expect(announcement.value).toBe('Question 2 of 2. Match each item with its partner.')
    expect(document.activeElement?.id).toBe('answer-prompt')
    expect(w.find('input#answer').exists()).toBe(false)
    expect(w.find('.kbd-hint').exists()).toBe(false)
    for (const [l, r] of [[0, 0], [1, 1], [2, 2]]) {
      await w.get(`[data-left="${l}"]`).trigger('click')
      await w.get(`[data-right="${r}"]`).trigger('click')
    }
    await w.get('[data-testid="ia-check"]').trigger('click')
    await flushPromises()
    expect(calls.filter((c) => c.path === '/sessions/s1/answer').at(-1)!.body).toEqual({ question_id: 'q1', answer: '0,1,2', question_index: 1 })
    expect(announcement.value).toBe('Not quite. The correct answer is 3 times 4 with 12; 2 times 5 with 10; 6 times 1 with 6.')
    const arr = w.get('[data-testid="fb-arrangement"]')
    expect(arr.text()).toContain('The correct answer:')
    expect(arr.findAll('[data-testid="answer-pairs"] li')).toHaveLength(3)
    await w.findAll('button').find((b) => b.text() === 'See results')!.trigger('click')
    await flushPromises()
    // results: the world's reward icon (coast → shells) and its celebration
    expect(w.get('.res-stars').attributes('data-reward')).toBe('shell')
    expect(w.get('.res-stars').attributes('aria-label')).toBe('2 of 3 stars')
    expect(w.get('[data-testid="world-celebration"]').attributes('data-reward')).toBe('shell')
    // review: both answers drawn as pairs
    expect(w.findAll('.review-item [data-testid="answer-pairs"]')).toHaveLength(2)
    w.unmount()
  })
})

// ---------------------------------------------------------------- rewards
describe('world-themed rewards', () => {
  const WORLDS = ['numbers', 'addition_subtraction', 'multiplication_division', 'fractions_decimals', 'percent_ratio', 'integers_powers', 'algebra_1', 'geometry', 'algebra_2', 'trigonometry', 'calculus', 'statistics', 'coordinates', 'exp_log', 'adv_calculus', 'logic_matrices', 'algebra_3', 'function_study']

  it('one distinct icon set per world; unknown worlds get stars', () => {
    const kinds = WORLDS.map(rewardFor)
    expect(new Set(kinds).size).toBe(WORLDS.length)
    expect(kinds).not.toContain('star')
    expect(rewardFor('future_world')).toBe('star')
    expect(rewardFor(null)).toBe('star')
    expect(Object.keys(REWARD_BY_WORLD).sort()).toEqual([...WORLDS].sort())
    for (const k of [...kinds, 'star' as const]) {
      expect(REWARD_SHAPES[k].length).toBeGreaterThan(0)
      for (const s of REWARD_SHAPES[k]) expect(s.d).toMatch(/^M/)
      expect(CELEBRATION_STYLE[k]).toMatch(/^(rise|fall|spin|twinkle|roll|swing|grow|sail|flip)$/)
    }
  })

  it('StarRow draws the world icon, keeps "N of 3 stars" and greys the empty slots', () => {
    const w = mount(StarRow, { props: { stars: 2, world: 'calculus' }, global: { plugins: [i18n] } })
    expect(w.attributes('role')).toBe('img')
    expect(w.attributes('aria-label')).toBe('2 of 3 stars')
    expect(w.attributes('data-reward')).toBe('planet')
    const svgs = w.findAll('svg')
    expect(svgs).toHaveLength(3)
    expect(svgs.map((s) => s.classes().includes('on'))).toEqual([true, true, false])
    expect(svgs[2].get('path').attributes('fill')).toBe('var(--c-star-empty)')
    for (const s of svgs) expect(s.attributes('aria-hidden')).toBe('true')
    // no external images (CSP): inline SVG only
    expect(w.html()).not.toMatch(/<img|href=/)
    const plain = mount(StarRow, { props: { stars: 3 }, global: { plugins: [i18n] } })
    expect(plain.attributes('data-reward')).toBe('star')
  })

  it('every reward icon renders as inline SVG paths', () => {
    for (const k of Object.keys(REWARD_SHAPES)) {
      const w = mount(RewardIcon, { props: { kind: k as never } })
      expect(w.find('svg').attributes('data-reward')).toBe(k)
      expect(w.findAll('path').length).toBe(REWARD_SHAPES[k as keyof typeof REWARD_SHAPES].length)
    }
  })

  it('the map uses the world icon on skill nodes and in the world header', () => {
    const src = readFileSync(resolve(__dirname, '../src/views/LearnView.vue'), 'utf8')
    expect(src).toContain('<StarRow :stars="s.stars" :size="18" :world="w.key" />')
    expect(src).toContain('<RewardIcon :kind="rewardFor(w.key)"')
  })

  it('celebration: themed per world, decorative, skipped under reduced motion', () => {
    const w = mount(WorldCelebration, { props: { world: 'multiplication_division' } })
    const el = w.get('[data-testid="world-celebration"]')
    expect(el.attributes('aria-hidden')).toBe('true')
    expect(el.classes()).toContain('cele-fall')
    expect(el.findAll('svg[data-reward="apple"]').length).toBeGreaterThan(0)
    expect(mount(WorldCelebration, { props: { world: 'algebra_1' } }).get('.world-cele').classes()).toContain('cele-spin')
    reducedMotion.value = true
    expect(mount(WorldCelebration, { props: { world: 'numbers' } }).find('[data-testid="world-celebration"]').exists()).toBe(false)
  })
})

// ---------------------------------------------------------------- i18n
describe('cycle 21 strings', () => {
  const ALL = { en, es, eu, ca, gl }
  it('every interactive string exists in all five languages, with the same placeholders', () => {
    const keys = Object.keys(en.interactive)
    expect(keys.length).toBeGreaterThan(30)
    for (const [name, loc] of Object.entries(ALL)) {
      const block = (loc as typeof en).interactive
      expect(Object.keys(block).sort(), name).toEqual([...keys].sort())
      for (const k of keys) {
        const ph = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort()
        expect(ph(block[k as keyof typeof block]), `${name}.${k}`).toEqual(ph(en.interactive[k as keyof typeof en.interactive]))
      }
    }
  })
  it('Catalan uses typographic apostrophes', () => {
    for (const s of Object.values(ca.interactive)) expect(s).not.toContain("'")
    expect(ca.interactive.orderInstructionAsc).toContain('’')
  })
  it('instructions read in every language', () => {
    for (const l of ['en', 'es', 'eu', 'ca', 'gl'] as const) {
      applyLocale(l)
      expect(tt('interactive.numberLineLabel', { min: '0', max: '2' })).toContain('2')
      expect(tt('interactive.moved', { item: 'x', pos: 2, total: 4 })).toMatch(/2.*4/)
    }
    applyLocale('en')
  })
})

describe('malformed interactive answers (400 invalid_answer)', () => {
  it('shows the message and keeps the question answerable', async () => {
    const calls = routeFetch([
      { path: '/curriculum', body: { worlds: [{ id: 1, key: 'numbers', order: 1, title: L('W'), description: L(''), unlocked: true,
        skills: [{ id: 7, key: 's', order: 1, title: L('S'), description: L(''), unlocked: true, stars: 0, best_score: 0, lesson_seen: true }] }] } },
      { method: 'POST', path: '/skills/7/sessions', body: { session_id: 's1', skill_id: 7, total: 1, questions: [
        { id: 'q0', index: 0, kind: 'number_line', input: 'number_line', prompt: L('Place it'), expression: '', choices: null, number_line: LINE },
      ] } },
      { method: 'POST', path: '/sessions/s1/answer', status: 400, body: { error: 'invalid_answer', message: 'bad' } },
    ])
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/learn', component: { template: '<div />' } },
        { path: '/lesson/:skillId', name: 'lesson', component: { template: '<div />' } },
        { path: '/practice/:skillId(\\d+)', name: 'practice', component: PracticeView, props: (r) => ({ skillId: Number(r.params.skillId) }) },
      ],
    })
    router.push('/practice/7')
    await router.isReady()
    useAuthStore().setUser(user() as never)
    const w = mount(defineComponent({ template: '<RouterView />' }), { global: { plugins: [pinia, router, i18n] }, attachTo: document.body })
    await flushPromises()
    // an empty expression is not drawn for interactive questions
    expect(w.find('#answer-expr').exists()).toBe(false)
    await w.get('[role="slider"]').trigger('keydown', { key: 'End' })
    await w.get('[data-testid="ia-check"]').trigger('click')
    await flushPromises()
    expect(calls.filter((c) => c.path === '/sessions/s1/answer')).toHaveLength(1)
    expect(w.text()).toContain("That answer couldn't be read.")
    expect(w.find('.feedback').exists()).toBe(false)
    expect(w.get('[data-testid="ia-check"]').attributes('disabled')).toBeUndefined()
    w.unmount()
  })
})

describe('api client', () => {
  it('knows the invalid_answer code', async () => {
    routeFetch([{ method: 'POST', path: '/sessions/s/answer', status: 400, body: { error: 'invalid_answer', message: 'x' } }])
    const { api, ApiError } = await import('@/api/client')
    const e = await api.answer('s', { question_id: 'q', answer: '1,1' }).catch((x) => x)
    expect(e).toBeInstanceOf(ApiError)
    expect(e.code).toBe('invalid_answer')
    expect(e.status).toBe(400)
  })
})

describe('exam-style screens keep the correct answer for the end', () => {
  it('QuestionCard: after answering, no ✓ pin / per-row marks — only right or wrong', () => {
    const fb = { correct: false, correct_answer: '3/4', explanation: null, answered: 1, correct_count: 0 }
    const w = mount(QuestionCard, {
      props: { question: { id: 'q', index: 0, kind: 'number_line', prompt: L('Place'), expression: '', choices: null, number_line: LINE } as Question,
        feedback: fb, submitting: false, negatives: false, active: true, given: '1/2' },
      global: { plugins: [i18n] },
    })
    expect(w.get('[role="slider"]').classes()).toContain('is-wrong')
    expect(w.find('[data-testid="nl-correct"]').exists()).toBe(false)
    const m = mount(QuestionCard, {
      props: { question: { id: 'q', index: 0, kind: 'match', prompt: L('Match'), expression: '', choices: null, match: MATCH } as Question,
        feedback: { ...fb, correct_answer: '2,0,1' }, submitting: false, negatives: false, active: true, given: '2,1,0' },
      global: { plugins: [i18n] },
    })
    expect(m.findAll('.is-right, .is-wrong')).toHaveLength(0)
    // practice reveals (default)
    const p = mountWith(InteractiveInput, { question: { kind: 'number_line', number_line: LINE }, given: '1/2', feedback: fb })
    expect(p.find('[data-testid="nl-correct"]').exists()).toBe(true)
  })
})
