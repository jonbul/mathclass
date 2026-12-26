<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useAuthStore } from '@/stores/auth'
import LiveEntryCard from '@/components/live/LiveEntryCard.vue'

const { t } = useI18n()
const auth = useAuthStore()
</script>

<template>
  <div class="home">
    <section class="hero">
      <div class="hero-text">
        <h1>{{ t('home.title') }}</h1>
        <p class="lead">{{ t('home.subtitle') }}</p>
        <div class="cta">
          <template v-if="auth.isLoggedIn">
            <RouterLink to="/learn" class="btn btn-lg btn-yellow">{{ t('home.continue') }}</RouterLink>
          </template>
          <template v-else>
            <RouterLink to="/register" class="btn btn-lg btn-yellow">{{ t('home.start') }}</RouterLink>
            <RouterLink to="/login" class="btn btn-lg btn-ghost">{{ t('home.haveAccount') }}</RouterLink>
          </template>
        </div>
      </div>
      <div class="hero-art" aria-hidden="true">
        <span class="bubble b1">7</span>
        <span class="bubble b2">+</span>
        <span class="bubble b3">5</span>
        <span class="bubble b4">=</span>
        <span class="bubble b5">12</span>
        <span class="bubble b6">★</span>
      </div>
    </section>

    <LiveEntryCard />

    <section class="features">
      <article class="card feat">
        <span class="feat-icon fi-map" aria-hidden="true">🗺</span>
        <h2>{{ t('home.f1Title') }}</h2>
        <p>{{ t('home.f1Text') }}</p>
      </article>
      <article class="card feat">
        <span class="feat-icon fi-star" aria-hidden="true">★</span>
        <h2>{{ t('home.f2Title') }}</h2>
        <p>{{ t('home.f2Text') }}</p>
      </article>
      <article class="card feat">
        <span class="feat-icon fi-fire" aria-hidden="true">🔥</span>
        <h2>{{ t('home.f3Title') }}</h2>
        <p>{{ t('home.f3Text') }}</p>
      </article>
    </section>
  </div>
</template>

<style scoped>
.hero {
  display: grid;
  gap: 1.5rem;
  align-items: center;
  padding: 1.5rem 0 1rem;
}
.lead {
  font-size: 1.15rem;
  color: var(--c-ink-soft);
  max-width: 34rem;
}
.cta {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  margin-top: 1.25rem;
}
.hero-art {
  position: relative;
  height: 220px;
}
.bubble {
  position: absolute;
  display: grid;
  place-items: center;
  border-radius: 24px;
  font-weight: 900;
  font-family: var(--font-num);
  color: #fff;
  box-shadow: var(--shadow-pop);
  animation: float 3.2s ease-in-out infinite;
}
.b1 { left: 4%; top: 18%; width: 72px; height: 72px; font-size: 2.2rem; background: var(--c-primary); }
.b2 { left: 26%; top: 48%; width: 54px; height: 54px; font-size: 1.8rem; background: var(--c-pink); animation-delay: 0.4s; }
.b3 { left: 42%; top: 10%; width: 72px; height: 72px; font-size: 2.2rem; background: var(--c-teal); animation-delay: 0.8s; }
.b4 { left: 62%; top: 52%; width: 54px; height: 54px; font-size: 1.8rem; background: var(--c-orange); animation-delay: 1.2s; }
.b5 { left: 76%; top: 14%; width: 84px; height: 84px; font-size: 2.2rem; background: var(--c-green); animation-delay: 1.6s; }
.b6 { left: 12%; top: 70%; width: 48px; height: 48px; font-size: 1.6rem; background: var(--c-yellow); color: var(--c-on-yellow); animation-delay: 2s; }
/* dark numerals on the bright bubbles: ≥ 3:1 for large text in both themes (cycle 20) */
.b2,
.b3,
.b4,
.b5 { color: var(--c-on-yellow); }
.features {
  display: grid;
  gap: 1rem;
  margin-top: 1rem;
}
.feat h2 {
  font-size: 1.2rem;
}
.feat p {
  color: var(--c-ink-soft);
  margin: 0;
}
.fi-map {
  background: var(--c-teal-soft);
  color: var(--c-teal-ink);
}
.fi-star {
  background: var(--c-yellow-soft);
  color: var(--c-yellow-ink);
}
.fi-fire {
  background: var(--c-pink-soft);
  color: var(--c-pink-ink);
}
.feat-icon {
  display: grid;
  place-items: center;
  width: 52px;
  height: 52px;
  border-radius: 16px;
  font-size: 1.6rem;
  margin-bottom: 0.75rem;
}
@media (min-width: 760px) {
  .hero {
    grid-template-columns: 1.2fr 1fr;
    padding: 3rem 0 2rem;
  }
  .hero-art {
    height: 300px;
  }
  .features {
    grid-template-columns: repeat(3, 1fr);
  }
}
</style>
