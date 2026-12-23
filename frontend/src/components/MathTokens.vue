<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { expFraction, spokenToken, type MathToken } from '@/utils/math'
import { speakSymbols, symbolSegments, tidySpoken } from '@/utils/speech'
import MathText from './MathText.vue'

/**
 * The tokens of one MathText group (cycle 17 split): text, fractions, powers, roots… Styles live in
 * MathText.vue. Operator symbols in plain text (×, ÷, −, ≤, π…) are labelled spans too (cycle 20),
 * so screen readers say "times" in the UI language instead of skipping them.
 */
defineProps<{ tokens: MathToken[] }>()
const { t } = useI18n()
const tr = (k: string, p?: Record<string, string | number>) => t(k, p ?? {})
const label = (tk: MathToken) =>
  tidySpoken(spokenToken(tk, (k, p) => t(k, p), (s) => speakSymbols(s, tr)))
const segments = (text: string) => symbolSegments(text, tr)
const unwrap = (s: string) => s.replace(/^\((.*)\)$/, '$1')
</script>

<template>
  <template v-for="(tk, i) in tokens" :key="i">
    <template v-if="tk.type === 'text'"
      ><template v-for="(sg, si) in segments(tk.text)" :key="si"
        ><span v-if="sg.word" class="m-sym" role="img" :aria-label="sg.word">{{ sg.text }}</span
        ><span v-else-if="sg.prime" class="m-prime-glyph">{{ sg.text }}</span
        ><template v-else>{{ sg.text }}</template></template
      ></template
    >
    <span v-else-if="tk.type === 'frac'" class="m-frac" role="img" :aria-label="label(tk)"
      ><span class="m-num"><MathText :text="tk.num" /></span><span class="m-den"><MathText :text="tk.den" /></span></span
    >
    <span v-else-if="tk.type === 'pow'" class="m-pow" role="img" :aria-label="label(tk)"
      ><span class="m-base"><MathText :text="tk.base" /></span
      ><sup v-if="expFraction(tk.exp)" class="m-exp m-exp-frac" data-testid="m-exp-frac"
        ><span class="m-exp-num">{{ expFraction(tk.exp)![0] }}</span><span class="m-exp-den">{{ expFraction(tk.exp)![1] }}</span></sup
      ><sup v-else class="m-exp">{{ tk.exp }}</sup></span
    >
    <span v-else-if="tk.type === 'log'" class="m-log" role="img" :aria-label="label(tk)"
      ><span class="m-log-name">{{ tk.name }}</span><sub v-if="tk.base" class="m-sub">{{ tk.base }}</sub
      ><span v-if="tk.arg !== undefined" class="m-log-arg" :class="{ 'm-log-arg-br': tk.arg.startsWith('(') }"><MathText :text="tk.arg" /></span></span
    >
    <span v-else-if="tk.type === 'sub'" class="m-subs" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">{{ tk.base }}<sub class="m-sub">{{ tk.sub }}</sub></span></span
    >
    <span v-else-if="tk.type === 'bar'" class="m-bar" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">{{ tk.text }}</span></span
    >
    <span v-else-if="tk.type === 'lim'" class="m-lim" role="img" :aria-label="label(tk)"
      ><span class="m-lim-word" aria-hidden="true">lim</span><span class="m-lim-sub" aria-hidden="true">{{ tk.v }}→{{ tk.to }}{{ tk.side }}</span></span
    >
    <span v-else-if="tk.type === 'int'" class="m-int" role="img" :aria-label="label(tk)"
      ><span class="m-int-sign" aria-hidden="true">∫</span><span v-if="tk.lo || tk.hi" class="m-int-lims" aria-hidden="true"
        ><span class="m-int-hi">{{ tk.hi }}</span><span class="m-int-lo">{{ tk.lo }}</span></span
      ></span
    >
    <span v-else-if="tk.type === 'deriv'" class="m-frac m-deriv" role="img" :aria-label="label(tk)" data-testid="m-deriv"
      ><span class="m-num" aria-hidden="true"><span class="m-d">d</span><sup v-if="tk.order === 2" class="m-exp">2</sup>{{ tk.f }}</span
      ><span class="m-den" aria-hidden="true"><span class="m-d">d</span>{{ tk.v }}<sup v-if="tk.order === 2" class="m-exp">2</sup></span></span
    >
    <span v-else-if="tk.type === 'matrix'" class="m-mat" role="img" :aria-label="label(tk)" data-testid="m-matrix"
      ><span class="m-mat-br m-mat-l" aria-hidden="true"></span
      ><span class="m-mat-grid" :class="`m-mat-c${tk.rows[0].length}`" aria-hidden="true"
        ><template v-for="(row, ri) in tk.rows" :key="ri"
          ><span v-for="(cell, ci) in row" :key="ci" class="m-mat-cell"><MathText :text="cell" /></span></template></span
      ><span class="m-mat-br m-mat-r" aria-hidden="true"></span></span
    >
    <span v-else-if="tk.type === 'mop'" class="m-mop" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">{{ tk.m }}<span :class="tk.mark === '′' ? 'm-prime-glyph m-prime-mark' : 'm-mop-mark'">{{ tk.mark }}</span></span></span
    >
    <span v-else-if="tk.type === 'det'" class="m-mop" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">det<span v-if="!tk.arg.startsWith('(')">&#8201;</span><MathText :text="tk.arg" /></span></span
    >
    <span v-else-if="tk.type === 'entry'" class="m-mop" role="img" :aria-label="label(tk)" data-testid="m-entry"
      ><span aria-hidden="true"><MathText :text="tk.m" /><sub class="m-sub">{{ tk.r }}{{ tk.c }}</sub></span></span
    >
    <span v-else-if="tk.type === 'count'" class="m-mop" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">n(<MathText :text="tk.s" />)</span></span
    >
    <span v-else-if="tk.type === 'truth'" class="m-truth" role="img" :aria-label="label(tk)" data-testid="m-truth"
      ><span aria-hidden="true">{{ t(tk.v ? 'math.trueLetter' : 'math.falseLetter') }}</span></span
    >
    <span v-else-if="tk.type === 'impl'" class="m-impl" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true"><MathText :text="tk.a" /> → <MathText :text="tk.b" /></span></span
    >
    <span v-else-if="tk.type === 'fn'" class="m-fn" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">{{ tk.name }}</span></span
    >
    <span v-else-if="tk.type === 'prime'" class="m-prime" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">{{ tk.f }}<span class="m-prime-mark m-prime-glyph">{{ tk.order === 2 ? '″' : '′' }}</span
        ><span v-if="tk.arg !== undefined" class="m-prime-arg"><MathText :text="tk.arg" /></span></span></span
    >
    <span v-else-if="tk.type === 'sqrt'" class="m-sqrt" role="img" :aria-label="label(tk)"
      ><sup v-if="tk.index" class="m-root-index" aria-hidden="true">{{ tk.index }}</sup><span class="m-rad" aria-hidden="true">√</span><span class="m-arg"><MathText :text="unwrap(tk.arg)" /></span></span
    >
  </template>
</template>
