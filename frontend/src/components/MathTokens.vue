<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { spokenToken, type MathToken } from '@/utils/math'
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
      ><span class="m-base"><MathText :text="tk.base" /></span><sup class="m-exp">{{ tk.exp }}</sup></span
    >
    <span v-else-if="tk.type === 'bar'" class="m-bar" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">{{ tk.text }}</span></span
    >
    <span v-else-if="tk.type === 'lim'" class="m-lim" role="img" :aria-label="label(tk)"
      ><span class="m-lim-word" aria-hidden="true">lim</span><span class="m-lim-sub" aria-hidden="true">{{ tk.v }}→{{ tk.to }}</span></span
    >
    <span v-else-if="tk.type === 'int'" class="m-int" role="img" :aria-label="label(tk)"
      ><span class="m-int-sign" aria-hidden="true">∫</span><span class="m-int-lims" aria-hidden="true"
        ><span class="m-int-hi">{{ tk.hi }}</span><span class="m-int-lo">{{ tk.lo }}</span></span
      ></span
    >
    <span v-else-if="tk.type === 'fn'" class="m-fn" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">{{ tk.name }}</span></span
    >
    <span v-else-if="tk.type === 'prime'" class="m-prime" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">{{ tk.f }}<span class="m-prime-mark m-prime-glyph">′</span></span></span
    >
    <span v-else-if="tk.type === 'sqrt'" class="m-sqrt" role="img" :aria-label="label(tk)"
      ><span class="m-rad" aria-hidden="true">√</span><span class="m-arg"><MathText :text="unwrap(tk.arg)" /></span></span
    >
  </template>
</template>
