<script setup lang="ts">
import { useI18n } from 'vue-i18n'
const { t } = useI18n()
</script>

<template>
  <div class="nf">
    <p class="big" aria-hidden="true">4<span>0</span>4</p>
    <h1>{{ t('common.notFoundTitle') }}</h1>
    <p>{{ t('common.notFound') }}</p>
    <RouterLink to="/" class="btn">{{ t('common.goHome') }}</RouterLink>
  </div>
</template>

<style scoped>
.nf {
  text-align: center;
  padding: 3rem 1rem;
}
.big {
  font-size: 5rem;
  font-weight: 900;
  color: var(--c-primary-dark);
  margin: 0;
  font-family: var(--font-num);
}
.big span {
  color: var(--c-yellow);
  display: inline-block;
  animation: float 2.5s ease-in-out infinite;
}
</style>
