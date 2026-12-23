<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '@/api/client'
import { LOCALES, type Locale, type Worksheet, type WorksheetCount, type WorksheetQuestion as WQ } from '@/api/types'
import { useAuthStore } from '@/stores/auth'
import { useL10n } from '@/composables/useL10n'
import { isLocaleLoaded, loadLocale, localeFailed } from '@/i18n'
import { announce } from '@/composables/useAnnouncer'
import { pickL10n } from '@/utils/l10n'
import { paperForm, parseCount, parseLang, parseSeed, WORKSHEET_COUNTS, worksheetQuery } from '@/utils/worksheet'
import ErrorAlert from '@/components/ErrorAlert.vue'
import MathText from '@/components/MathText.vue'
import WorksheetQuestion from '@/components/WorksheetQuestion.vue'

/**
 * `/worksheet/:skillId?count=10|20&seed=&lang=` (cycle 38): a printable worksheet. The screen shows
 * the options (count, answer key, sheet language for teachers), "Print" and "New questions", and a
 * paper preview; printing hides the app chrome and the options (print CSS below): page 1 the title,
 * name / date / class lines and the numbered questions, then the answer key on a page of its own.
 * The seed is always in the URL once the sheet is loaded, so the link reprints the same sheet.
 */
const props = defineProps<{ skillId: number }>()
const { t } = useI18n()
const { locale: uiLocale } = useL10n()
const route = useRoute()
const router = useRouter()
const auth = useAuthStore()

const NAMES: Record<Locale, string> = { eu: 'Euskara', es: 'Español', ca: 'Català', gl: 'Galego', en: 'English' }

const sheet = ref<Worksheet | null>(null)
const loading = ref(true)
const error = ref<unknown>(null)
const includeKey = ref(true)
let pendingAnnounce = false
let ctl: AbortController | null = null

const count = computed<WorksheetCount>(() => parseCount(route.query.count))
const seed = computed(() => parseSeed(route.query.seed))
/** Teachers may print in another language; everybody else gets the app's. */
const pickedLang = computed(() => (auth.isTeacher ? parseLang(route.query.lang) : null))
/** The picked language's texts may have to be downloaded first (cycle 42); if that fails the sheet stays in the app's language. */
const sheetLocale = computed<Locale>(() => (pickedLang.value && isLocaleLoaded(pickedLang.value) ? pickedLang.value : uiLocale.value))
const langLoading = ref(false)
watch(
  pickedLang,
  async (lang) => {
    if (!lang || isLocaleLoaded(lang)) return
    langLoading.value = true
    try {
      await loadLocale(lang)
    } catch {
      localeFailed.value = true
    } finally {
      langLoading.value = false
    }
  },
  { immediate: true },
)
const sl = (v: Parameters<typeof pickL10n>[0]) => pickL10n(v, sheetLocale.value)
const st = (k: string, p: Record<string, unknown> = {}) => t(k, p, { locale: sheetLocale.value })

const isLocked = computed(() => error.value instanceof ApiError && error.value.code === 'forbidden')
const skillTitle = computed(() => (sheet.value ? pickL10n(sheet.value.title, uiLocale.value) : ''))
const pageTitle = computed(() => (skillTitle.value ? t('worksheet.pageTitle', { skill: skillTitle.value }) : t('worksheet.open')))

function setQuery(over: { count?: WorksheetCount; seed?: string | null; lang?: Locale | null }) {
  const q = worksheetQuery({
    count: over.count ?? count.value,
    seed: 'seed' in over ? over.seed : seed.value,
    lang: 'lang' in over ? over.lang : pickedLang.value,
  })
  return router.replace({ name: 'worksheet', params: { skillId: props.skillId }, query: q })
}

async function load() {
  // the sheet on screen already is this one (the URL just got its seed)
  const s = sheet.value
  if (s && s.skill_id === props.skillId && s.count === count.value && seed.value === s.seed) return
  ctl?.abort()
  const mine = (ctl = new AbortController())
  loading.value = true
  error.value = null
  try {
    const ws = await api.worksheet(props.skillId, { count: count.value, seed: seed.value }, { signal: mine.signal })
    if (mine !== ctl) return
    sheet.value = ws
    loading.value = false
    // no seed in the link yet (first open, "New questions"): write the server's one, so the URL reprints it
    if (ws.seed && ws.seed !== seed.value) await setQuery({ seed: ws.seed })
    if (pendingAnnounce) {
      pendingAnnounce = false
      announce(t('worksheet.newReady', { seed: ws.seed }))
    }
  } catch (e) {
    if (mine !== ctl) return
    sheet.value = null
    error.value = e
    loading.value = false
  }
}

