<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Locale } from '@/api/types'
import { localizeDecimals, localizePercent, parseMath, prettyMinus, spokenToken, type MathToken } from '@/utils/math'

/**
 * Renders a question text with stacked fractions, superscript powers and square roots.
 * Pure HTML + CSS classes (CSP-safe). Each math piece is a labelled `role="img"` so screen readers
 * say "3 over 4" instead of "3 slash 4".
 */
const props = defineProps<{ text: string; locale?: Locale }>()
const { t, locale: uiLocale } = useI18n()

const tokens = computed<MathToken[]>(() => {
  // Decimals only when asked (prompts may contain lists like "3,4"); the percent sign always follows the locale.
  const text = props.locale ? localizeDecimals(props.text, props.locale) : props.text
  return parseMath(prettyMinus(localizePercent(text, props.locale ?? (uiLocale.value as Locale))))
})
const label = (tk: MathToken) => spokenToken(tk, (k, p) => t(k, p))
const unwrap = (s: string) => s.replace(/^\((.*)\)$/, '$1')
</script>

<template>
  <template v-for="(tk, i) in tokens" :key="i">
    <template v-if="tk.type === 'text'">{{ tk.text }}</template>
    <span v-else-if="tk.type === 'frac'" class="m-frac" role="img" :aria-label="label(tk)"
      ><span class="m-num">{{ tk.num }}</span><span class="m-den">{{ tk.den }}</span></span
    >
    <span v-else-if="tk.type === 'pow'" class="m-pow" role="img" :aria-label="label(tk)"
      ><span class="m-base"><MathText :text="tk.base" /></span><sup class="m-exp">{{ tk.exp }}</sup></span
    >
    <span v-else-if="tk.type === 'bar'" class="m-bar" role="img" :aria-label="label(tk)"
      ><span aria-hidden="true">{{ tk.text }}</span></span
    >
    <span v-else class="m-sqrt" role="img" :aria-label="label(tk)"
      ><span class="m-rad" aria-hidden="true">√</span><span class="m-arg"><MathText :text="unwrap(tk.arg)" /></span></span
    >
  </template>
</template>

<style>
.m-frac {
  display: inline-flex;
  flex-direction: column;
  align-items: stretch;
  vertical-align: middle;
  text-align: center;
  font-size: 0.78em;
  line-height: 1.05;
  margin: 0 0.12em;
  white-space: nowrap;
}
.m-num {
  padding: 0 0.18em 0.06em;
  border-bottom: max(2px, 0.075em) solid currentColor;
}
.m-den {
  padding: 0.08em 0.18em 0;
}
.m-pow {
  white-space: nowrap;
}
.m-exp {
  font-size: 0.6em;
  line-height: 0;
  vertical-align: super;
  margin-left: 0.04em;
}
.m-bar {
  white-space: nowrap;
  letter-spacing: 0.04em;
}
.m-sqrt {
  display: inline-flex;
  align-items: stretch;
  white-space: nowrap;
}
.m-rad {
  padding-right: 0.02em;
}
.m-arg {
  border-top: max(2px, 0.07em) solid currentColor;
  padding: 0.04em 0.1em 0;
  margin-top: 0.12em;
}
</style>
