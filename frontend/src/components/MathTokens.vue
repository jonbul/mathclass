<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { spokenToken, type MathToken } from '@/utils/math'
import MathText from './MathText.vue'

/** The tokens of one MathText group (cycle 17 split): text, fractions, powers, roots… Styles live in MathText.vue. */
defineProps<{ tokens: MathToken[] }>()
const { t } = useI18n()
const label = (tk: MathToken) => spokenToken(tk, (k, p) => t(k, p))
const unwrap = (s: string) => s.replace(/^\((.*)\)$/, '$1')
</script>

<template>
  <template v-for="(tk, i) in tokens" :key="i">
    <template v-if="tk.type === 'text'">{{ tk.text }}</template>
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
      ><span aria-hidden="true">{{ tk.f }}<span class="m-prime-mark">′</span></span></span
    >
    <span v-else-if="tk.type === 'sqrt'" class="m-sqrt" role="img" :aria-label="label(tk)"
      ><span class="m-rad" aria-hidden="true">√</span><span class="m-arg"><MathText :text="unwrap(tk.arg)" /></span></span
    >
  </template>
</template>