function newQuestions() {
  pendingAnnounce = true
  sheet.value = null
  if (seed.value) setQuery({ seed: null })
  else load()
}
function onCount(e: Event) {
  setQuery({ count: parseCount((e.target as HTMLSelectElement).value) })
}
function onLang(e: Event) {
  setQuery({ lang: parseLang((e.target as HTMLSelectElement).value) })
}
function print() {
  window.print()
}

/** The answer key's line for one question (letters for choice / match / order). */
function keyLetters(q: WQ): string | null {
  const a = q.answer
  const form = paperForm(q)
  if (form === 'choice') return a.letter
  if (form === 'match' && a.letters?.length) return a.letters.map((x, i) => `${i + 1} → ${x}`).join(', ')
  if (form === 'order' && a.letters?.length) return a.letters.join(q.order?.direction === 'desc' ? ' > ' : ' < ')
  return null
}

/**
 * One column for the key when the working is long or holds a matrix (cycle 38 QA): two narrow
 * columns shrank it to an unreadable size.
 */
const keyOneColumn = computed(() =>
  (sheet.value?.questions ?? []).some((q) => {
    const w = q.working ? sl(q.working) : ''
    return w.length > 70 || w.includes('[[') || q.answer.text.includes('[[')
  }),
)

watch(() => [props.skillId, count.value, seed.value] as const, load)
watch(pageTitle, (v) => (document.title = `${v} · MathClass`))

let oldTitle = ''
onMounted(() => {
  oldTitle = document.title
  document.documentElement.classList.add('ws-print-page')
  load()
})
onBeforeUnmount(() => {
  ctl?.abort()
  document.documentElement.classList.remove('ws-print-page')
  if (oldTitle) document.title = oldTitle
})
</script>

<template>
  <div class="ws-page">
    <section class="ws-controls card ws-no-print" :aria-label="t('worksheet.controls')" data-testid="ws-controls">
      <h1 class="ws-h1">{{ pageTitle }}</h1>
      <p class="ws-hint">{{ t('worksheet.previewHint') }}</p>
      <div class="ws-options">
        <div class="ws-field">
          <label for="ws-count">{{ t('worksheet.count') }}</label>
          <select id="ws-count" class="input select" :value="count" data-testid="ws-count" @change="onCount">
            <option v-for="n in WORKSHEET_COUNTS" :key="n" :value="n">{{ t('worksheet.countOption', { n }) }}</option>
          </select>
        </div>
        <div v-if="auth.isTeacher" class="ws-field">
          <label for="ws-lang">{{ t('worksheet.language') }}</label>
          <select id="ws-lang" class="input select" :value="pickedLang ?? ''" data-testid="ws-lang" @change="onLang">
            <option value="">{{ t('worksheet.languageUi') }}</option>
            <option v-for="lc in LOCALES" :key="lc" :value="lc" :lang="lc">{{ NAMES[lc] }}</option>
          </select>
        </div>
        <label class="ws-check">
          <input v-model="includeKey" type="checkbox" data-testid="ws-key-toggle" />
          <span>{{ t('worksheet.includeKey') }}</span>
        </label>
        <p v-if="sheet" class="ws-seed">
          {{ t('worksheet.seedLabel') }}: <strong data-testid="ws-seed">{{ sheet.seed }}</strong>
        </p>
      </div>
      <div class="ws-actions">
        <button type="button" class="btn btn-green" :disabled="!sheet" data-testid="ws-print" @click="print">
          <span aria-hidden="true">🖨</span> {{ t('worksheet.print') }}
        </button>
        <button type="button" class="btn btn-ghost" :disabled="loading" data-testid="ws-new" @click="newQuestions">
          {{ t('worksheet.newQuestions') }}
        </button>
        <RouterLink :to="{ name: 'lesson', params: { skillId } }" class="btn btn-ghost">{{ t('worksheet.back') }}</RouterLink>
      </div>
    </section>

    <div v-if="loading || langLoading" class="loading ws-no-print" role="status"><span class="spinner" />{{ t('worksheet.loading') }}</div>
    <div v-else-if="isLocked" class="card ws-no-print" role="alert" data-testid="ws-locked">
      <p class="ws-locked"><span aria-hidden="true">🔒</span> {{ t('worksheet.locked') }}</p>
      <RouterLink to="/learn" class="btn btn-ghost">{{ t('results.backToMap') }}</RouterLink>
    </div>
    <ErrorAlert v-else-if="error" class="ws-no-print" :error="error" retry @retry="load" />

    <article v-if="sheet && !loading && !langLoading" class="ws-paper" :lang="sheetLocale" :aria-label="t('worksheet.preview')" data-testid="ws-paper">
      <section class="ws-sheet" aria-labelledby="ws-title">
        <header class="ws-head">
          <p class="ws-world">{{ sl(sheet.world.title) }}</p>
          <h2 id="ws-title" class="ws-title"><MathText :text="sl(sheet.title)" :locale="sheetLocale" /></h2>
          <div class="ws-fields">
            <span class="ws-fill wide">{{ st('worksheet.name') }}:<span class="ws-line" /></span>
            <span class="ws-fill">{{ st('worksheet.date') }}:<span class="ws-line" /></span>
            <span class="ws-fill">{{ st('worksheet.class') }}:<span class="ws-line" /></span>
          </div>
          <p class="ws-instructions">{{ sl(sheet.instructions) }}</p>
        </header>
        <ol class="ws-list" :aria-label="st('worksheet.questions')" data-testid="ws-questions">
          <WorksheetQuestion v-for="q in sheet.questions" :key="q.number" :question="q" :locale="sheetLocale" />
        </ol>
        <p class="ws-foot">{{ st('worksheet.footer', { seed: sheet.seed }) }}</p>
      </section>

      <section v-if="includeKey" class="ws-key" aria-labelledby="ws-key-title" data-testid="ws-key">
        <h2 id="ws-key-title" class="ws-title">{{ st('worksheet.answerKey') }}</h2>
        <p class="ws-world"><MathText :text="sl(sheet.title)" :locale="sheetLocale" /></p>
        <ol class="ws-key-list" :class="{ 'one-col': keyOneColumn }" data-testid="ws-key-list">
          <li v-for="q in sheet.questions" :key="q.number" :value="q.number" data-testid="ws-key-item">
            <span class="ws-key-ans">
              <template v-if="keyLetters(q)">
                <strong class="ws-key-letters">{{ keyLetters(q) }}</strong>
                <span v-if="paperForm(q) === 'choice'" class="ws-key-val">
                  ({{ q.answer.label ? sl(q.answer.label) : '' }}<MathText v-if="!q.answer.label" :text="q.answer.text" :locale="sheetLocale" />)
                </span>
              </template>
              <MathText v-else :text="q.answer.text" :locale="sheetLocale" wrap />
            </span>
            <span v-if="q.working" class="ws-working"><MathText :text="sl(q.working)" :locale="sheetLocale" /></span>
          </li>
        </ol>
        <p class="ws-foot">{{ st('worksheet.footer', { seed: sheet.seed }) }}</p>
      </section>
    </article>
  </div>
