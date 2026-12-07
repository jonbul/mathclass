<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'

/** Shown after deleting the account (cycle 15). Public: the user is already logged out. */
const { t } = useI18n()
const heading = ref<HTMLElement | null>(null)
onMounted(() => heading.value?.focus())
</script>

<template>
  <div class="bye card" data-testid="goodbye">
    <p class="wave" aria-hidden="true">👋</p>
    <h1 ref="heading" tabindex="-1">{{ t('account.goodbyeTitle') }}</h1>
    <p>{{ t('account.goodbyeText') }}</p>
    <p class="links">
      <RouterLink to="/" class="btn">{{ t('common.goHome') }}</RouterLink>
      <RouterLink to="/register" class="btn btn-ghost">{{ t('account.goodbyeRegister') }}</RouterLink>
    </p>
  </div>
</template>

<style scoped>
.bye {
  max-width: 560px;
  margin: 2rem auto;
  text-align: center;
}
.wave {
  font-size: 3rem;
  margin: 0;
}
h1:focus {
  outline: none;
}
.links {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  justify-content: center;
}
</style>
