<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { announce } from '@/composables/useAnnouncer'
import { liveLink, showCode } from '@/utils/live'
import LiveQr from './LiveQr.vue'

/** How the others come in: the code in big letters, the link (copy or share) and a QR code. */
const props = defineProps<{ code: string; big?: boolean; guests: boolean; locked?: boolean; listed?: boolean }>()
const { t } = useI18n()

const link = computed(() => liveLink(props.code))
const canCopy = !!navigator.clipboard?.writeText
const canShare = typeof navigator.share === 'function'
const copied = ref(false)

async function copy() {
  try {
    await navigator.clipboard.writeText(link.value)
    copied.value = true
    void announce(t('live.copied'))
    setTimeout(() => (copied.value = false), 2500)
  } catch {
    /* clipboard refused: the link is on screen anyway */
  }
}
async function share() {
  try {
    await navigator.share({ title: t('live.title'), text: t('live.shareText', { code: showCode(props.code) }), url: link.value })
  } catch {
    /* closed without sharing */
  }
}
</script>

<template>
  <section class="share card" :class="{ big }" :aria-label="t('live.invite')">
    <div class="text">
      <p class="label">{{ t('live.code') }}</p>
      <p class="code" data-testid="live-code" :data-code="code">
        <span aria-hidden="true">{{ showCode(code) }}</span>
        <span class="sr-only">{{ [...code].join(' ') }}</span>
      </p>
      <p class="link">{{ link }}</p>
      <p v-if="!locked" class="open-to" data-testid="live-open-to">{{ guests ? t('live.openToAll') : t('live.openToAccounts') }}</p>
      <p v-if="listed && !locked" class="listed" data-testid="live-listed">{{ t('live.openNow') }}</p>
      <div class="buttons">
        <button v-if="canCopy" type="button" class="btn btn-ghost" data-testid="live-copy" @click="copy">
          <span aria-hidden="true">{{ copied ? '✓' : '🔗' }}</span> {{ copied ? t('live.copied') : t('live.copy') }}
        </button>
        <button v-if="canShare" type="button" class="btn btn-ghost" data-testid="live-share" @click="share">
          <span aria-hidden="true">📤</span> {{ t('live.share') }}
        </button>
      </div>
    </div>
    <div class="qr-box">
      <LiveQr :text="link" :label="t('live.qrLabel', { code: showCode(code) })" />
      <p class="qr-hint">{{ t('live.qrHint') }}</p>
    </div>
  </section>
</template>

<style scoped>
.share {
  display: grid;
  gap: 1rem;
  text-align: center;
  min-width: 0;
}
.text {
  min-width: 0;
}
.label {
  margin: 0;
  font-weight: 800;
  color: var(--c-ink-soft);
}
.code {
  margin: 0;
  font-family: var(--font-num);
  font-size: clamp(2.6rem, 14vw, 4rem);
  line-height: 1.15;
  font-weight: 900;
  letter-spacing: 0.06em;
  white-space: nowrap;
  color: var(--c-primary-dark);
}
.link {
  margin: 0.25rem 0 0.75rem;
  font-weight: 700;
  color: var(--c-ink-soft);
  overflow-wrap: anywhere;
  user-select: all;
}
.open-to {
  margin: 0.35rem 0 0;
  font-weight: 800;
}
.listed {
  margin: 0.25rem 0 0;
  font-size: 0.92rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
.buttons {
  margin-top: 0.6rem;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.6rem;
}
.qr-box {
  width: min(100%, 190px);
  margin: 0 auto;
}
.qr-hint {
  margin: 0.35rem 0 0;
  font-size: 0.88rem;
  font-weight: 700;
  color: var(--c-ink-soft);
}
@media (min-width: 640px) {
  .share {
    grid-template-columns: 1fr auto;
    align-items: center;
  }
  .qr-box {
    width: 190px;
  }
  /* on the class's big screen */
  .big .code {
    font-size: clamp(4rem, 9vw, 9rem);
  }
  .big .link {
    font-size: clamp(1.1rem, 1.9vw, 2rem);
  }
  .big .qr-box {
    width: clamp(220px, 24vw, 420px);
  }
}
</style>