</template>

<style scoped>
.ws-page {
  max-width: 820px;
  margin: 0 auto;
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 1rem;
}
.ws-h1 {
  font-size: clamp(1.35rem, 4.5vw, 1.9rem);
}
.ws-hint {
  margin: 0 0 0.75rem;
  color: var(--c-muted);
  font-size: 0.95rem;
}
.ws-options {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 0.75rem 1.25rem;
}
.ws-field {
  display: grid;
  gap: 0.25rem;
  min-width: 0;
}
.ws-field label {
  font-weight: 800;
  font-size: 0.95rem;
}
.ws-field .select {
  min-height: 44px;
  max-width: 100%;
}
.ws-check {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  min-height: 44px;
  font-weight: 800;
  cursor: pointer;
}
.ws-check input {
  width: 22px;
  height: 22px;
  accent-color: var(--c-primary);
}
.ws-seed {
  margin: 0;
  min-height: 44px;
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  color: var(--c-ink-soft);
}
.ws-seed strong {
  font-family: var(--font-num);
  letter-spacing: 0.08em;
  color: var(--c-ink);
}
.ws-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem;
  margin-top: 1rem;
}
@media (max-width: 420px) {
  .ws-actions .btn {
    flex: 1 1 100%;
  }
}
.ws-locked {
  font-weight: 800;
  margin: 0 0 0.75rem;
}

/* ---- the paper: black on white in both themes, A4-ish on screen ---- */
.ws-paper {
  --c-ink: #000;
  --c-ink-soft: #000;
  --c-muted: #333;
  --c-card: #fff;
  --c-line: #999;
  --c-line-strong: #000;
  --c-primary: #000;
  --c-surface-2: #fff;
  background: #fff;
  color: #000;
  border: 1px solid #c9c9c9;
  border-radius: 6px;
  box-shadow: 0 6px 24px rgba(0, 0, 0, 0.12);
  padding: clamp(0.9rem, 4vw, 2.2rem);
  font-size: 1rem;
  line-height: 1.4;
  min-width: 0;
}
.ws-head {
  border-bottom: 2px solid #000;
  padding-bottom: 0.6rem;
  margin-bottom: 0.4rem;
}
.ws-world {
  margin: 0;
  font-size: 0.85rem;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}
.ws-title {
  margin: 0.1rem 0 0.6rem;
  font-size: 1.45rem;
  color: #000;
}
.ws-fields {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem 1.2rem;
  margin-bottom: 0.6rem;
}
.ws-fill {
  display: inline-flex;
  align-items: flex-end;
  gap: 0.35rem;
  font-weight: 800;
  flex: 1 1 8rem;
}
.ws-fill.wide {
  flex: 2 1 14rem;
}
.ws-line {
  flex: 1;
  min-width: 3rem;
  height: 1.2em;
  border-bottom: 1.5px solid #000;
}
.ws-instructions {
  margin: 0;
  font-style: italic;
}
.ws-list {
  margin: 0;
  padding-left: 2em;
  display: grid;
  gap: 0.35rem;
}
.ws-foot {
  margin: 1rem 0 0;
  text-align: right;
  font-size: 0.78rem;
  color: #000;
}
.ws-key {
  margin-top: 2.5rem;
  padding-top: 1.25rem;
  border-top: 2px dashed #777;
}
.ws-key-list {
  margin: 0.5rem 0 0;
  padding-left: 2.2em;
  columns: 2 15rem;
  column-gap: 2rem;
}
.ws-key-list.one-col {
  columns: 1;
}
.ws-key-list li {
  break-inside: avoid;
  page-break-inside: avoid;
  margin-bottom: 0.45rem;
}
.ws-key-list li::marker {
  font-weight: 900;
}
.ws-key-ans {
  font-family: var(--font-num);
  font-weight: 800;
  overflow-wrap: anywhere;
}
.ws-key-letters {
  letter-spacing: 0.03em;
}
.ws-key-val {
  font-weight: 700;
  margin-left: 0.3rem;
}
.ws-working {
  display: block;
  font-size: 0.95rem;
  color: #222;
}
</style>

<!-- print (cycle 38): only while the worksheet page is open (html.ws-print-page) -->
<style>
@page {
  /* the printer's paper (A4 or Letter): margins safe for both */
  margin: 14mm 12mm 14mm 12mm;
}
@media print {
  html.ws-print-page,
  html.ws-print-page body {
    background: #fff !important;
    background-image: none !important;
    color: #000 !important;
    /* a dark theme must not paint the page margins dark */
    color-scheme: light !important;
  }
  html.ws-print-page .skip-link,
  html.ws-print-page .header,
  html.ws-print-page .footer,
  html.ws-print-page .update-wrap,
  html.ws-print-page .ws-no-print {
    display: none !important;
  }
  html.ws-print-page .app-main {
    max-width: none;
    padding: 0;
    margin: 0;
  }
  html.ws-print-page .ws-page {
    display: block;
    max-width: none;
  }
  html.ws-print-page .ws-paper {
    border: 0;
    border-radius: 0;
    box-shadow: none;
    padding: 0;
    font-size: 11pt;
  }
  html.ws-print-page .ws-key {
    break-before: page;
    page-break-before: always;
    margin-top: 0;
    padding-top: 0;
    border-top: 0;
  }
  /* figures: crisp SVG, small enough for three or four questions a page */
  html.ws-print-page .ws-paper .fig-svg {
    max-height: 42mm;
    max-width: 85mm;
    width: auto;
  }
  /* charts and coordinate grids: near their drawn size, so axis numbers stay ≥ 9pt and points ≥ 2 mm */
  html.ws-print-page .ws-paper .ws-chart .fig-svg {
    max-height: 54mm;
    max-width: 110mm;
  }
  html.ws-print-page .ws-paper .ws-graph .fig-svg {
    max-height: 66mm;
  }
  html.ws-print-page .ws-paper .ws-has-fig .ws-q-body > .fig {
    max-width: none;
  }
  html.ws-print-page .ws-paper .ws-expr {
    margin: 0.1rem 0 0.25rem;
  }
  /* no scroll cue on paper (its "local" background does not print) */
  html.ws-print-page .ws-paper .m-expr-box {
    background: none !important;
  }
  html.ws-print-page .ws-head,
  html.ws-print-page .ws-title {
    break-after: avoid;
    page-break-after: avoid;
  }
}
</style>
